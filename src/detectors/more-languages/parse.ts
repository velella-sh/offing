import type { Declaration } from "../declaration-detector.js";

const MAXIMUM_INPUT_BYTES = 1024 * 1024;
const MAXIMUM_LINE_LENGTH = 4096;

function lines(contents: string): string[] {
  if (Buffer.byteLength(contents, "utf8") > MAXIMUM_INPUT_BYTES) return [];
  return contents.split(/\r?\n/).map((line) => (line.length > MAXIMUM_LINE_LENGTH ? "" : line));
}

/** A quoted `lua` dependency with a version: `"lua >= 5.1, < 5.4"`. `lua-cjson` and the like do not match. */
const LUA_DEPENDENCY = /(["'])lua\s*((?:~>|[<>=~]=?)?\s*\d[^"']*)\1/;

export function parseRockspec(contents: string): Declaration[] {
  const found: Declaration[] = [];
  for (const [index, line] of lines(contents).entries()) {
    const value = LUA_DEPENDENCY.exec(line.replace(/^([^"']*)--.*$/, "$1"))?.[2]?.trim();
    if (value !== undefined) found.push({ value, line: index + 1 });
  }
  return found;
}

const PERL_REQUIREMENT = /^\s*requires\s*\(?\s*(["'])perl\1\s*(?:,|=>)\s*(["']?)([^"';)#]+)\2/;
/** `5.010` and `5.008001` are Perl's decimal form of 5.10.0 and 5.8.1. */
const DECIMAL = /^(\d+)\.(\d{1,6})$/;

function perlClause(clause: string): string {
  const [, operator = "", number = ""] = /^\s*([<>=!]*)\s*(.*?)\s*$/.exec(clause) ?? [];
  const decimal = DECIMAL.exec(number);
  const digits = decimal?.[2]?.padEnd(6, "0");
  const dotted = digits ? `${decimal?.[1]}.${Number(digits.slice(0, 3))}.${Number(digits.slice(3))}` : number;
  // A version with no operator is a minimum in cpanfile.
  return `${operator || ">="} ${dotted}`;
}

export function parseCpanfile(contents: string): Declaration[] {
  const found: Declaration[] = [];
  for (const [index, line] of lines(contents).entries()) {
    const requirement = PERL_REQUIREMENT.exec(line)?.[3];
    if (requirement !== undefined)
      found.push({ value: requirement.split(",").map(perlClause).join(", "), line: index + 1 });
  }
  return found;
}

const GHC_PIN = /^(?:compiler|resolver|snapshot)\s*:\s*(["']?)ghc-(\d+\.\d+\.\d+)\1\s*(?:#.*)?$/;

/** Only `ghc-X.Y.Z` names a compiler here; a Stackage `lts-` snapshot would need a table Offing does not have. */
export function parseStackYaml(contents: string): Declaration[] {
  const pins = lines(contents).flatMap((line, index) => {
    const value = GHC_PIN.exec(line)?.[2];
    return value === undefined ? [] : [{ value, line: index + 1, compiler: line.startsWith("compiler") }];
  });
  // `compiler` overrides the snapshot's GHC.
  const pin = pins.find((item) => item.compiler) ?? pins[0];
  return pin ? [{ value: pin.value, line: pin.line }] : [];
}

/** The GHC versions of a `tested-with` field, joined as alternatives. */
export function parseCabal(contents: string): Declaration[] {
  const all = lines(contents);
  const start = all.findIndex((line) => /^\s*tested-with\s*:/i.test(line));
  if (start < 0) return [];
  const indent = (line: string): number => line.length - line.trimStart().length;
  let field = (all[start] ?? "").replace(/^[^:]*:/, "");
  for (const line of all.slice(start + 1)) {
    if (!line.trim() || indent(line) <= indent(all[start] ?? "")) break;
    if (!line.trimStart().startsWith("--")) field += ` ${line}`;
  }
  const groups = field
    .split(/,?\s*(?=\b[A-Za-z][\w-]*\s*(?:[<>=^{]))/)
    .map((entry) => /^GHC\s*(.*?)[\s,]*$/i.exec(entry.trim())?.[1])
    .filter((value) => value !== undefined)
    .map((value) =>
      value
        .replace(/(?:==|\^>=)\s*\{([^}]*)\}/g, (_match, set: string) =>
          set
            .split(",")
            .map((item) => `==${item.trim()}`)
            .join(" || "),
        )
        .replace(/&&/g, " "),
    );
  return groups.length === 0 ? [] : [{ value: groups.join(" || "), line: start + 1 }];
}

/** Julia's `[compat]` forms in the shared constraint syntax; a form not listed here stays unreadable. */
function juliaClause(clause: string): string {
  const [, operator = "", number = ""] = /^\s*([\^~=]?)\s*(\d+(?:\.\d+){0,2})\s*$/.exec(clause) ?? [];
  if (!number) return "unreadable";
  if (operator === "=") return number;
  if (operator !== "~") return `^${number}`;
  // Julia's `~1.6.2` stays in 1.6, and `~1` in 1.
  const [major, minor] = number.split(".");
  return minor === undefined ? `^${major}` : `~> ${major}.${minor}`;
}

export function parseJuliaProject(contents: string): Declaration[] {
  let section = "";
  for (const [index, line] of lines(contents).entries()) {
    if (line.startsWith("[")) section = line.trim();
    if (section !== "[compat]") continue;
    const value = /^julia\s*=\s*"([^"]*)"/.exec(line)?.[1];
    // A comma in Julia's compat is a union.
    if (value !== undefined) return [{ value: value.split(",").map(juliaClause).join(" || "), line: index + 1 }];
  }
  return [];
}

export function parseJuliaManifest(contents: string): Declaration[] {
  for (const [index, line] of lines(contents).entries()) {
    const value = /^julia_version\s*=\s*"(\d+\.\d+\.\d+)"/.exec(line)?.[1];
    if (value !== undefined) return [{ value, line: index + 1 }];
  }
  return [];
}
