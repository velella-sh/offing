import semver from "semver";

import { loadDataFile } from "../../ebb-data.js";
import { parsePurl } from "@velella/ebb/purl";
import type { SourceUsage } from "../../domain.js";
import { relativePosix } from "../../paths.js";
import { required } from "../../required.js";
import { ruleCovers, ruleOverlaps } from "../../verdict.js";
import { isComponentImpactRule } from "../../lifecycle-event.js";
import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";
import type { DetectorFinding } from "../../sdk.js";
import { impactFor } from "../../source-usage.js";
import { parseVers } from "@velella/ebb/purl";
import { packageMentions } from "../../usage/mentions.js";
import { usagesOwnedBy } from "../../workspaces.js";
import { shortestDependencyPath } from "./dependency-graph.js";
import { declarationLine, declaredDependencies } from "./manifest.js";
import type { NpmProject } from "./project.js";
import type { NodeRule } from "./runtime.js";

export type PackageRule = RegistryV2Rule & { package: string };

export interface MatchedPackageRule {
  rule: PackageRule;
  project: NpmProject;
  range: string;
  section: string;
  via?: string[];
}

/** The declared npm range as VERS ranges, one for each `||` alternative that admits a version. */
function declaredRanges(declared: string): string[] {
  return new semver.Range(declared).set.flatMap((comparators) => {
    if (semver.minVersion(comparators.map(({ value }) => value).join(" ")) === null) return [];
    const bounds = comparators.filter(({ value }) => value !== "");
    const sorted = [...bounds].sort((left, right) => semver.compare(left.semver, right.semver));
    const exact = bounds.find(({ operator }) => operator === "");
    const lower = sorted.filter(({ operator }) => operator.startsWith(">")).at(-1);
    const upper = sorted.find(({ operator }) => operator.startsWith("<"));
    if (exact) return [`vers:npm/${exact.semver.version}`];
    if (lower && upper && semver.eq(lower.semver, upper.semver)) return [`vers:npm/${lower.semver.version}`];
    const constraints = [lower, upper].flatMap((item) => (item ? [`${item.operator}${item.semver.version}`] : []));
    return [`vers:npm/${constraints.join("|") || "*"}`];
  });
}

/**
 * Whether the declared range can resolve to a version Ebb judges as covered. A listed version is asked about only
 * when npm can pick it: a VERS range would also count prereleases such as `7.21.4-esm` under `>=7.18.7`.
 */
function declaredVersionsAffected(rule: PackageRule, declared: string): boolean {
  const { constraints } = parseVers(rule.vers);
  const listed = constraints.filter(({ comparator }) => comparator === "=");
  if (listed.some(({ version }) => semver.satisfies(version, declared) && ruleCovers(rule, version))) return true;
  return listed.length < constraints.length && declaredRanges(declared).some((vers) => ruleOverlaps(rule, vers));
}

export async function loadPackageRules(): Promise<readonly PackageRule[]> {
  const registry = validateRegistryV2(await loadDataFile("registry/npm.json"));
  return registry.rules
    .filter((rule) => isComponentImpactRule(rule) && !rule.usage?.some(({ kind }) => kind === "symbol"))
    .flatMap((rule) => {
      const { type, namespace, name } = parsePurl(rule.purl);
      return type === "npm" ? [{ ...rule, package: namespace ? `${namespace}/${name}` : name }] : [];
    });
}

export async function loadNodeRules(): Promise<readonly NodeRule[]> {
  const registry = validateRegistryV2(await loadDataFile("registry/nodejs.json"));
  return registry.rules.flatMap<NodeRule>((rule) => {
    const hints = rule["x-nodejs"];
    const scheduled = rule.event === "scheduled-end-of-life";
    if (typeof hints?.major === "number") return [{ ...rule, major: hints.major, scheduled }];
    if (typeof hints?.maximumMajor === "number") return [{ ...rule, maximumMajor: hints.maximumMajor, scheduled }];
    return [];
  });
}

/** A declared dependency matches when its resolved (or, absent a lock, declared) versions fall in the rule's range. */
function declaredDependencyAffected(project: NpmProject, rule: PackageRule, range: string): boolean {
  const declaredRange = semver.validRange(range);
  if (!declaredRange) return false;
  const resolved = [...(project.resolved.get(rule.package) ?? [])].filter((version) =>
    semver.satisfies(version, declaredRange),
  );
  return resolved.length > 0
    ? resolved.some((version) => ruleCovers(rule, version))
    : declaredVersionsAffected(rule, declaredRange);
}

