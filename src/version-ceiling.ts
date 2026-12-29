import { versContains } from "@velella/ebb/purl";
import type { RegistryV2Rule } from "@velella/ebb/registry";

/**
 * Judges a version constraint by the newest release it still allows. A constraint with no upper bound, or in a
 * form not read here, returns nothing: a minimum version alone says nothing about what runs.
 */

export type Version = readonly [number, number, number];

interface Upper {
  version: Version;
  inclusive: boolean;
}

const CLAUSE = /^(\^|~>|~|>=|<=|==|!=|=|>|<)?v?(\d+(?:\.(?:\d+|[*x]))*)(?:-[\w.]+)?$/;
const WILDCARD = /[*x]/;

export function compareVersions(left: Version, right: Version): number {
  return left[0] - right[0] || left[1] - right[1] || left[2] - right[2];
}

function version(parts: readonly number[]): Version {
  return [parts[0] ?? 0, parts[1] ?? 0, parts[2] ?? 0];
}

/** The exclusive bound that follows segment `index`: `bump([9,5,1], 1)` is `9.6`. */
function bump(parts: readonly number[], index: number): Upper {
  return { version: version([...parts.slice(0, index), (parts[index] ?? 0) + 1]), inclusive: false };
}

/** The upper bound of one clause, `null` when it has none, `undefined` when it cannot be read. */
function clauseUpper(clause: string): Upper | null | undefined {
  const match = CLAUSE.exec(clause);
  if (!match) return clause === "*" ? null : undefined;
  const [, operator = "", text = ""] = match;
  const written = text.split(".");
  const wild = written.findIndex((part) => WILDCARD.test(part));
  const parts = (wild < 0 ? written : written.slice(0, wild)).map(Number);
  if (operator === ">" || operator === ">=" || operator === "!=") return null;
  if (operator === "^") return bump(parts, 0);
  // Composer's `~9.5` allows the rest of 9; LuaRocks' `~> 5.1` does not leave 5.1.
  if (operator === "~") return bump(parts, Math.max(0, parts.length - 2));
  if (operator === "~>") return bump(parts, parts.length - 1);
  if (operator === "<") return { version: version(parts), inclusive: false };
  if (wild >= 0) return bump(parts, parts.length - 1);
  return { version: version(parts), inclusive: true };
}

/** The lowest upper bound of one `AND` group. */
function groupUpper(group: string): Upper | undefined {
  const clauses = group
    .replace(/(\^|~>|~|>=|<=|==|!=|=|>|<)\s+/g, "$1")
    .replace(/,/g, " ")
    .trim()
    .split(/\s+/);
  let lowest: Upper | undefined;
  for (const clause of clauses) {
    const upper = clauseUpper(clause);
    if (upper === undefined) return undefined;
    if (upper && (!lowest || compareVersions(upper.version, lowest.version) < 0)) lowest = upper;
  }
  return lowest;
}

/** The first version a rule's VERS range names. */
function lineOf(rule: RegistryV2Rule): Version | undefined {
  const lower = />=(\d+(?:\.\d+)*)/.exec(rule.vers)?.[1];
  return lower === undefined ? undefined : version(lower.split(".").map(Number));
}

/**
 * The rule of the newest retired line `constraint` allows, or nothing when it also allows the line after the
 * newest retired one. `segment` and `step` name that next line: `(0, 1)` is the next major, `(1, 2)` the next
 * even minor.
 */
export function ceilingRule(
  rules: readonly RegistryV2Rule[],
  constraint: string,
  segment: number,
  step = 1,
): RegistryV2Rule | undefined {
  if (constraint.length > 256) return undefined;
  const uppers = constraint.split(/\s*\|\|?\s*/).map(groupUpper);
  const lines = rules
    .map((rule) => ({ rule, line: lineOf(rule) }))
    .filter((entry): entry is { rule: RegistryV2Rule; line: Version } => entry.line !== undefined)
    .sort((left, right) => compareVersions(left.line, right.line));
  const newest = lines.at(-1)?.line;
  if (!newest || uppers.some((upper) => upper === undefined)) return undefined;

  const next = version(newest.slice(0, segment + 1).map((part, index) => (index === segment ? part + step : part)));
  const permits = (line: Version): boolean =>
    uppers.some((upper) => {
      if (!upper) return false;
      const order = compareVersions(line, upper.version);
      return order < 0 || (upper.inclusive && order === 0);
    });
  return permits(next) ? undefined : lines.filter((entry) => permits(entry.line)).at(-1)?.rule;
}

/** The rule whose range contains this exact version. A rule with a malformed range is skipped. */
export function containingRule(rules: readonly RegistryV2Rule[], exact: string): RegistryV2Rule | undefined {
  return rules.find((rule) => {
    try {
      return versContains(rule.vers, exact);
    } catch {
      return false;
    }
  });
}
