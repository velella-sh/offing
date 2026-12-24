// `offing fix --lockfile`: the one fix that runs a package manager and uses the network, and only on request (ADR 0115).
import { execFile } from "node:child_process";
import { lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import process from "node:process";
import { promisify } from "node:util";

import { versContains } from "@velella/ebb/vers/index";
import { applyEdits, modify, parse, type ParseError } from "jsonc-parser";
import semver from "semver";

import { unpickedReason } from "../cooldown.js";
import { collectLockData } from "../detectors/npm/lockfiles/index.js";
import { loadPackageRules } from "../detectors/npm/rules.js";
import type { Finding, ScanResult } from "../domain.js";
import { list, object } from "../upgrade/lock-graph.js";
import { diffFor } from "./codemods/shared/edits.js";
import { readRepositoryFile } from "./codemods/shared/source.js";
import type { FilePatch, FixPlan, Refuse } from "./types.js";

/** Runs one package-manager command in `cwd` and returns its stdout. */
export type PackageManagerRun = (command: string, args: string[], cwd: string) => Promise<string>;

const execute = promisify(execFile);
const NAME = /^(?:@[a-z0-9-~][a-z0-9-._~]*\/)?[a-z0-9-~][a-z0-9-._~]*$/i;

export const managers = {
  "package-lock.json": {
    command: "npm",
    section: ["overrides"],
    install: ["install", "--package-lock-only", "--ignore-scripts", "--no-audit", "--no-fund"],
  },
  "yarn.lock": {
    command: "yarn",
    section: ["resolutions"],
    install: ["install", "--ignore-scripts", "--ignore-engines", "--non-interactive"],
  },
  "pnpm-lock.yaml": {
    command: "pnpm",
    section: ["pnpm", "overrides"],
    install: ["install", "--lockfile-only", "--ignore-scripts", "--ignore-pnpmfile", "--no-frozen-lockfile"],
  },
} as const;
type LockName = keyof typeof managers;
type Manager = (typeof managers)[LockName];
const isLockName = (name: string): name is LockName => name in managers;

export const runPackageManager: PackageManagerRun = async (command, args, cwd) => {
  // Windows runs the .cmd shims through a shell; every argument is a fixed flag or a validated name and version.
  const { stdout } = await execute(command, args, {
    cwd,
    shell: process.platform === "win32",
    maxBuffer: 64 * 1024 * 1024,
    timeout: 300_000,
    env: {
      ...process.env,
      npm_config_ignore_scripts: "true",
      COREPACK_ENABLE_PROJECT_SPEC: "0",
      COREPACK_ENABLE_DOWNLOAD_PROMPT: "0",
    },
  });
  return stdout;
};

interface Project {
  manifest: string;
  lockName: LockName;
  lock: string;
}

async function isPresent(root: string, name: string): Promise<boolean> {
  return (await lstat(join(root, name)).catch(() => undefined)) !== undefined;
}

/** The one supported lockfile at the root, or undefined when there is none or more than one kind of lock. */
export async function lockfileName(root: string): Promise<LockName | undefined> {
  const locks: string[] = [];
  for (const name of ["npm-shrinkwrap.json", "bun.lock", "bun.lockb", ...Object.keys(managers)])
    if (await isPresent(root, name)) locks.push(name);
  const [name] = locks;
  return locks.length === 1 && name && isLockName(name) ? name : undefined;
}

/** A regular, newline-terminated file of the repository. */
export async function regularFile(root: string, name: string): Promise<{ text: string } | { reason: string }> {
  if (!(await lstat(join(root, name)).catch(() => undefined))?.isFile())
    return { reason: `${name} is missing or a symlink.` };
  return readRepositoryFile(root, name, name);
}

/** Why this repository cannot take an override, or undefined when it can. */
async function unsupported(root: string, manifest: string, lockName: LockName, lock: string) {
  const errors: ParseError[] = [];
  const parsed = object(parse(manifest, errors, { disallowComments: true }));
  if (errors.length > 0 || Object.keys(parsed).length === 0) return "The package.json is invalid.";
  // shortcut: single-package repositories only; a workspace needs every member manifest copied and checked.
  if (parsed.workspaces !== undefined || (await isPresent(root, "pnpm-workspace.yaml")))
    return "Workspaces are not supported yet; add the override by hand.";
  if (lockName === "yarn.lock" && lock.includes("__metadata:")) return "Only Yarn Classic lockfiles are supported.";
  return undefined;
}

async function readProject(root: string): Promise<Project | string> {
  const lockName = await lockfileName(root);
  if (!lockName)
    return "An override needs exactly one of package-lock.json, yarn.lock or pnpm-lock.yaml at the repository root.";
  const manifest = await regularFile(root, "package.json");
  if ("reason" in manifest) return manifest.reason;
  const lock = await regularFile(root, lockName);
  if ("reason" in lock) return lock.reason;
  const reason = await unsupported(root, manifest.text, lockName, lock.text);
  return reason ?? { manifest: manifest.text, lockName, lock: lock.text };
}

/** True when the manifest already pins `name` in the override section, directly or nested. */
function alreadyPinned(manifest: string, section: readonly string[], name: string): boolean {
  let value: unknown = parse(manifest);
  for (const key of section) value = object(value)[key];
  const mentions = (entry: unknown): boolean =>
    Object.entries(object(entry)).some(
      ([key, nested]) =>
        key === name ||
        key.startsWith(`${name}@`) ||
        key.endsWith(`/${name}`) ||
        key.endsWith(`>${name}`) ||
        mentions(nested),
    );
  return mentions(value);
}

export function withOverride(manifest: string, section: readonly string[], name: string, version: string): string {
  const indent = /^([ \t]+)"/m.exec(manifest)?.[1] ?? "  ";
  const formattingOptions = {
    insertSpaces: !indent.startsWith("\t"),
    tabSize: indent.length,
    eol: manifest.includes("\r\n") ? "\r\n" : "\n",
  };
  return applyEdits(manifest, modify(manifest, [...section, name], version, { formattingOptions }));
}

/** npm keeps a locked copy even when an override now forbids it, so its entries are removed to be resolved again. */
function forgetLocked(lock: string, name: string): string {
  const parsed = object(JSON.parse(lock));
  const packages = object(parsed.packages);
  for (const path of Object.keys(packages))
    if (path === `node_modules/${name}` || path.endsWith(`/node_modules/${name}`)) delete packages[path];
  const visit = (tree: Record<string, unknown>): void => {
    delete tree[name];
    for (const entry of Object.values(tree)) visit(object(object(entry).dependencies));
  };
  visit(object(parsed.dependencies));
  return `${JSON.stringify(parsed, null, 2)}\n`;
}

async function view(run: PackageManagerRun, cwd: string, spec: string, ...fields: string[]): Promise<unknown> {
  const output = (await run("npm", ["view", spec, ...fields, "--json"], cwd)).trim();
  const parsed: unknown = output ? JSON.parse(output) : {};
  return parsed;
}

/** The range every locked version of every parent declares for `name`. */
async function parentRanges(
  run: PackageManagerRun,
  cwd: string,
  name: string,
): Promise<{ parent: string; range: string }[] | string> {
  const { versions, graph } = await collectLockData(cwd);
  const ranges: { parent: string; range: string }[] = [];
  for (const [parent, edges] of [...graph].sort(([a], [b]) => a.localeCompare(b))) {
    if (!edges.has(name)) continue;
    const locked = [...(versions.get(parent) ?? [])].sort(semver.compare);
    if (!NAME.test(parent) || locked.length === 0) return `Cannot read the range ${parent} accepts.`;
    for (const version of locked) {
      const fields = ["dependencies", "optionalDependencies", "peerDependencies"];
      const declared = object(await view(run, cwd, `${parent}@${version}`, ...fields));
      // `npm view` flattens the answer when the package has only one of the requested fields.
      const sections = fields.some((field) => field in declared)
        ? fields.map((field) => object(declared[field]))
        : [declared];
      for (const section of sections) {
        const range = section[name];
        if (typeof range === "string") ranges.push({ parent: `${parent}@${version}`, range });
      }
    }
  }
  return ranges.length > 0 ? ranges : `No parent of ${name} declares a range for it.`;
}

/** Adds one override to the temporary copy and refreshes its lockfile, or says why it cannot. */
async function override(
  run: PackageManagerRun,
  cwd: string,
  manager: Manager,
  lockName: LockName,
  name: string,
  affected: (version: string) => boolean,
): Promise<string | undefined> {
  const manifest = await readFile(join(cwd, "package.json"), "utf8");
  if (alreadyPinned(manifest, manager.section, name))
    return `package.json already pins ${name} in ${manager.section.join(".")}; change that entry by hand.`;
  const current = [...((await collectLockData(cwd)).versions.get(name) ?? [])];
  const highest = semver.rsort(current.filter(affected))[0];
  if (!highest) return undefined;
  const ranges = await parentRanges(run, cwd, name);
  if (typeof ranges === "string") return ranges;
  const answer = await view(run, cwd, name, "versions");
  const published = (Array.isArray(answer) ? list(answer) : [answer]).filter((entry) => typeof entry === "string");
  const target = semver
    .rsort(published.filter((version) => semver.valid(version) && !semver.prerelease(version)))
    .find(
      (version) =>
        semver.gt(version, highest) && !affected(version) && ranges.every((r) => semver.satisfies(version, r.range)),
    );
  if (!target) {
    const needs = ranges.map(({ parent, range }) => `${parent} requires ${name}@${range}`).join("; ");
    return `No release of ${name} newer than ${highest} and outside the lifecycle rule fits every parent: ${needs}.`;
  }
  const lock = await readFile(join(cwd, lockName), "utf8");
  await writeFile(join(cwd, "package.json"), withOverride(manifest, manager.section, name, target));
  if (lockName === "package-lock.json") await writeFile(join(cwd, lockName), forgetLocked(lock, name));
  let failure: string | undefined;
  try {
    await run(manager.command, [...manager.install], cwd);
    // npm's first pass can leave a new nested dependency out, which `npm ci` then rejects; the second adds it.
    if (lockName === "package-lock.json") await run(manager.command, [...manager.install], cwd);
    const locked = [...((await collectLockData(cwd)).versions.get(name) ?? [])];
    if (locked.length === 0 || locked.some(affected))
      failure = `${manager.command} did not apply the ${name} override to the lockfile.`;
  } catch (error) {
    const detail = error instanceof Error ? error.message.trim().split("\n").slice(-3).join(" ") : String(error);
    failure = `${manager.command} could not refresh the lockfile: ${detail}`;
  }
  if (failure) {
    await writeFile(join(cwd, "package.json"), manifest);
    await writeFile(join(cwd, lockName), lock);
  }
  return failure;
}

/** The transitive npm findings of the root package, grouped by package, with what their rules call affected. */
async function transitivePackages(result: ScanResult) {
  const rules = new Map((await loadPackageRules()).map((rule) => [rule.id, rule]));
  const packages = new Map<string, { findings: Finding[]; vers: string[] }>();
  for (const finding of result.findings) {
    const rule = rules.get(finding.ruleId);
    if (!rule || !finding.dependencyPath || !NAME.test(rule.package)) continue;
    const entry = packages.get(rule.package) ?? { findings: [], vers: [] };
    entry.findings.push(finding);
    entry.vers.push(rule.vers ?? "vers:npm/*");
    packages.set(rule.package, entry);
  }
  return [...packages].sort(([a], [b]) => a.localeCompare(b));
}

/** Copies the override the temporary manifest now holds for `name` into the repository's manifest text. */
async function pin(cwd: string, manifest: string, section: readonly string[], name: string): Promise<string> {
  let pinned: unknown = parse(await readFile(join(cwd, "package.json"), "utf8"));
  for (const key of [...section, name]) pinned = object(pinned)[key];
  return typeof pinned === "string" ? withOverride(manifest, section, name, pinned) : manifest;
}

/**
 * Overrides each transitive end-of-life package with a release every parent accepts, and refreshes the lockfile. All
 * work happens in a temporary copy of package.json and the lockfile, so no repository script, hook or configuration
 * runs; the repository itself is only read.
 */
export async function planTransitiveOverrides(
  result: ScanResult,
  refuse: Refuse,
  run: PackageManagerRun = runPackageManager,
): Promise<FilePatch[]> {
  const packages = await transitivePackages(result);
  if (packages.length === 0) return [];
  const decline = (findings: Finding[], reason: string): void => {
    for (const finding of findings) refuse(finding, `${reason} Path: ${finding.dependencyPath?.join(" > ")}.`);
  };
  const all = packages.flatMap(([, entry]) => entry.findings);
  const project = (await unpickedReason(result.root, "An override version")) ?? (await readProject(result.root));
  if (typeof project === "string") {
    decline(all, project);
    return [];
  }
  const manager = managers[project.lockName];
  const cwd = await mkdtemp(join(tmpdir(), "offing-override-"));
  try {
    // packageManager is dropped so Corepack never downloads what the repository names.
    const copy = JSON.stringify({ ...object(parse(project.manifest)), packageManager: undefined }, null, 2);
    await writeFile(join(cwd, "package.json"), `${copy}\n`);
    await writeFile(join(cwd, project.lockName), project.lock);
    let manifest = project.manifest;
    for (const [name, { findings, vers }] of packages) {
      const inRoot = findings.filter((finding) => finding.location.path === "package.json");
      decline(
        findings.filter((finding) => !inRoot.includes(finding)),
        "Only the root package.json is supported.",
      );
      if (inRoot.length === 0) continue;
      const affected = (version: string) => vers.some((range) => versContains(range, version));
      const failure = await override(run, cwd, manager, project.lockName, name, affected).catch(
        (error: unknown) => `Could not check ${name}: ${error instanceof Error ? error.message : String(error)}`,
      );
      if (failure) decline(inRoot, failure);
      else manifest = await pin(cwd, manifest, manager.section, name);
    }
    if (manifest === project.manifest) return [];
    const lock = await readFile(join(cwd, project.lockName), "utf8");
    return [diffFor("package.json", project.manifest, manifest), diffFor(project.lockName, project.lock, lock)].filter(
      (patch) => patch !== undefined,
    );
  } finally {
    await rm(cwd, { recursive: true, force: true });
  }
}

const FIXER = "npm-transitive-override";

/** Appends the overrides to the plan, unless another fixer already edits a file they would rewrite. */
export async function addTransitiveOverrides(result: ScanResult, plan: FixPlan, run?: PackageManagerRun) {
  const refuse: Refuse = (finding, reason) =>
    plan.refusals.push({
      fixer: FIXER,
      findingId: finding.id,
      ruleId: finding.ruleId,
      path: finding.location.path,
      ...(finding.location.line === undefined ? {} : { line: finding.location.line }),
      reason,
    });
  const patches = await planTransitiveOverrides(result, refuse, run);
  if (patches.some(({ path }) => plan.patches.some((patch) => patch.path === path))) {
    process.stderr.write("warning: apply the other package fixes first, then run --lockfile again.\n");
    return;
  }
  plan.patches.push(...patches.map((patch) => ({ ...patch, fixer: FIXER })));
}
