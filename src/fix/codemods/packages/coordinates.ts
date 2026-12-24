/** Manifest swaps for Maven, Gradle, NuGet, Go and RubyGems, where a package is named by its coordinates. */
import { readdir } from "node:fs/promises";
import { basename, dirname, join, posix, resolve, sep } from "node:path";

import { parsePurl } from "@velella/ebb/purl";
import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";
import { parseVers } from "@velella/ebb/vers/index";

import type { Finding, ScanResult } from "../../../domain.js";
import { loadDataFile } from "../../../ebb-data.js";
import { sourceFileEntries } from "../../../source-files.js";
import type { FilePatch, Refuse } from "../../types.js";
import type { Edit } from "../shared/edits.js";
import { buildManifestPatch, manifestSource } from "./index.js";

/**
 * Successors reviewed as drop-in: the code builds unchanged apart from a Go import path. A rule is applied only while
 * its active data still names exactly this successor. Maven relocations and these NuGet renames publish the declared
 * version under the new name, so the version stays. No RubyGems rule names a single successor yet.
 */
export const reviewedSuccessors: Readonly<Record<string, string>> = {
  "java.maven.mysql.mysql-connector-java.relocated": "pkg:maven/com.mysql/mysql-connector-j",
  "java.maven.org.slf4j.slf4j-log4j12.relocated": "pkg:maven/org.slf4j/slf4j-reload4j",
  "java.maven.org.hibernate.hibernate-core.relocated": "pkg:maven/org.hibernate.orm/hibernate-core",
  "java.maven.org.hibernate.hibernate-entitymanager.relocated": "pkg:maven/org.hibernate.orm/hibernate-entitymanager",
  "java.maven.org.hibernate.hibernate-validator.relocated": "pkg:maven/org.hibernate.validator/hibernate-validator",
  "dotnet.package.stackexchange-redis-strongname.80b09be31d7b.deprecated": "pkg:nuget/StackExchange.Redis",
  "dotnet.package.polly-signed.640ed781fbe7.deprecated": "pkg:nuget/Polly",
  "go.module.github.com.streadway.amqp.deprecated": "pkg:golang/github.com/rabbitmq/amqp091-go",
};

// The first release of the fork has streadway/amqp's API and no dependencies. Hashes are from sum.golang.org.
const goReleases: Readonly<Record<string, { from: string[]; version: string; sum: string; goModSum: string }>> = {
  "github.com/rabbitmq/amqp091-go": {
    from: ["v1.0.0", "v1.1.0"],
    version: "v1.1.0",
    sum: "h1:qx8cGMJha71/5t31Z+LdPLdPrkj/BvD38cqC3Bi1pNI=",
    goModSum: "h1:ogQDLSOACsLPsIq0NpbtiifNZi2YOz0VTJ0kHRghqbM=",
  },
};

const registries: Readonly<Record<string, string>> = { java: "java", dotnet: "dotnet", go: "go", ruby: "ruby" };

interface Change {
  path: string;
  before: string;
  edits: Edit[];
}

interface Swap {
  from: string;
  to: string;
  vers?: string;
}

/** The coordinates a PURL names, the way its manifest writes them. */
function coordinates(purl: string): string {
  const { type, namespace, name } = parsePurl(purl);
  return namespace ? `${namespace}${type === "maven" ? ":" : "/"}${name}` : name;
}

function swapFor(rule: RegistryV2Rule | undefined, to: string): Swap | undefined {
  const [successor, ...others] = rule?.replacements ?? [];
  if (!rule || others.length > 0 || successor?.kind !== "successor" || successor.purl !== to) return undefined;
  return { from: coordinates(rule.purl), to: coordinates(to), ...(successor.vers ? { vers: successor.vers } : {}) };
}

const escape = (value: string): string => value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const blank = (value: string): string => value.replace(/[^\n]/g, " ");

/** The text of a one-based line and where it starts. */
function lineAt(source: string, line: number): { text: string; start: number } {
  const before = source.split("\n").slice(0, line - 1);
  const start = before.reduce((total, value) => total + value.length + 1, 0);
  return { text: source.slice(start).split(/\r?\n/, 1)[0] ?? "", start };
}

/** Every match of `name` on the finding's line, captured after a prefix that stays. */
function renameOnLine(source: string, line: number, pattern: RegExp, to: string): Edit[] {
  const { text, start } = lineAt(source, line);
  if (/^\s*(?:\/\/|\*|<!--)/.test(text)) return [];
  return [...text.matchAll(pattern)].map((match) => {
    const from = start + match.index + (match[1]?.length ?? 0);
    return { start: from, end: start + match.index + match[0].length, replacement: to };
  });
}

