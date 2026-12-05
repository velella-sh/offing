import { parseTree, type Node, type ParseError } from "jsonc-parser";

import type { Edit } from "../shared/edits.js";
import { npmRange } from "./ranges.js";

const dependencySections = ["dependencies", "devDependencies", "optionalDependencies"];

function properties(node: Node | undefined, names: readonly string[]): Node[] {
  return (node?.children ?? []).filter(
    ({ type, children }) => type === "property" && names.includes(String(children?.[0]?.value)),
  );
}

function packageSections(root: Node | undefined): Node[] | undefined {
  const entries = properties(root, [...dependencySections, "peerDependencies"]);
  const sections = entries.map((entry) => entry.children?.[1]);
  if (new Set(entries.map((entry) => String(entry.children?.[0]?.value))).size !== entries.length) return undefined;
  if (sections.some((section) => section?.type !== "object")) return undefined;
  return entries;
}

export function npmManifestEdit(source: string, from: string, to: string, vers: string): Edit[] | string {
  const errors: ParseError[] = [];
  const root = parseTree(source, errors, { disallowComments: true });
  if (errors.length > 0) return "The package.json is invalid.";
  const sections = packageSections(root);
  if (root?.type !== "object" || !sections) return "The package.json dependency sections are ambiguous.";
  if (properties(root, ["overrides", "resolutions"]).length) return "The package.json uses overrides or resolutions.";
  const direct = sections.flatMap((entry) => properties(entry.children?.[1], [from, to]));
  if (direct.some((entry) => entry.children?.[0]?.value === to)) return "The successor is already declared.";
  const [property] = direct;
  if (direct.length !== 1 || !property || property.parent?.parent?.children?.[0]?.value === "peerDependencies") {
    return "The old package does not have one unambiguous direct dependency declaration.";
  }
  const [key, value] = property.children ?? [];
  if (!key || !value || typeof value.value !== "string") return "The old package does not have a string version range.";
  const next = npmRange(value.value, vers);
  if (!next) return "The successor version range cannot be represented in the existing npm version style.";
  return [
    { start: key.offset, end: key.offset + key.length, replacement: JSON.stringify(to) },
    { start: value.offset, end: value.offset + value.length, replacement: JSON.stringify(next) },
  ];
}
