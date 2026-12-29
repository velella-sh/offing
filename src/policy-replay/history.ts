import { execFileSync } from "node:child_process";
import { DiffError, stderrMessage } from "../diff.js";
import type { ReplaySample, ReplaySelection } from "./contracts.js";

const fullCommitId = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/;

function localGit(root: string, args: string[]): string {
  try {
    return execFileSync("git", args, {
      cwd: root,
      encoding: "utf8",
      env: { ...process.env, GIT_NO_LAZY_FETCH: "1", GIT_NO_REPLACE_OBJECTS: "1" },
      stdio: ["ignore", "pipe", "pipe"],
      windowsHide: true,
    });
  } catch (error) {
    throw new DiffError(stderrMessage(error) ?? `git ${args[0]} failed.`);
  }
}

function validateLimit(last: number): void {
  if (!Number.isSafeInteger(last) || last < 1) throw new DiffError("Replay sample limit must be a positive integer.");
}

function parentlessSample(root: string, head: string): ReplaySample {
  const headers = localGit(root, ["cat-file", "commit", head]).split("\n\n", 1)[0] ?? "";
  const reason = /^parent /m.test(headers) ? "missing-history" : "root-commit";
  return { id: head, unit: { kind: "commit", head }, state: "unknown", reason };
}

export function localHistory(
  root: string,
  tip: string,
  last: number,
): { selection: Extract<ReplaySelection, { kind: "local" }>; samples: ReplaySample[] } {
  validateLimit(last);
  const resolvedTip = localGit(root, ["rev-parse", "--verify", "--end-of-options", `${tip}^{commit}`]).trim();
  const log = localGit(root, ["log", "--first-parent", `-${last}`, "--format=%H %P", resolvedTip, "--"]);
  const samples = log
    .trimEnd()
    .split("\n")
    .map((line): ReplaySample => {
      const [head = "", base] = line.split(" ");
      if (!fullCommitId.test(head)) throw new DiffError("Git returned an invalid replay commit ID.");
      if (!base) return parentlessSample(root, head);
      return { id: head, unit: { kind: "commit", head }, state: "ready", revisions: { base, head } };
    });
  return { selection: { kind: "local", tip: resolvedTip, last }, samples };
}

interface RemoteChange {
  number: number;
  /** Merge timestamp in Unix milliseconds. */
  mergedAt: number;
  /** Include a commit ID only when the corresponding object was acquired. */
  base?: string;
  head?: string;
}

type RemoteSelection = Extract<ReplaySelection, { kind: "remote" }>;

/**
 * The caller supplies an authorized provider adapter. Only this entry point
 * invokes it. The adapter owns paging and bounded acquisition of commit objects.
 */
export async function remoteHistory(
  selection: RemoteSelection,
  acquire: (selection: RemoteSelection) => Promise<readonly RemoteChange[]>,
): Promise<ReplaySample[]> {
  validateLimit(selection.last);
  const changes = await acquire(selection);
  const received = new Set<number>();
  const ordered = [...changes].sort((a, b) => b.mergedAt - a.mergedAt || b.number - a.number);
  return ordered.slice(0, selection.last).map((change) => remoteSample(selection, change, received));
}

function remoteSample(selection: RemoteSelection, change: RemoteChange, received: Set<number>): ReplaySample {
  const id = `${selection.provider}:${selection.repository}#${change.number}`;
  const kind = selection.provider === "github" ? "pull-request" : "merge-request";
  const unit = { kind, number: change.number } as const;
  if (received.has(change.number)) return { id, unit, state: "excluded", reason: "duplicate-request" };
  received.add(change.number);
  const { base, head } = change;
  if (!base || !fullCommitId.test(base)) return { id, unit, state: "unknown", reason: "missing-base" };
  if (!head || !fullCommitId.test(head)) return { id, unit, state: "unknown", reason: "missing-head" };
  return { id, unit, state: "ready", revisions: { base, head } };
}