function pomEdits(source: string, { from, to }: Swap): Edit[] | string {
  const [group = "", artifact = ""] = from.split(":");
  const [nextGroup = "", nextArtifact = ""] = to.split(":");
  const tag = (name: string, value: string) => new RegExp(`(<${name}>\\s*)${escape(value)}(?=\\s*</${name}>)`);
  const visible = source.replace(/<!--[\s\S]*?-->|<exclusions>[\s\S]*?<\/exclusions>/g, blank);
  const edits: Edit[] = [];
  for (const block of visible.matchAll(/<dependency>[\s\S]*?<\/dependency>/g)) {
    if (tag("groupId", nextGroup).test(block[0]) && tag("artifactId", nextArtifact).test(block[0]))
      return "The successor is already declared.";
    const found = [tag("groupId", group).exec(block[0]), tag("artifactId", artifact).exec(block[0])] as const;
    if (!found[0] || !found[1]) continue;
    for (const [index, match] of found.entries()) {
      const start = block.index + (match?.index ?? 0) + (match?.[1]?.length ?? 0);
      const value = index === 0 ? group : artifact;
      edits.push({ start, end: start + value.length, replacement: index === 0 ? nextGroup : nextArtifact });
    }
  }
  return edits.length > 0 ? edits : "The dependency is not declared with literal Maven coordinates.";
}

function gradleEdits(source: string, line: number, { from, to }: Swap): Edit[] | string {
  if (new RegExp(`["']${escape(to)}[:"']`).test(source)) return "The successor is already declared.";
  const edits = renameOnLine(source, line, new RegExp(`(["'])${escape(from)}(?=[:"'])`, "g"), to);
  return edits.length > 0 ? edits : "The dependency is not declared as a literal coordinate string.";
}

function nugetEdits(source: string, line: number, { from, to }: Swap): Edit[] | string {
  const attribute = (name: string) => new RegExp(`(\\b(?:Include|Update)\\s*=\\s*["'])${escape(name)}(?=["'])`, "gi");
  if (attribute(to).test(source)) return "The successor is already referenced.";
  const edits = renameOnLine(source, line, attribute(from), to);
  return edits.length > 0 ? edits : "The package id is not a literal on the reference's line.";
}

function gemEdits(source: string, line: number, { from, to, vers }: Swap): Edit[] | string {
  const range = vers ? parseVers(vers).constraints : [];
  const [constraint] = range;
  if (range.length !== 1 || !constraint || !["=", ">="].includes(constraint.comparator))
    return "The Ebb rule does not name one successor version or floor.";
  const requirement = `${constraint.comparator === "=" ? "" : ">= "}${constraint.version}`;
  const { text, start } = lineAt(source, line);
  const match = new RegExp(`^(\\s*gem\\s+(["']))${escape(from)}\\2(\\s*,\\s*)(["'])[^"']*\\4(?!\\s*,\\s*["'])`).exec(
    text,
  );
  if (!match) return "The gem does not have one literal version requirement.";
  if (new RegExp(`^\\s*gem\\s+["']${escape(to)}["']`, "m").test(source)) return "The successor is already declared.";
  const [whole, prefix = "", quote = "", comma = "", versionQuote = ""] = match;
  const replacement = `${prefix}${to}${quote}${comma}${versionQuote}${requirement}${versionQuote}`;
  return [{ start, end: start + whole.length, replacement }];
}

/** Rewrite the import paths of the module's own files; a nested module keeps its imports. */
async function goImports(root: string, directory: string, { from, to }: Swap): Promise<Change[] | string> {
  const absolute = resolve(root, directory);
  const nested: string[] = [];
  const paths: string[] = [];
  for await (const { absolutePath } of sourceFileEntries(absolute, { include: (language) => language === "go" })) {
    paths.push(absolutePath);
  }
  for (const entry of await readdir(absolute, { recursive: true })) {
    if (basename(entry) === "go.mod" && entry !== "go.mod") nested.push(join(absolute, dirname(entry), sep));
  }
  // The package is named `amqp` at the old path and `amqp091` at the new one, so an unaliased import gets the old name.
  const name = from.slice(from.lastIndexOf("/") + 1);
  const imported = new RegExp(
    `^([ \\t]*(?:import[ \\t]+)?)(?:([A-Za-z_]\\w*|\\.)[ \\t]+)?"${escape(from)}"(?=[ \\t]*(?://.*)?\\r?$)`,
    "gm",
  );
  const changes: Change[] = [];
  for (const file of paths) {
    if (nested.some((prefix) => file.startsWith(prefix))) continue;
    const path = posix.join(directory, file.slice(absolute.length + 1));
    const source = await manifestSource(root, path);
    if ("reason" in source) return "Cannot verify the module's source imports.";
    const edits = [...source.text.matchAll(imported)].map((match) => ({
      start: match.index,
      end: match.index + match[0].length,
      replacement: `${match[1] ?? ""}${match[2] ?? name} "${to}"`,
    }));
    const mentions = source.text.split(`"${from}`).length - 1;
    if (mentions !== edits.length) return `An import of ${from} in ${path} needs a manual edit.`;
    if (edits.length > 0) changes.push({ path, before: source.text, edits });
  }
  return changes;
}

