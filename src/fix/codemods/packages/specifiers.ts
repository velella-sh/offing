import { parseVers } from "@velella/ebb/vers/index";

import type { Finding } from "../../../domain.js";
import { importSpecifiers } from "../../../detectors/npm/specifiers.js";
import type { Edit } from "../shared/edits.js";
import { npmRange } from "./ranges.js";

/** An `npm:` specifier carries its own version, so the manifest planner rewrites it whole. */
export function isSpecifierFinding({ usages }: Finding): boolean {
  return usages?.[0]?.symbol.startsWith("npm:") === true;
}

/**
 * Deno rejects a `>=` specifier, so a `^` or `~` version moves to the lowest release the successor range
 * allows, in the same style.
 */
function specifierRange(original: string, vers: string): string | undefined {
  const [floor, ...others] = parseVers(vers).constraints;
  if (/^[~^]\d+(?:\.\d+){0,2}$/.test(original) && floor?.comparator === ">=" && others.length === 0) {
    return `${original[0]}${floor.version}`;
  }
  // shortcut: a `>=` specifier (Bun only) is refused; write it back when the runtime of a script is known.
  return /^[<>]/.test(original) ? undefined : npmRange(original, vers);
}

/** Renames every `npm:from@range` in a script to the successor, keeping the version style of each one. */
export function specifierEdit(source: string, from: string, to: string, vers: string, path: string): Edit[] | string {
  const language = /\.[cm]?tsx?$/i.test(path) ? "typescript" : "javascript";
  const found = importSpecifiers(source, language).literal.filter(
    ({ registry, name }) => registry === "npm" && name === from,
  );
  if (found.length === 0) return "The import specifier did not match the rename.";
  const edits: Edit[] = [];
  for (const { range, subpath, text, start } of found) {
    if (subpath) return "The import is a subpath of the deprecated package, not the package itself.";
    const next = specifierRange(range, vers);
    if (!next) return "The successor version range cannot be represented in the existing npm version style.";
    edits.push({ start, end: start + text.length, replacement: `npm:${to}@${next}` });
  }
  return edits;
}
