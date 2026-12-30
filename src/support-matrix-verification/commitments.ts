import { lstat, readFile } from "node:fs/promises";
import { join } from "node:path";
import semver from "semver";
import { isMap, isScalar, isSeq, LineCounter, parseDocument } from "yaml";

import { DETECTOR_LIMITS } from "../sdk.js";
import { matchesSpecifier } from "../upgrade/pep440.js";
import { workflowWorkspace } from "../upgrade-completeness/runtimes.js";
import type { UpgradeLocation, UpgradeOccurrence } from "../upgrade-completeness/scope.js";

export type Runtime = "node" | "python";

export interface SupportDeclaration extends UpgradeLocation {
  runtime: Runtime;
  workspace: string;
  source: "manifest-constraint" | "explicit-commitment";
  value: string;
}

export const supportPath = ".offing/support-matrix.yml";

export function runtimeVersion(value: string): string | undefined {
  return /^v?(\d+(?:\.\d+){0,2})(?:\.[x*])?$/iu.exec(value.trim())?.[1];
}

export function supportConstraints(occurrences: readonly UpgradeOccurrence[]): SupportDeclaration[] {
  return occurrences.flatMap(({ ecosystem, source, slot, workspace, location, declared }) => {
    if (source !== "manifest" || ecosystem === "actions" || !/"(?:engines|requires-python|poetry)"\]$/u.test(slot))
      return [];
    return [{ ...location, runtime: ecosystem, workspace, source: "manifest-constraint", value: declared }];
  });
}

export async function readCommitments(root: string): Promise<SupportDeclaration[]> {
  const stat = async (path: string) =>
    lstat(join(root, path)).catch((error: NodeJS.ErrnoException) => {
      if (error.code !== "ENOENT") throw error;
      return undefined;
    });
  if (!(await stat(".offing"))?.isDirectory()) return [];
  const file = await stat(supportPath);
  if (!file?.isFile() || file.size > DETECTOR_LIMITS.maximumFileBytes) return [];
  return parseCommitments(await readFile(join(root, supportPath), "utf8"));
}

function workspaceDeclarations(key: unknown, value: unknown, lines: LineCounter): SupportDeclaration[] {
  if (!isScalar(key) || typeof key.value !== "string" || !isMap(value)) return [];
  const workspace = workflowWorkspace(key.value);
  if (!workspace) return [];
  return (["node", "python"] as const).flatMap((runtime) => {
    const versions = value.get(runtime, true);
    if (!isSeq(versions)) return [];
    return versions.items.flatMap((item) => {
      if (!isScalar(item) || typeof item.value !== "string") return [];
      const version = runtimeVersion(item.value);
      if (!version) return [];
      return [
        {
          runtime,
          workspace,
          value: version,
          source: "explicit-commitment" as const,
          path: supportPath,
          line: lines.linePos(item.range?.[0] ?? 0).line,
        },
      ];
    });
  });
}

function parseCommitments(contents: string): SupportDeclaration[] {
  const lines = new LineCounter();
  const document = parseDocument(contents, { lineCounter: lines, prettyErrors: false });
  if (document.errors.length || document.get("version") !== 1) return [];
  const workspaces = document.get("workspaces", true);
  if (!isMap(workspaces)) return [];
  return workspaces.items.flatMap(({ key, value }) => workspaceDeclarations(key, value, lines));
}

export function constraintAccepts({ runtime, value }: SupportDeclaration, version: string): boolean | undefined {
  if (runtime === "python") return matchesSpecifier(value, version);
  if (semver.validRange(value) === null || semver.validRange(version) === null) return undefined;
  return semver.intersects(value, version);
}

export function commitmentState(sources: readonly SupportDeclaration[], version: string) {
  const explicit = sources.some((entry) => entry.source === "explicit-commitment" && entry.value === version);
  const compatibility = sources
    .filter(({ source }) => source === "manifest-constraint")
    .map((entry) => constraintAccepts(entry, version));
  if (explicit && compatibility.includes(false)) return "conflicting";
  if (explicit) return "committed";
  if (compatibility.includes(true) && compatibility.includes(false)) return "conflicting";
  if (compatibility.includes(undefined)) return "unknown";
  return compatibility.includes(true) ? "allowed-by-manifest" : "undeclared";
}