async function goChanges(root: string, path: string, source: string, line: number, swap: Swap) {
  const release = goReleases[swap.to];
  if (!release) return "No successor release is reviewed for this module.";
  if (/^\s*(?:replace|exclude)\b/m.test(source)) return "The module has `replace` or `exclude` directives.";
  if (source.includes(swap.to)) return "The successor is already declared.";
  const { text, start } = lineAt(source, line);
  const match = new RegExp(`^(\\s*(?:require\\s+)?)${escape(swap.from)}(\\s+)(v\\S+)(.*)$`).exec(text);
  const [, prefix = "", gap = "", current = "", rest = ""] = match ?? [];
  if (!match || rest.includes("indirect")) return "The module is not a direct requirement on the finding's line.";
  if (!release.from.includes(current)) return `Only ${release.from.join(" and ")} are reviewed for this successor.`;
  const directory = posix.dirname(path);
  if ((await readdir(resolve(root, directory))).includes("vendor")) return "The module vendors its dependencies.";
  const sums = await manifestSource(root, posix.join(directory, "go.sum"));
  if ("reason" in sums) return "The module has no readable go.sum to update.";
  const imports = await goImports(root, directory, swap);
  if (typeof imports === "string") return imports;
  // shortcut: the old module's go.sum lines stay, as another requirement may need them; `go mod tidy` drops them.
  const added = `${swap.to} ${release.version} ${release.sum}\n${swap.to} ${release.version}/go.mod ${release.goModSum}\n`;
  const after = [...sums.text.matchAll(/^.+$/gm)].find((entry) => entry[0] > added)?.index ?? sums.text.length;
  return [
    {
      path,
      before: source,
      edits: [{ start, end: start + text.length, replacement: `${prefix}${swap.to}${gap}${release.version}${rest}` }],
    },
    {
      path: posix.join(directory, "go.sum"),
      before: sums.text,
      edits: [{ start: after, end: after, replacement: added }],
    },
    ...imports,
  ];
}

/** A lockfile that pins the old name, which only the package manager can settle. */
async function lockRefusal(root: string, path: string): Promise<string | undefined> {
  const names = /\.(?:cs|fs|vb)proj$/i.test(path)
    ? ["packages.lock.json"]
    : /\.gradle(?:\.kts)?$/.test(path)
      ? ["gradle.lockfile"]
      : basename(path) === "Gemfile"
        ? ["Gemfile.lock"]
        : [];
  if (names.length === 0) return undefined;
  const entries = await readdir(resolve(root, posix.dirname(path)));
  const lock = entries.find((entry) => names.includes(entry));
  return lock ? `Cannot settle ${lock} offline for the successor package.` : undefined;
}

async function changesFor(root: string, finding: Finding, swap: Swap): Promise<Change[] | string> {
  if (finding.dependencyPath) return "The deprecated package is transitive.";
  const { path, line = 0 } = finding.location;
  const source = await manifestSource(root, path);
  if ("reason" in source) return source.reason;
  const locked = await lockRefusal(root, path);
  if (locked) return locked;
  const name = basename(path);
  if (name === "go.mod") return goChanges(root, path, source.text, line, swap);
  const edits =
    name === "pom.xml"
      ? pomEdits(source.text, swap)
      : /\.gradle(?:\.kts)?$/.test(name)
        ? gradleEdits(source.text, line, swap)
        : /\.(?:cs|fs|vb)proj$/i.test(name)
          ? nugetEdits(source.text, line, swap)
          : name === "Gemfile"
            ? gemEdits(source.text, line, swap)
            : "This manifest cannot be rewritten without its package manager.";
  return typeof edits === "string" ? edits : [{ path, before: source.text, edits }];
}

/** `reviewed` and `load` let tests supply a successor the bundled data does not have yet. */
export async function planCoordinateReplacements(
  result: ScanResult,
  refuse: Refuse | undefined,
  reviewed: Readonly<Record<string, string>> = reviewedSuccessors,
  load = async (registry: string): Promise<readonly RegistryV2Rule[]> =>
    validateRegistryV2(await loadDataFile(`registry/${registry}.json`)).rules,
): Promise<FilePatch[]> {
  const rules = new Map<string, readonly RegistryV2Rule[]>();
  const files = new Map<string, { before: string; edits: Edit[]; findings: Finding[]; changed: boolean }>();
  for (const finding of result.findings) {
    const to = reviewed[finding.ruleId];
    const registry = registries[finding.ruleId.split(".")[0] ?? ""];
    if (!to || !registry) continue;
    const active = rules.get(registry) ?? (await load(registry));
    rules.set(registry, active);
    const swap = swapFor(
      active.find(({ id }) => id === finding.ruleId),
      to,
    );
    if (!swap) continue;
    const changes = await changesFor(result.root, finding, swap);
    if (typeof changes === "string") {
      refuse?.(finding, changes);
      continue;
    }
    for (const { path, before, edits } of changes) {
      const group = files.get(path) ?? { before, edits: [], findings: [], changed: false };
      if (group.before !== before) group.changed = true;
      group.edits.push(...edits);
      group.findings.push(finding);
      files.set(path, group);
    }
  }
  return [...files].flatMap(([path, group]) => buildManifestPatch(path, group, refuse));
}
