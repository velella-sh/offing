// Rejects a change that copies Ebb lifecycle data or reaches into Ebb internals.
//
//   node dist/tools/check-ebb-duplication.js [--base <git-ref>]
//
// A finding is one of:
//   date-table     three or more ISO dates in added source lines (a copied lifecycle table)
//   ebb-internal   an import or read of Ebb internals or bundled registry data
//   large-data     a new or changed data file over 64 KiB in source or schema directories

import { execFileSync } from "node:child_process";
import { statSync } from "node:fs";
import { extname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

export const DEFAULT_BASE = "origin/main";
export const LARGE_DATA_BYTES = 64 * 1024;
const SELF_PATH = "tools/check-ebb-duplication.ts";
const SOURCE_EXTENSIONS = new Set([".ts", ".tsx", ".js", ".mjs", ".cjs"]);
const DATA_EXTENSIONS = new Set([
  ".json",
  ".jsonl",
  ".ndjson",
  ".csv",
  ".tsv",
  ".yaml",
  ".yml",
  ".txt",
  ".xml",
  ".dat",
  ".bin",
]);
const SOURCE_ROOTS = ["src/", "tools/"];
const DATA_ROOTS = ["src/", "tools/", "schemas/", "data/", "registry/"];
const DATE_PATTERN = /\b20\d{2}-\d{2}-\d{2}\b/g;
const IMPORT_PATTERN = /(?:from\s+|import\s*\(\s*|require\s*\(\s*|import\s+)["'](@velella\/ebb\/[^"']+)["']/g;
// Ebb's official entry points; anything else is internal (Ebb docs/API-STABILITY.md).
const OFFICIAL_SUBPATHS =
  /^@velella\/ebb\/(api|browser|compat|create|data|data\/load|data\/ecosystems(\/[a-z0-9-]+)?|diff|domain|edge|errors|forecast|lookup|mcp|package\.json|purl|registry|registry\/[a-z0-9-]+\.json|sbom)$/;

export type FindingKind = "date-table" | "ebb-internal" | "large-data";

export interface Finding {
  path: string;
  kind: FindingKind;
  detail: string;
}

export const USAGE = "usage: node dist/tools/check-ebb-duplication.js [--base <git-ref>]";

function normalize(path: string): string {
  return path.replace(/\\/g, "/").replace(/^\.\//, "");
}

function isVendor(path: string): boolean {
  return path.startsWith("src/usage/vendor/") || path.startsWith("schemas/vendor/");
}

function isSourcePath(path: string): boolean {
  return (
    !isVendor(path) &&
    path !== SELF_PATH &&
    SOURCE_ROOTS.some((root) => path.startsWith(root)) &&
    SOURCE_EXTENSIONS.has(extname(path))
  );
}

function isLargeDataPath(path: string): boolean {
  return !isVendor(path) && DATA_ROOTS.some((root) => path.startsWith(root)) && DATA_EXTENSIONS.has(extname(path));
}

function isBlockedSpecifier(path: string, specifier: string): boolean {
  if (!OFFICIAL_SUBPATHS.test(specifier)) return true;
  return path.startsWith("src/") && specifier.startsWith("@velella/ebb/registry/");
}

/** The first import in `text` that reaches past Ebb's official entry points. */
export function internalImport(path: string, text: string): string | undefined {
  if (path.startsWith("src/") && text.includes("node_modules/@velella/ebb")) return "node_modules/@velella/ebb";
  for (const match of text.matchAll(IMPORT_PATTERN)) {
    const specifier = match[1];
    if (specifier !== undefined && isBlockedSpecifier(path, specifier)) return specifier;
  }
  return undefined;
}

/** Inspects one changed file: `text` is its new content or added lines, `size` is its full byte size. */
export function inspectChange(path: string, text: string, size: number): Finding[] {
  const file = normalize(path);
  if (file === SELF_PATH) return [];
  const findings: Finding[] = [];
  if (isSourcePath(file)) {
    const dates = text.match(DATE_PATTERN) ?? [];
    if (dates.length >= 3)
      findings.push({
        path: file,
        kind: "date-table",
        detail: `${dates.length} lifecycle dates in added source look like a copied date table; keep dates in Ebb`,
      });
    const internal = internalImport(file, text);
    if (internal !== undefined)
      findings.push({
        path: file,
        kind: "ebb-internal",
        detail: `uses ${internal}; import Ebb's public interface or load data through Ebb`,
      });
  }
  if (isLargeDataPath(file) && size > LARGE_DATA_BYTES)
    findings.push({
      path: file,
      kind: "large-data",
      detail: `${size} bytes exceeds ${LARGE_DATA_BYTES}; lifecycle data belongs in Ebb`,
    });
  return findings;
}

/** Inspects a complete file, as tests and callers with file contents use it. */
export function inspectFile(path: string, content: string): Finding[] {
  return inspectChange(path, content, Buffer.byteLength(content));
}

/** Files added or changed between `base` and HEAD, including both sides of renames. */
export function changedFiles(base: string, root = process.cwd()): string[] {
  const output = execFileSync("git", ["-C", root, "diff", "--name-status", "-M", "--diff-filter=AMRCT", base, "HEAD"], {
    encoding: "utf8",
  });
  const paths = new Set<string>();
  for (const line of output.split("\n")) {
    if (line.length === 0) continue;
    const parts = line.split("\t");
    const path = parts.length >= 3 ? parts[2] : parts[1];
    if (path !== undefined) paths.add(normalize(path));
  }
  return [...paths].sort();
}

function addedLines(base: string, path: string, root: string): string {
  const output = execFileSync("git", ["-C", root, "diff", "--unified=0", base, "HEAD", "--", path], {
    encoding: "utf8",
  });
  return output
    .split("\n")
    .filter((line) => line.startsWith("+") && !line.startsWith("+++"))
    .map((line) => line.slice(1))
    .join("\n");
}

/** Inspects added and changed files between `base` and HEAD for copied Ebb data and internals. */
export function inspectChanges(base: string, root = process.cwd()): Finding[] {
  const findings: Finding[] = [];
  for (const path of changedFiles(base, root)) {
    let size: number;
    try {
      size = statSync(join(root, path)).size;
    } catch {
      continue;
    }
    const needsText = isSourcePath(path) || (isLargeDataPath(path) && size <= LARGE_DATA_BYTES);
    const text = needsText ? addedLines(base, path, root) : "";
    findings.push(...inspectChange(path, text, size));
  }
  return findings;
}

export function describeFinding(finding: Finding): string {
  return `${finding.path}: ${finding.kind} — ${finding.detail}`;
}

function parseBase(args: readonly string[]): string | undefined {
  if (args.length === 0) return DEFAULT_BASE;
  if (args.length === 2 && args[0] === "--base" && args[1] !== undefined) return args[1];
  return undefined;
}

export function main(args: readonly string[]): number {
  const base = parseBase(args);
  if (base === undefined) {
    console.error(USAGE);
    return 2;
  }
  let findings: Finding[];
  try {
    findings = inspectChanges(base, process.cwd());
  } catch (error) {
    console.error(
      `Could not compare changes against ${base}: ${error instanceof Error ? error.message : String(error)}`,
    );
    return 2;
  }
  if (findings.length === 0) {
    console.log(`No duplicated Ebb lifecycle data or internals in changes against ${base}.`);
    return 0;
  }
  for (const finding of findings) console.error(describeFinding(finding));
  console.error(`${findings.length} finding${findings.length === 1 ? "" : "s"} against ${base}.`);
  return 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href)
  process.exitCode = main(process.argv.slice(2));
