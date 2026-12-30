// The `purl` subpath, not the package root: a browser build of the root bundles all of Ebb's data.
import { parseVersLenient, ruleCoversRange } from "@velella/ebb/purl";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import semver from "semver";

/** Ebb's verdict on whether one rule covers a version. Which rules are candidates stays the detector's choice. */
export { ruleCovers } from "@velella/ebb/purl";

/** A semver range as VERS ranges, one for each `||` alternative that admits a version. */
function versRanges(range: string, scheme: string): string[] {
  // Loose, for image tags such as `24.04`.
  return new semver.Range(range, { loose: true }).set.flatMap((comparators) => {
    if (semver.minVersion(comparators.map(({ value }) => value).join(" ")) === null) return [];
    const bounds = comparators.filter(({ value }) => value !== "");
    const sorted = [...bounds].sort((left, right) => semver.compare(left.semver, right.semver));
    const exact = bounds.find(({ operator }) => operator === "");
    const lower = sorted.filter(({ operator }) => operator.startsWith(">")).at(-1);
    const upper = sorted.find(({ operator }) => operator.startsWith("<"));
    if (exact) return [`vers:${scheme}/${exact.semver.version}`];
    if (lower && upper && semver.eq(lower.semver, upper.semver)) return [`vers:${scheme}/${lower.semver.version}`];
    const constraints = [lower, upper].flatMap((item) => (item ? [`${item.operator}${item.semver.version}`] : []));
    return [`vers:${scheme}/${constraints.join("|") || "*"}`];
  });
}

/** Whether Ebb judges `rule` to cover any version the semver range admits. */
export function ruleOverlaps(rule: RegistryV2Rule, range: string): boolean {
  const { scheme } = parseVersLenient(rule.vers);
  return versRanges(range, scheme).some((vers) => /^(partly-)?affected$/.test(ruleCoversRange(rule, vers)));
}
