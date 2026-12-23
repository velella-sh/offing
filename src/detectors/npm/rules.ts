import semver from "semver";

import { loadDataFile } from "../../ebb-data.js";
import { parsePurl } from "@velella/ebb/purl";
import type { DeprecationRule, SourceUsage, UsageMatcher } from "../../domain.js";
import { relativePosix } from "../../paths.js";
import { required } from "../../required.js";
import { isComponentImpactRule } from "../../lifecycle-event.js";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { DetectorFinding } from "../../sdk.js";
import { impactFor } from "../../source-usage.js";
import { parseVers, versContains } from "@velella/ebb/vers/index";
import { packageMentions } from "../../usage/mentions.js";
import { usagesOwnedBy } from "../../workspaces.js";
import { shortestDependencyPath } from "./dependency-graph.js";
import { declarationLine, declaredDependencies } from "./manifest.js";
import type { NpmProject } from "./project.js";
import type { NodeRule } from "./runtime.js";

export interface PackageRule extends DeprecationRule {
  vers?: string;
  package: string;
  usage?: UsageMatcher[];
}

export interface MatchedPackageRule {
  rule: PackageRule;
  project: NpmProject;
  range: string;
  section: string;
  via?: string[];
}

/** Express exact exclusions as disjoint intervals so each exclusion adds only one range. */
function allowedIntervals(excluded: string[]): string[] {
  const intervals: string[] = [];
  let lower = "";
  for (const version of [...new Set(excluded)].sort(semver.compare)) {
    intervals.push(`${lower}<${version}`);
    lower = `>${version} `;
  }
  return [...intervals, lower.trimEnd()];
}

function declaredVersionsAffected(vers: string, declared: string): boolean {
  const parsed = parseVers(vers);
  if (parsed.all) return true;
  const alternatives = parsed.constraints.filter((item) => item.comparator === "=").map((item) => item.version);
  const bounds = parsed.constraints.filter((item) => item.comparator !== "=" && item.comparator !== "!=");
  for (let index = 0; index < bounds.length; index++) {
    const bound = required(bounds[index], "constraint bound");
    if (bound.comparator.startsWith("<")) {
      alternatives.push(`${bound.comparator}${bound.version}`);
    } else {
      const next = bounds[index + 1];
      alternatives.push(`${bound.comparator}${bound.version}${next ? ` ${next.comparator}${next.version}` : ""}`);
      if (next) index++;
    }
  }
  const ranges = alternatives.length === 0 && bounds.length === 0 ? ["*"] : alternatives;
  const excluded = parsed.constraints.filter(({ comparator }) => comparator === "!=").map(({ version }) => version);
  if (excluded.length === 0) return ranges.some((range) => semver.intersects(declared, range));
  const intervals = allowedIntervals(excluded);
  const declaredAlternatives = declared.split("||");
  return declaredAlternatives.some((requested) =>
    ranges.some((range) =>
      intervals.some((interval) => semver.minVersion(`${requested} ${range} ${interval}`) !== null),
    ),
  );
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
function declaredDependencyAffected(project: NpmProject, rulePackage: string, vers: string, range: string): boolean {
  const declaredRange = semver.validRange(range);
  if (!declaredRange) return false;
  const resolved = [...(project.resolved.get(rulePackage) ?? [])].filter((version) =>
    semver.satisfies(version, declaredRange),
  );
  return resolved.length > 0
    ? resolved.some((version) => versContains(vers, version))
    : declaredVersionsAffected(vers, declaredRange);
}

/** Not declared here: report it when a lockfile shows a declared dependency pulling it in, with that path. */
function transitiveMatch(
  project: NpmProject,
  rule: PackageRule,
  vers: string | undefined,
  declared: Map<string, { range: string; section: string }>,
): MatchedPackageRule | undefined {
  // Check the cheap version conditions before walking the lockfile graph: most rules name packages the lockfile never
  // resolves, and a graph walk per rule per project dominated scans of large monorepos.
  const versions = [...(project.resolved.get(rule.package) ?? [])];
  if (versions.length === 0) return undefined;
  if (vers && !parseVers(vers).all && !versions.some((version) => versContains(vers, version))) return undefined;
  const via = shortestDependencyPath(project.graph, declared.keys(), rule.package);
  if (!via) return undefined;
  const root = required(declared.get(required(via[0], "dependency path")), "direct dependency");
  return { rule, project, range: root.range, section: root.section, via };
}

export function matchPackageRules(project: NpmProject, packageRules: readonly PackageRule[]): MatchedPackageRule[] {
  const declared = declaredDependencies(project.manifest);
  const matched: MatchedPackageRule[] = [];
  for (const { vers, ...rule } of packageRules) {
    const dependency = declared.get(rule.package);
    if (!dependency) {
      const transitive = transitiveMatch(project, rule, vers, declared);
      if (transitive) matched.push(transitive);
      continue;
    }
    if (vers && !parseVers(vers).all && !declaredDependencyAffected(project, rule.package, vers, dependency.range))
      continue;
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
