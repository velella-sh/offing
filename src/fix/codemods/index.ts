import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";
import { unpickedReason } from "../../cooldown.js";
import { loadDataFile } from "../../ebb-data.js";
import { defineCodemod } from "../kit/define.js";
import type { Finding } from "../../domain.js";
import type { FilePatch, Refuse } from "../types.js";
import { planCoordinateReplacements, reviewedSuccessors } from "./packages/coordinates.js";
import { planManifestReplacements, standaloneSuccessor, type PackageRename } from "./packages/index.js";
import { isSpecifierFinding } from "./packages/specifiers.js";
import { diffFor } from "./shared/edits.js";
import { readRepositoryFile } from "./shared/source.js";

/** Only these npm rules have an independently reviewed, import-compatible successor in the bundled Ebb data. */
const compatibleRules = [
  "npm.package.boom.deprecated",
  "npm.package.cryptiles.deprecated",
  "npm.package.sntp.deprecated",
  "npm.package.koa-router.deprecated",
  "npm.package.sourcemap-codec.deprecated",
  "npm.package.babel-eslint.deprecated",
  "npm.package.node-sass.deprecated",
  "npm.package.node-sass.eol",
  "npm.package.rollup-plugin-terser.deprecated",
  "npm.package.rollup-plugin-babel.deprecated",
  "npm.package.i18next-parser.deprecated",
  "npm.package.hapi.joi.deprecated",
  "npm.package.jade.deprecated",
  "npm.package.node-pre-gyp.deprecated",
  "npm.package.humanwhocodes-config-array.deprecated",
  "npm.package.humanwhocodes-object-schema.deprecated",
];

const pythonImportRules = ["python.package.pep8.deprecated"];

