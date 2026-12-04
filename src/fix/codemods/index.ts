import { parsePurl } from "@velella/ebb/purl";
import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";
import { loadDataFile } from "../../ebb-data.js";
import { defineCodemod } from "../kit/define.js";
import type { Finding } from "../../domain.js";
import type { FilePatch, Refuse } from "../types.js";
import { diffFor } from "./shared/edits.js";
import { readRepositoryFile } from "./shared/source.js";

interface RenameCodemod {
  from: string;
  to: string;
}

/** Only these npm rules have an independently reviewed, import-compatible successor in the bundled Ebb data. */
const compatibleRules = [
  "npm.package.boom.deprecated",
  "npm.package.cryptiles.deprecated",
  "npm.package.sntp.deprecated",
  "npm.package.koa-router.deprecated",
  "npm.package.sourcemap-codec.deprecated",
];

function npmName(purl: string): string | undefined {
  const { type, namespace, name } = parsePurl(purl);
  return type === "npm" ? (namespace ? `${namespace}/${name}` : name) : undefined;
}

function renameFor(rule?: RegistryV2Rule): RenameCodemod | undefined {
  const [successor, ...others] = rule?.replacements ?? [];
  if (!rule || successor?.kind !== "successor" || others.length > 0) return undefined;
  const from = npmName(rule.purl);
  const to = npmName(successor.purl);
  return from && to && from !== to ? { from, to } : undefined;
}

/** Compatibility was reviewed against the bundled pair. A downloaded rule may remove or supersede it. */
async function compatibleRenames(): Promise<ReadonlyMap<string, RenameCodemod>> {
  const [{ rules }, registry] = await Promise.all([
    import("@velella/ebb/data/npm"),
    loadDataFile("registry/npm.json").then(validateRegistryV2),
  ]);
  const renames = new Map<string, RenameCodemod>();
  for (const id of compatibleRules) {
    const reviewed = renameFor(rules.find((rule) => rule.id === id));
    const active = renameFor(registry.rules.find((rule) => rule.id === id));
    if (active && active.from === reviewed?.from && active.to === reviewed.to) renames.set(id, active);
  }
  return renames;
}

interface Usage {
  path: string;
  line: number;
  column: number;
}

interface Tracked {
  finding: Finding;
  codemod: RenameCodemod;
  usages: Usage[];
}

/**
 * Rewrites the module specifier of every `import`, `require`, and dynamic `import()` the usage analysis found for a
 * deprecated package, in place of the successor the rule names. It edits source files only: the dependency
 * declaration is left to the migration, because choosing a version needs the network. Subpath imports such as
 * `koa-router/types` are left alone.
 */
export const renameCodemodsFixer = defineCodemod({
  id: "codemods",
  rules: compatibleRules,
  async plan(result, refuse) {
    if (result.findings.length === 0) return [];
    const { edits, tracked } = renameTargets(result.findings, await compatibleRenames(), refuse);
    const patches: FilePatch[] = [];
    const originals = new Map<string, string[]>();
    const updated = new Map<string, string[]>();
    const failures = new Map<string, string>();
    for (const [path, lines] of [...edits].sort(([a], [b]) => a.localeCompare(b))) {
      const source = await readRepositoryFile(result.root, path);
      if ("reason" in source) {
        failures.set(path, source.reason);
        continue;
      }
      const original = source.text.split("\n");
      const text = original
        .map((line, index) => {
          const renames = lines.get(index + 1);
          if (!renames) return line;
          return [...renames].sort(([a], [b]) => b - a).reduce(renameSpecifier, line);
        })
        .join("\n");
      originals.set(path, original);
      updated.set(path, text.split("\n"));
      const patch = diffFor(path, source.text, text);
      if (patch !== undefined) patches.push(patch);
    }
    refuseUnrenamed(tracked, originals, updated, failures, refuse);
    return patches;
  },
});

/** The findings that name a successor this codemod can rename, and the import usages each one covers. */
function renameTargets(
  findings: readonly Finding[],
  renames: ReadonlyMap<string, RenameCodemod>,
  refuse: Refuse | undefined,
): { edits: Map<string, Map<number, Map<number, RenameCodemod>>>; tracked: Tracked[] } {
  const edits = new Map<string, Map<number, Map<number, RenameCodemod>>>();
  const tracked: Tracked[] = [];
  for (const finding of findings) {
    const codemod = renames.get(finding.ruleId);
    if (!codemod) {
      refuse?.(finding, "The active Ebb rule does not name the reviewed import-compatible successor.");
      continue;
    }
    const usages = (finding.usages ?? []).flatMap(({ kind, location: { path, line, column } }) =>
      kind === "import" && line !== undefined && column !== undefined ? [{ path, line, column }] : [],
    );
    if (usages.length === 0) {
      refuse?.(finding, "No `import` statement was found to rename.");
      continue;
    }
    tracked.push({ finding, codemod, usages });
    for (const usage of usages) {
      const lines = edits.get(usage.path) ?? new Map<number, Map<number, RenameCodemod>>();
      const columns = lines.get(usage.line) ?? new Map<number, RenameCodemod>();
      columns.set(usage.column, codemod);
      lines.set(usage.line, columns);
      edits.set(usage.path, lines);
    }
  }
  return { edits, tracked };
}

/** Refuses each tracked finding none of whose import lines changed, with the file failure or the reason no specifier matched. */
function refuseUnrenamed(
  tracked: readonly Tracked[],
  originals: ReadonlyMap<string, string[]>,
  updated: ReadonlyMap<string, string[]>,
  failures: ReadonlyMap<string, string>,
  refuse: Refuse | undefined,
): void {
  for (const { finding, codemod, usages } of tracked) {
    const changed = usages.some(
      (usage) => updated.get(usage.path)?.[usage.line - 1] !== originals.get(usage.path)?.[usage.line - 1],
    );
    if (changed) continue;
    const reason =
      usages.map((usage) => failures.get(usage.path)).find((failure) => failure !== undefined) ??
      refusalReason(usages, originals, codemod);
    refuse?.(finding, reason);
  }
}

/** Replaces only the quoted module specifier at the observed column. */
function renameSpecifier(line: string, [column, { from, to }]: [number, RenameCodemod]): string {
  const start = column - 1;
  const finish = start + from.length;
  const quote = line[start - 1];
  if (quote !== '"' && quote !== "'" && quote !== "`") return line;
  if (line.slice(start, finish) !== from || line[finish] !== quote) return line;
  return line.slice(0, start) + to + line.slice(finish);
}

/** Why no import specifier was renamed: a subpath import names the package but is not the package itself. */
function refusalReason(usages: Usage[], originals: ReadonlyMap<string, string[]>, codemod: RenameCodemod): string {
  const namesSubpath = usages.some(({ path, line, column }) =>
    originals.get(path)?.[line - 1]?.startsWith(`${codemod.from}/`, column - 1),
  );
  return namesSubpath
    ? "The import is a subpath of the deprecated package, not the package itself."
    : "The import specifier did not match the rename.";
}
