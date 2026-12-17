import { readdir, stat } from "node:fs/promises";
import { join, resolve } from "node:path";

import { severityValues } from "../domain.js";
import type { ImageInput } from "../image-scan/input.js";
import { relativePosix } from "../paths.js";
import { OffingError } from "../offing-error.js";
import { DEFAULT_SCAN_SEVERITY, parseFailWithin } from "../policy.js";
import { MAXIMUM_WORKSPACE_DEPTH, SKIPPED_DIRECTORIES, globToRegExp } from "../workspaces.js";
import type { AnnotationScope, GitHubActionOptions, SeverityGate } from "./types.js";

export const severityRank = new Map(severityValues.map((severity, index) => [severity, index]));

export function parseGate(value: SeverityGate | undefined, configured?: SeverityGate): SeverityGate {
  const gate = value ?? configured ?? DEFAULT_SCAN_SEVERITY;
  if (gate !== "none" && !severityRank.has(gate)) {
    throw new OffingError("invalid-argument", `Invalid severity gate: ${gate}`);
  }
  return gate;
}

/** Split a multi-line Action `paths` input into non-empty trimmed entries. */
export function parsePathsInput(value: string): string[] {
  return value
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line.length > 0);
}

export function parseFleetPolicyInput(value: string | undefined): string | undefined {
  return value?.trim() || undefined;
}

export function parseLifecycleGateInputs(endedInput?: string, daysInput?: string) {
  const ended = endedInput?.trim() || "false";
  if (ended !== "true" && ended !== "false")
    throw new OffingError("invalid-argument", "fail-on-eol must be true or false.");
  const failOnEol = ended === "true";
  const days = daysInput?.trim();
  if (!days) return { failOnEol };
  const failWithin = parseFailWithin(days);
  if (failWithin === undefined)
    throw new OffingError("invalid-argument", "fail-within must be a whole number of days from 0 through 3650.");
  return { failOnEol, failWithin };
}

export function parseSbomInput(
  value: string | undefined,
  mode: "scan" | "diff",
  paths: readonly string[],
): string | undefined {
  const path = value?.trim();
  if (!path) return undefined;
  if (mode === "diff" || paths.length > 0)
    throw new OffingError("invalid-argument", "sbom requires scan mode and cannot be combined with paths.");
  return path;
}

export function parseImageInput(value: string | undefined, pull: string | undefined): ImageInput | undefined {
  const target = value?.trim();
  if (pull === "true") {
    if (!target?.startsWith("image:"))
      throw new OffingError("invalid-argument", "image-pull requires an image:<ref> target.");
    return { target, pull: true };
  }
  if (pull && pull !== "false") throw new OffingError("invalid-argument", "image-pull must be true or false.");
  return target ? { target } : undefined;
}

export function validateImageScanMode(
  options: Pick<GitHubActionOptions, "image" | "sbom" | "mode" | "paths"> & {
    releaseGateDays?: number | string;
  },
): void {
  if (!options.image) return;
  if (options.sbom || options.mode === "diff" || options.paths?.length || options.releaseGateDays !== undefined) {
    throw new OffingError(
      "invalid-argument",
      "image requires scan mode and cannot be combined with sbom, paths or release-gate-days.",
    );
  }
}

export function actionArtifacts(env: Record<string, string | undefined>, mode: "scan" | "diff", paths: string[]) {
  const sbom = parseSbomInput(env.INPUT_SBOM, mode, paths);
  const image = parseImageInput(env.INPUT_IMAGE, env["INPUT_IMAGE-PULL"]);
  const releaseGateDays = env["INPUT_RELEASE-GATE-DAYS"]?.trim();
  validateImageScanMode({
    paths,
    mode,
    ...(sbom ? { sbom } : {}),
    ...(image ? { image } : {}),
    ...(releaseGateDays ? { releaseGateDays } : {}),
  });
  return { sbom, image };
}

function isGlobPattern(pattern: string): boolean {
  return /[*?]/.test(pattern);
}

/**
 * Expand a directory glob under `base` into absolute paths. `*` and `?` stay inside one segment;
 * `**` crosses segments. Skips the same vendored trees as workspace discovery. Deterministic order.
 */
async function expandDirectoryGlob(base: string, pattern: string): Promise<string[]> {
  const matcher = globToRegExp(pattern);
  const found: string[] = [];
  let visited = 0;
  const visitLimit = 20_000;

  async function walk(directory: string, relative: string, depth: number): Promise<void> {
    if (depth > MAXIMUM_WORKSPACE_DEPTH || visited >= visitLimit) return;
    let entries;
    try {
      entries = await readdir(directory, { withFileTypes: true });
    } catch {
      return;
    }
    entries.sort((left, right) => (left.name < right.name ? -1 : left.name > right.name ? 1 : 0));
    for (const entry of entries) {
      if (
        !entry.isDirectory() ||
        entry.isSymbolicLink() ||
        SKIPPED_DIRECTORIES.has(entry.name) ||
        entry.name.startsWith(".")
      )
        continue;
      visited += 1;
      const path = relative ? `${relative}/${entry.name}` : entry.name;
      const absolute = join(directory, entry.name);
      if (matcher.test(path)) found.push(absolute);
      // A match can still contain deeper matches when the pattern has `**`.
      if (depth < MAXIMUM_WORKSPACE_DEPTH) await walk(absolute, path, depth + 1);
    }
  }

  await walk(base, "", 1);
  return found;
}

/**
 * Resolve `paths` entries (literals and globs) under `base` to absolute directories.
 * Literals that are missing or not directories fail; globs that match nothing fail.
 */
export async function resolveScanPaths(base: string, patterns: readonly string[]): Promise<string[]> {
  if (patterns.length === 0) throw new Error("paths must list at least one path or glob.");
  const baseResolved = resolve(base);
  const resolved = new Set<string>();

  for (const raw of patterns) {
    const pattern = raw.replace(/\\/g, "/").replace(/^\.\//, "").replace(/\/+$/, "");
    if (pattern.length === 0 || pattern === ".") {
      resolved.add(baseResolved);
      continue;
    }
    if (isGlobPattern(pattern)) {
      const matches = await expandDirectoryGlob(baseResolved, pattern);
      if (matches.length === 0) throw new Error(`paths glob matched no directories: ${raw}`);
      for (const match of matches) resolved.add(match);
      continue;
    }
    const absolute = resolve(baseResolved, pattern);
    let info;
    try {
      info = await stat(absolute);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") throw new Error(`paths entry does not exist: ${raw}`);
      throw error;
    }
    if (!info.isDirectory()) throw new Error(`paths entry is not a directory: ${raw}`);
    resolved.add(absolute);
  }

  return [...resolved].sort((left, right) =>
    relativePosix(baseResolved, left).localeCompare(relativePosix(baseResolved, right)),
  );
}

export function parseAnnotations(value: AnnotationScope | undefined, mode: "scan" | "diff"): AnnotationScope {
  if (value === undefined) return mode === "diff" ? "changed" : "all";
  if (value !== "all" && value !== "changed" && value !== "none") {
    throw new OffingError("invalid-argument", `Invalid annotations: ${value}. Use "changed", "all", or "none".`);
  }
  return value;
}
