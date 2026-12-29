import { spawnSync } from "node:child_process";
import { DiffError, git } from "../diff.js";
import type { EventRefs, RefOptions } from "./context.js";

const objectId = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/i;
const zero = /^0+$/;
const maxDepth = 100;

export type Range =
  | { kind: "range"; base: string; head: string; forcePush: boolean | null }
  | { kind: "full"; head: string }
  | { kind: "inconclusive" | "error"; reason: string };

function validSha(sha: string): boolean {
  return objectId.test(sha) && !zero.test(sha);
}

function commitExists(root: string, sha: string): boolean {
  try {
    return git(root, ["cat-file", "-t", sha]).toString().trim() === "commit";
  } catch (error) {
    if (error instanceof DiffError) return false;
    throw error;
  }
}

function obtainCommit(root: string, sha: string, depth: number | undefined): boolean {
  if (commitExists(root, sha)) return true;
  if (depth === undefined) return false;
  spawnSync(
    "git",
    [
      "-c",
      "core.hooksPath=" + (process.platform === "win32" ? "NUL" : "/dev/null"),
      "-c",
      "protocol.ext.allow=never",
      "fetch",
      "--no-tags",
      "--no-recurse-submodules",
      "--no-write-fetch-head",
      "--no-auto-maintenance",
      "--no-prune",
      "--depth",
      String(depth),
      "origin",
      sha,
    ],
    {
      cwd: root,
      timeout: 15_000,
      stdio: "ignore",
      env: { ...process.env, GIT_TERMINAL_PROMPT: "0", GIT_NO_LAZY_FETCH: "1" },
    },
  );
  return commitExists(root, sha);
}

function pushState(root: string, event: EventRefs, base: string, head: string): boolean | null {
  if (event.event !== "push") return null;
  if (event.forced !== undefined) return event.forced;
  try {
    git(root, ["merge-base", "--is-ancestor", base, head]);
    return false;
  } catch {
    return git(root, ["rev-parse", "--is-shallow-repository"]).toString().trim() === "false" ? true : null;
  }
}

function conflict(explicit: string | undefined, provided: string | undefined): boolean {
  return explicit !== undefined && provided !== undefined && explicit.toLowerCase() !== provided.toLowerCase();
}

function invalidOptions(event: EventRefs, options: RefOptions): string | undefined {
  const { base, head, fullScan, historyDepth } = options;
  if (historyDepth !== undefined && (!Number.isInteger(historyDepth) || historyDepth < 1 || historyDepth > maxDepth)) {
    return "invalid-history-depth";
  }
  if ([base, head].some((value) => value !== undefined && !validSha(value))) return "invalid-explicit-ref";
  if (fullScan && base !== undefined) return "full-scan-with-base";
  if (conflict(base, event.base) || conflict(head, event.head)) return "conflicting-provider-ref";
  return undefined;
}

function headRef(root: string, event: EventRefs, options: RefOptions): string {
  const head =
    options.head ?? event.head ?? (options.fullScan ? git(root, ["rev-parse", "HEAD"]).toString().trim() : "");
  return head;
}

export function resolveCiRange(root: string, event: EventRefs, options: RefOptions): Range {
  const invalid = invalidOptions(event, options);
  if (invalid) return { kind: "error", reason: invalid };
  if (event.deleted || (event.head && zero.test(event.head))) return { kind: "inconclusive", reason: "deleted-ref" };
  const head = headRef(root, event, options);
  if (!head || !validSha(head)) return { kind: "inconclusive", reason: "missing-or-invalid-head" };
  if (!obtainCommit(root, head, options.historyDepth)) return { kind: "inconclusive", reason: "head-unavailable" };
  if (options.fullScan) return { kind: "full", head: head.toLowerCase() };
  const base = options.base ?? event.base;
  if (!base || !validSha(base)) return { kind: "inconclusive", reason: "missing-or-invalid-base" };
  if (!obtainCommit(root, base, options.historyDepth)) return { kind: "inconclusive", reason: "base-unavailable" };
  return {
    kind: "range",
    base: base.toLowerCase(),
    head: head.toLowerCase(),
    forcePush: pushState(root, event, base, head),
  };
}