/** Not declared here: report it when a lockfile shows a declared dependency pulling it in, with that path. */
function transitiveMatch(
  project: NpmProject,
  rule: PackageRule,
  declared: Map<string, { range: string; section: string }>,
): MatchedPackageRule | undefined {
  // Check the cheap version conditions before walking the lockfile graph: most rules name packages the lockfile never
  // resolves, and a graph walk per rule per project dominated scans of large monorepos.
  const versions = [...(project.resolved.get(rule.package) ?? [])];
  if (versions.length === 0) return undefined;
  if (rule.vers && !parseVers(rule.vers).all && !versions.some((version) => ruleCovers(rule, version)))
    return undefined;
  const via = shortestDependencyPath(project.graph, declared.keys(), rule.package);
  if (!via) return undefined;
  const root = required(declared.get(required(via[0], "dependency path")), "direct dependency");
  return { rule, project, range: root.range, section: root.section, via };
}

export function matchPackageRules(project: NpmProject, packageRules: readonly PackageRule[]): MatchedPackageRule[] {
  const declared = declaredDependencies(project.manifest);
  const matched: MatchedPackageRule[] = [];
  for (const rule of packageRules) {
    const { vers } = rule;
    const dependency = declared.get(rule.package);
    if (!dependency) {
      const transitive = transitiveMatch(project, rule, declared);
      if (transitive) matched.push(transitive);
      continue;
    }
    if (vers && !parseVers(vers).all && !declaredDependencyAffected(project, rule, dependency.range)) continue;
    matched.push({ rule, project, range: dependency.range, section: dependency.section });
  }
  return matched;
}

/** A configuration file at the repository root serves every project in it. */
const sharedConfiguration = /^(?:\.[^/]*|[^/]*config[^/]*|package\.json)$/u;

const mentionKey = (directory: string, name: string): string => `${directory}\0${name}`;

/**
 * The project and package pairs where the matchers found no usage but a file of that project, or a shared
 * configuration, still names the package. Usage was not measured for those.
 */
export async function unmeasuredMentions(
  root: string,
  matched: readonly MatchedPackageRule[],
  usagesByRule: ReadonlyMap<string, SourceUsage[]>,
  projectDirectories: string[],
): Promise<Set<string>> {
  const unused = matched.filter(({ rule, project }) => {
    const usages = usagesByRule.get(rule.id) ?? [];
    return rule.usage?.length && usagesOwnedBy(usages, project.directory, projectDirectories).length === 0;
  });
  const mentions = await packageMentions(root, new Set(unused.map(({ rule }) => rule.package)));
  return new Set(
    unused
      .filter(({ rule, project }) => {
        const found = mentions.get(rule.package) ?? [];
        return (
          found.some(({ location }) => sharedConfiguration.test(location.path)) ||
          usagesOwnedBy(found, project.directory, projectDirectories).length > 0
        );
      })
      .map(({ rule, project }) => mentionKey(project.directory, rule.package)),
  );
}

export function matchedRuleFinding(
  root: string,
  { rule, project, range, section, via }: MatchedPackageRule,
  usagesByRule: Map<string, SourceUsage[]>,
  projectDirectories: string[],
  mentioned: ReadonlySet<string>,
): DetectorFinding {
  const resolved = [...(project.resolved.get(rule.package) ?? [])].sort(semver.compare);
  const resolvedText = resolved.length > 0 ? resolved.join(", ") : "not found in a supported lockfile";
  const line = declarationLine(project.contents, section, via?.[0] ?? rule.package);
  const path = relativePosix(root, project.manifestPath);
  // Each project reports the usages inside its own directory; the root keeps the ones outside every workspace.
  const usages = usagesOwnedBy(required(usagesByRule.get(rule.id), "usage"), project.directory, projectDirectories);
  // No matchers, or a mention they cannot read, means usage was not measured, not that there is none.
  const measured =
    Boolean(rule.usage?.length) && (usages.length > 0 || !mentioned.has(mentionKey(project.directory, rule.package)));
  return {
    id: `${rule.id}:${path}:${line}`,
    ruleId: rule.id,
    title: rule.title,
    summary: via
      ? `${rule.package} is not declared directly; ${via[0]} (declared in ${section} as ${range}) pulls it in; resolved: ${resolvedText}. ${rule.summary}`
      : `${rule.package} is declared in ${section} as ${range}; resolved: ${resolvedText}. ${rule.summary}`,
    severity: rule.severity,
    confidence: resolved.length > 0 ? "inferred-from-lock" : "range",
    location: { path, line },
    ...(via ? { dependencyPath: via } : {}),
    ...(rule.replacement ? { replacement: rule.replacement } : {}),
    ...(rule.requires ? { requires: rule.requires } : {}),
    ...(rule.deadline ? { deadline: rule.deadline } : {}),
    ...(rule.migration ? { migration: rule.migration } : {}),
    sources: rule.sources,
    ...(measured ? { usages, impact: impactFor(usages) } : {}),
  };
}
