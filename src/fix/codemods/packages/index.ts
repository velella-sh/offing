import { lstat, readFile, readdir, realpath } from "node:fs/promises";
import { basename, posix, resolve } from "node:path";

import { parsePurl } from "@velella/ebb/purl";
import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";

import type { Finding, ScanResult } from "../../../domain.js";
import { loadDataFile } from "../../../ebb-data.js";
import { touchSet } from "../../../plan-touch-set.js";
import { sourceFileEntries } from "../../../source-files.js";
import type { FilePatch, Refuse } from "../../types.js";
import { patchFor, type Edit } from "../shared/edits.js";
import { insideRepository, readRepositoryFile } from "../shared/source.js";
import { npmManifestEdit } from "./npm.js";
import { pyprojectManifestEdit, requirementsManifestEdit, scriptManifestEdit } from "./python.js";
import { isSpecifierFinding, specifierEdit } from "./specifiers.js";

export interface PackageRename {
  from: string;
  to: string;
}

interface Candidate extends PackageRename {
  vers?: string;
}

export function standaloneSuccessor(rule: RegistryV2Rule | undefined, type: "npm" | "pypi"): Candidate | undefined {
  const [successor, ...others] = rule?.replacements ?? [];
  if (!rule || successor?.kind !== "successor" || others.length > 0) return undefined;
  const from = dependencyName(rule.purl, type);
  const to = dependencyName(successor.purl, type);
  if (!from || !to || from === to) return undefined;
  return { from, to, ...(successor.vers ? { vers: successor.vers } : {}) };
}

function dependencyName(purl: string, type: "npm" | "pypi"): string | undefined {
  const parsed = parsePurl(purl);
  if (parsed.type !== type || parsed.version || parsed.qualifiers || parsed.subpath) return undefined;
  const name = parsed.namespace ? `${parsed.namespace}/${parsed.name}` : parsed.name;
  return /^(?:@[a-z0-9._-]+\/)?[a-z0-9][a-z0-9._-]*$/i.test(name) ? name : undefined;
}

type Format = "npm" | "pyproject" | "requirements" | "script" | "specifier";

function packageFormat(finding: Finding): Format | undefined {
  const path = finding.location.path;
  if (isSpecifierFinding(finding)) return "specifier";
  if (path.endsWith(".py")) return "script";
  const name = basename(path);
  if (name === "package.json") return "npm";
  if (name === "pyproject.toml") return "pyproject";
  if (/^requirements.*\.txt$/i.test(name)) return "requirements";
  return undefined;
}

export async function manifestSource(root: string, path: string): Promise<{ text: string } | { reason: string }> {
  const reason = "The dependency manifest is missing or uses a symbolic link.";
  const absolute = insideRepository(root, path);
  if (!absolute || posix.isAbsolute(path) || path.includes("\\") || path.split("/").includes("..")) return { reason };
  const [canonicalRoot, canonical, entry] = await Promise.all([
    realpath(root).catch(() => undefined),
    realpath(absolute).catch(() => undefined),
    lstat(absolute).catch(() => undefined),
  ]);
  if (!entry?.isFile() || !canonicalRoot || canonical !== resolve(canonicalRoot, path)) return { reason };
  return readRepositoryFile(root, path, "dependency manifest");
}

async function lockRefusal(root: string, finding: Finding): Promise<string | undefined> {
  const files: string[] = [];
  let directory = posix.dirname(finding.location.path);
  while (true) {
    const entries = await readdir(resolve(root, directory)).catch(() => undefined);
    if (!entries) return "Cannot verify whether a package-manager lockfile exists.";
    files.push(...entries.map((name) => posix.join(directory, name)));
    if (directory === ".") break;
    directory = posix.dirname(directory);
  }
  const lock = touchSet({ ...finding, usages: [] }, { files }).filter((path) => path !== finding.location.path);
  return lock.length > 0 ? `Cannot settle ${lock.join(", ")} offline for the successor package.` : undefined;
}

/** The existing import matcher reports exact package names. A subpath still depends on the old package. */
async function subpathRefusal(root: string, from: string): Promise<string | undefined> {
  const subpaths = ['"', "'", "`"].map((quote) => `${quote}${from}/`);
  const files = sourceFileEntries(root, {
    include: (language) => language === "javascript" || language === "typescript",
  });
  for await (const { absolutePath } of files) {
    const source = await readFile(absolutePath, "utf8").catch(() => undefined);
    if (source === undefined) return "Cannot verify the package's source imports.";
    if (subpaths.some((prefix) => source.includes(prefix))) {
      return "The Ebb successor needs a manual migration of the old package's subpath references.";
    }
  }
  return undefined;
}

const reviewedPythonRules = [
  "python.package.sklearn.deprecated",
  "python.package.distribute.deprecated",
  "python.package.pep8.deprecated",
  "python.package.imagej.deprecated",
  "python.package.agentops-toolkit.eol",
];

