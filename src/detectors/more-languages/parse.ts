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
