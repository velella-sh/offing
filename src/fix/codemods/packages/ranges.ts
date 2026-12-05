import { parseVers, type VersRange } from "@velella/ebb/vers/index";
import semver from "semver";

function successorRange(range: VersRange, join: string): string | undefined {
  const [first, second, ...rest] = range.constraints;
  if (!first || rest.length > 0) return undefined;
  if (second && (!first.comparator.startsWith(">") || !second.comparator.startsWith("<"))) return undefined;
  return range.constraints
    .map(({ comparator, version }) => (comparator === "=" ? version : comparator + version))
    .join(join);
}

/** Translate only ranges that can retain the declaration's npm style without selecting a release. */
export function npmRange(original: string, vers: string): string | undefined {
  const range = parseVers(vers);
  if (!["npm", "semver"].includes(range.scheme) || semver.validRange(original) === null) return undefined;
  const target = successorRange(range, " ");
  if (!target || semver.validRange(target) === null) return undefined;
  if (semver.valid(original)) {
    const version = semver.valid(target);
    return version ? (original.startsWith("v") ? "v" : "") + version : undefined;
  }
  const style = original[0] ?? "";
  if (/^[~^]\d+(?:\.\d+){0,2}$/.test(original)) return prefixedRange(target, style);
  if (/^[<>]/.test(original) && !original.includes("||") && /^[<>]/.test(target)) return target;
  return undefined;
}

function prefixedRange(target: string, style: string): string | undefined {
  if (target.startsWith(style)) return target;
  const bounds = /^>=(\d+\.\d+\.\d+) <(\d+\.\d+\.\d+)$/.exec(target);
  if (!bounds) return undefined;
  const candidate = style + bounds[1];
  // npm excludes prereleases by default. Normalize the numeric upper bound to its caret/tilde form.
  return semver.validRange(candidate) === `${target}-0` ? candidate : undefined;
}

const pythonVersion = /^(?:\d+!\d+|\d+)(?:\.\d+)*(?:(?:a|b|rc|\.post|\.dev)\d+)*(?:\+[a-z0-9]+(?:[._-][a-z0-9]+)*)?$/i;

/** Exact pins stay exact. Comparator ranges retain their operators and spacing between clauses. */
export function pythonRange(original: string, vers: string, poetry = false): string | undefined {
  const range = parseVers(vers);
  if (range.scheme !== "pypi" || !range.constraints.every(({ version }) => pythonVersion.test(version)))
    return undefined;
  const target = successorRange(range, ",");
  if (!target) return undefined;
  const exact = range.constraints.length === 1 && range.constraints[0]?.comparator === "=";
  if (poetry && pythonVersion.test(original)) return exact ? target : undefined;
  const clauses = original.split(/(,\s*)/);
  const versions = clauses.filter((_, index) => index % 2 === 0);
  if (versions.length !== range.constraints.length) return undefined;
  const formatted = formatPythonClauses(versions, range);
  return (
    formatted && clauses.map((clause, index) => (index % 2 === 0 ? (formatted[index / 2] ?? clause) : clause)).join("")
  );
}

function formatPythonClauses(versions: string[], range: VersRange): string[] | undefined {
  const formatted: string[] = [];
  for (const [index, raw] of versions.entries()) {
    const clause = /^(==|>=|<=|>|<)([ \t]*)(\S+)$/.exec(raw);
    const target = range.constraints[index];
    if (!clause?.[3] || !target || !pythonVersion.test(clause[3])) return undefined;
    if (clause[1] !== (target.comparator === "=" ? "==" : target.comparator)) return undefined;
    formatted.push(clause[1] + clause[2] + target.version);
  }
  return formatted;
}