/** Compatibility was reviewed against the bundled pair. A downloaded rule may remove or supersede it. */
async function compatibleRenames(
  activeRules: readonly RegistryV2Rule[],
  ecosystem: "npm" | "pypi" = "npm",
  ids: readonly string[] = compatibleRules,
): Promise<ReadonlyMap<string, PackageRename>> {
  const { rules } =
    ecosystem === "npm"
      ? await import("@velella/ebb/data/ecosystems/npm")
      : await import("@velella/ebb/data/ecosystems/python");
  const renames = new Map<string, PackageRename>();
  for (const id of ids) {
    const reviewed = standaloneSuccessor(
      rules.find((rule) => rule.id === id),
      ecosystem,
    );
    const active = standaloneSuccessor(
      activeRules.find((rule) => rule.id === id),
      ecosystem,
    );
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
  codemod: PackageRename;
  usages: Usage[];
}

/**
 * Rewrites the module specifier of every `import`, `require`, and dynamic `import()` the usage analysis found for a
 * deprecated package, in place of the successor the rule names. Supported manifest swaps use explicit successor
 * ranges and only proceed when the project can keep its package-manager state consistent offline.
 */
export const renameCodemodsFixer = defineCodemod({
  id: "codemods",
  rules: ["npm.package.*", "python.package.*", ...Object.keys(reviewedSuccessors)],
  automates: [...compatibleRules, ...pythonImportRules, ...Object.keys(reviewedSuccessors)],
  async plan(result, refuse) {
    if (result.findings.length === 0) return [];
    const npm = result.findings.some(({ ruleId }) => ruleId.startsWith("npm.package."));
    const hasPep8 = result.findings.some(({ ruleId }) => pythonImportRules.includes(ruleId));
    const rules = npm ? validateRegistryV2(await loadDataFile("registry/npm.json")).rules : [];
    const pyRules = hasPep8 ? validateRegistryV2(await loadDataFile("registry/python.json")).rules : [];
    const renames = new Map<string, PackageRename>([
      ...(npm ? await compatibleRenames(rules, "npm", compatibleRules) : []),
      ...(hasPep8 ? await compatibleRenames(pyRules, "pypi", pythonImportRules) : []),
    ]);
    const compatible = result.findings.filter(
      ({ ruleId }) => compatibleRules.includes(ruleId) || pythonImportRules.includes(ruleId),
    );
    const held = await unpickedReason(result.root, "The replacement package's version");
    if (held !== undefined) {
      for (const finding of compatible) refuse?.(finding, held);
      return [];
    }
    const imports = compatible.filter((finding) => !isSpecifierFinding(finding));
    const { edits, tracked } = renameTargets(imports, renames, refuse);
    const { patches, originals, updated, failures } = await rewriteImports(result.root, edits);
    refuseUnrenamed(tracked, originals, updated, failures, refuse);
    return [
      ...patches,
      ...(await planManifestReplacements(
        result,
        rules,
        renames,
        unpatchedImports(imports, tracked, originals),
        refuse,
      )),
      ...(await planCoordinateReplacements(result, refuse)),
    ];
  },
});

/** The patch for each file with an import to rename, with the lines before and after for the refusals. */
async function rewriteImports(root: string, edits: ReturnType<typeof renameTargets>["edits"]) {
  const patches: FilePatch[] = [];
  const originals = new Map<string, string[]>();
  const updated = new Map<string, string[]>();
  const failures = new Map<string, string>();
  for (const [path, lines] of [...edits].sort(([a], [b]) => a.localeCompare(b))) {
    const source = await readRepositoryFile(root, path);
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
  return { patches, originals, updated, failures };
}

/** Any known import left unchanged prevents swapping its manifest dependency. */
function unpatchedImports(
  findings: readonly Finding[],
  tracked: readonly Tracked[],
  originals: ReadonlyMap<string, string[]>,
): Set<string> {
  const skipped = new Set(
    findings
      .filter(({ usages }) =>
        usages?.some(
          ({ kind, location }) => kind === "import" && (location.line === undefined || location.column === undefined),
        ),
      )
      .map(({ id }) => id),
  );
  for (const { finding, usages, codemod } of tracked) {
    if (
      usages.some(({ path, line, column }) => {
        const original = originals.get(path)?.[line - 1];
        return original === undefined || renameSpecifier(original, [column, codemod]) === original;
      })
    )
      skipped.add(finding.id);
  }
  return skipped;
}

/** The findings that name a successor this codemod can rename, and the import usages each one covers. */
function renameTargets(
  findings: readonly Finding[],
  renames: ReadonlyMap<string, PackageRename>,
  refuse: Refuse | undefined,
): { edits: Map<string, Map<number, Map<number, PackageRename>>>; tracked: Tracked[] } {
  const edits = new Map<string, Map<number, Map<number, PackageRename>>>();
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
      const lines = edits.get(usage.path) ?? new Map<number, Map<number, PackageRename>>();
      const columns = lines.get(usage.line) ?? new Map<number, PackageRename>();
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

/** Replaces only the quoted module specifier at the observed column, or a reviewed Python import. */
function renameSpecifier(line: string, [column, { from, to }]: [number, PackageRename]): string {
  const start = column - 1;
  const finish = start + from.length;
  const quote = line[start - 1];
  if (quote !== '"' && quote !== "'" && quote !== "`") {
    return from === "pep8" ? renamePythonImport(line, start, finish, from, to) : line;
  }
  if (line.slice(start, finish) !== from || line[finish] !== quote) return line;
  return line.slice(0, start) + to + line.slice(finish);
}

function renamePythonImport(line: string, start: number, finish: number, from: string, to: string): string {
  if (line.slice(start, finish) !== from) return line;
  const prefix = line.slice(0, start).trimEnd();
  if (prefix === "from" && (line[finish] === "." || line[finish] === " " || line[finish] === "\t")) {
    return line.slice(0, start) + to + line.slice(finish);
  }
  if (prefix !== "import") return line;
  if (line.slice(finish).startsWith(" as ")) return line.slice(0, start) + to + line.slice(finish);
  return finish === line.length || /^[\s#]/.test(line[finish] ?? "")
    ? `${line.slice(0, start)}${to} as ${from}${line.slice(finish)}`
    : line;
}

/** Why no import specifier was renamed: a subpath import names the package but is not the package itself. */
function refusalReason(usages: Usage[], originals: ReadonlyMap<string, string[]>, codemod: PackageRename): string {
  const namesSubpath = usages.some(({ path, line, column }) =>
    originals.get(path)?.[line - 1]?.startsWith(`${codemod.from}/`, column - 1),
  );
  return namesSubpath
    ? "The import is a subpath of the deprecated package, not the package itself."
    : "The import specifier did not match the rename.";
}