async function reviewedPython(): Promise<ReadonlyMap<string, PackageRename>> {
  const { rules } = await import("@velella/ebb/data/ecosystems/python");
  const renames = new Map<string, PackageRename>();
  for (const id of reviewedPythonRules) {
    const candidate = standaloneSuccessor(
      rules.find((rule) => rule.id === id),
      "pypi",
    );
    if (candidate) renames.set(id, candidate);
  }
  return renames;
}

interface Context {
  npm: ReadonlyMap<string, PackageRename>;
  skippedImports: ReadonlySet<string>;
  python: ReadonlyMap<string, PackageRename>;
}

async function editsFor(
  root: string,
  finding: Finding,
  candidate: Candidate,
  format: NonNullable<ReturnType<typeof packageFormat>>,
  context: Context,
): Promise<{ before: string; edits: Edit[] } | string> {
  const { from, to, vers } = candidate;
  if (!vers) return "The Ebb rule does not name a successor version range.";
  if (finding.dependencyPath) return "The deprecated package is transitive.";
  const reviewed = registry(format) === "npm" ? context.npm.get(finding.ruleId) : context.python.get(finding.ruleId);
  if (reviewed?.from !== from || reviewed.to !== to || context.skippedImports.has(finding.id)) {
    return "The Ebb successor needs a manual migration before the dependency can be replaced.";
  }
  const path = finding.location.path;
  const source = await manifestSource(root, path);
  if ("reason" in source) return source.reason;
  // A script has its own lockfile beside it and does not use the project's.
  const locked = format === "script" ? await scriptLockRefusal(root, path) : await lockRefusal(root, finding);
  if (locked) return locked;
  const edits = editors[format](source.text, from, to, vers, path);
  if (typeof edits === "string") return edits;
  const subpath = format === "npm" ? await subpathRefusal(resolve(root, posix.dirname(path)), from) : undefined;
  return subpath ?? { before: source.text, edits };
}

const registry = (format: Format): "npm" | "pypi" => (format === "npm" || format === "specifier" ? "npm" : "pypi");

const editors = {
  npm: npmManifestEdit,
  pyproject: pyprojectManifestEdit,
  requirements: requirementsManifestEdit,
  script: scriptManifestEdit,
  specifier: specifierEdit,
};

async function scriptLockRefusal(root: string, path: string): Promise<string | undefined> {
  const lock = await lstat(resolve(root, `${path}.lock`)).catch(() => undefined);
  return lock ? `Cannot settle ${path}.lock offline for the successor package.` : undefined;
}

export function buildManifestPatch(
  path: string,
  { before, edits, findings, changed }: { before: string; edits: Edit[]; findings: Finding[]; changed: boolean },
  refuse: Refuse | undefined,
): FilePatch[] {
  if (changed) {
    for (const finding of findings) refuse?.(finding, "The dependency manifest changed during planning.");
    return [];
  }
  const deduped = uniqueEdits(edits);
  if (deduped.some((edit, index) => (deduped[index - 1]?.end ?? 0) > edit.start)) {
    for (const finding of findings)
      refuse?.(finding, "Overlapping successor declarations prevent an unambiguous swap.");
    return [];
  }
  const patch = patchFor(path, before, deduped, true);
  return patch ? [patch] : [];
}

export async function planManifestReplacements(
  result: ScanResult,
  npmRules: readonly RegistryV2Rule[],
  npm: ReadonlyMap<string, PackageRename>,
  skippedImports: ReadonlySet<string>,
  refuse: Refuse | undefined,
): Promise<FilePatch[]> {
  const hasPython = result.findings.some(({ ruleId }) => ruleId.startsWith("python.package."));
  const pythonRules = hasPython ? validateRegistryV2(await loadDataFile("registry/python.json")).rules : [];
  const python = hasPython ? await reviewedPython() : new Map<string, PackageRename>();
  const context = { npm, skippedImports, python };
  const manifestEdits = new Map<string, { before: string; edits: Edit[]; findings: Finding[]; changed: boolean }>();
  for (const finding of result.findings) {
    const path = finding.location.path;
    const format = packageFormat(finding);
    if (!format) continue;
    const rules = registry(format) === "npm" ? npmRules : pythonRules;
    const candidate = standaloneSuccessor(
      rules.find(({ id }) => id === finding.ruleId),
      registry(format),
    );
    if (!candidate) continue;
    const plan = await editsFor(result.root, finding, candidate, format, context);
    if (typeof plan === "string") {
      refuse?.(finding, plan);
      continue;
    }
    const group = manifestEdits.get(path) ?? { before: plan.before, edits: [], findings: [], changed: false };
    if (group.before !== plan.before) group.changed = true;
    group.edits.push(...plan.edits);
    group.findings.push(finding);
    manifestEdits.set(path, group);
  }
  return [...manifestEdits].flatMap(([path, group]) => buildManifestPatch(path, group, refuse));
}

function uniqueEdits(edits: Edit[]): Edit[] {
  const sorted = [...edits].sort((a, b) => a.start - b.start || a.end - b.end);
  return sorted.filter(
    (edit, index) =>
      index === 0 ||
      sorted[index - 1]?.start !== edit.start ||
      sorted[index - 1]?.end !== edit.end ||
      sorted[index - 1]?.replacement !== edit.replacement,
  );
}
