import { readFile } from "node:fs/promises";

import semver from "semver";

import type { SourceUsage } from "../../domain.js";
import { impactFor } from "../../source-usage.js";
import type { DetectorAnalysis, DetectorFinding, DetectorUnclassifiedReference } from "../../sdk.js";
import { sourceFileEntries, type SourceFile } from "../../source-files.js";
import { emptyLockData } from "./lockfiles/shared.js";
import { loadPackageRules, matchPackageRules, type MatchedPackageRule } from "./rules.js";
import { importSpecifiers, type ImportSpecifier } from "./specifiers.js";

const SKIPPED = /(?:^|\/)(?:fixtures|__fixtures__|testdata|vendor)\//;

type PackageRules = Parameters<typeof matchPackageRules>[1];

function specifierFinding(
  { rule, range }: MatchedPackageRule,
  specifier: ImportSpecifier,
  file: SourceFile,
  excerpt: string,
): DetectorFinding {
  const { line, column, text } = specifier;
  const usage: SourceUsage = {
    kind: "import",
    language: file.language,
    symbol: text,
    location: { path: file.path, line, column },
    excerpt,
  };
  return {
    id: `${rule.id}:${file.path}:${line}`,
    ruleId: rule.id,
    title: rule.title,
    summary: `${rule.package} is imported as ${text}. ${rule.summary}`,
    severity: rule.severity,
    ...(semver.valid(range) ? {} : { confidence: "range" as const }),
    location: { path: file.path, line },
    ...(rule.replacement ? { replacement: rule.replacement } : {}),
    ...(rule.requires ? { requires: rule.requires } : {}),
    ...(rule.deadline ? { deadline: rule.deadline } : {}),
    ...(rule.migration ? { migration: rule.migration } : {}),
    sources: rule.sources,
    // shortcut: only the import line counts as usage; run the rule's matchers on `npm:` imports if call sites matter.
    usages: [usage],
    impact: impactFor([usage]),
  };
}

function findingsFor(specifier: ImportSpecifier, rules: PackageRules, file: SourceFile, excerpt: string) {
  const range = specifier.range || "*";
  const project = {
    directory: file.path,
    manifestPath: file.absolutePath,
    contents: "",
    manifest: { dependencies: { [specifier.name]: range } },
    resolved: new Map<string, Set<string>>(),
    graph: emptyLockData().graph,
  };
  return matchPackageRules(project, rules).map((match) => specifierFinding(match, specifier, file, excerpt));
}

/** The `npm:` and `jsr:` dependencies Deno and Bun scripts import without a manifest. */
export async function scanScripts(root: string): Promise<DetectorAnalysis & { findings: DetectorFinding[] }> {
  const findings: DetectorFinding[] = [];
  const unclassified: DetectorUnclassifiedReference[] = [];
  let rules: PackageRules | undefined;
  const files = sourceFileEntries(root, {
    include: (language) => language === "javascript" || language === "typescript",
  });
  for await (const file of files) {
    if (SKIPPED.test(file.path)) continue;
    const source = await readFile(file.absolutePath, "utf8").catch(() => "");
    if (!/["'`](?:npm|jsr):/.test(source)) continue;
    const lines = source.split("\n");
    const { literal, computed } = importSpecifiers(source, file.language);
    const unknown = (component: string, reference: string, line: number, reason: string) =>
      unclassified.push({ component, reference, reason, location: { path: file.path, line } });
    for (const { text, line } of computed) unknown("import", text, line, "the specifier is computed at run time");
    for (const specifier of literal) {
      if (specifier.registry === "jsr") {
        unknown("jsr", specifier.text, specifier.line, "Offing has no lifecycle data for JSR packages");
        continue;
      }
      rules ??= await loadPackageRules();
      findings.push(...findingsFor(specifier, rules, file, (lines[specifier.line - 1] ?? "").trim()));
    }
  }
  return { findings, unclassified };
}
