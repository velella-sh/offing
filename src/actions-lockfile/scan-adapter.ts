import { git } from "../diff.js";
import { inspectUpgradeRefs, actionsLock } from "../upgrade-completeness/render.js";
import { workflowSnapshot } from "../upgrade-completeness/actions.js";
import type { UpgradeOccurrence } from "../upgrade-completeness/scope.js";
import { collectWorkflowRefs } from "../workflow-version-consistency/collect.js";
import type { LockChange } from "./compare.js";

/** `locked`: the lockfile names a commit; `uncovered`: it does not enroll the workflow; `unknown`: it should and does not. */
export type LockCoverage = "locked" | "uncovered" | "unknown";

function pinFact(entry: UpgradeOccurrence) {
  return {
    identity: entry.identity,
    ref: entry.declared,
    ...(entry.effective ? { commit: entry.effective } : {}),
    coverage: (entry.lock ? "locked" : entry.unresolved ? "unknown" : "uncovered") satisfies LockCoverage,
    path: entry.location.path,
    line: entry.location.line,
    ...(entry.lock ? { edge: entry.lock.edge } : {}),
    ...(entry.via ? { via: [...entry.via] } : {}),
  };
}

function changeFact({ kind, workflow, pin, base, head }: LockChange) {
  return {
    kind,
    workflow,
    pin,
    ...(base?.effective ? { baseCommit: base.effective } : {}),
    ...(head?.effective ? { headCommit: head.effective } : {}),
  };
}

const commitOf = (root: string, ref: string) =>
  git(root, ["rev-parse", "--verify", "--end-of-options", `${ref}^{commit}`])
    .toString()
    .trim();

/** Read-only lockfile facts for `scan`: the working tree's pins and, with two refs, what the lockfile changed. */
export async function scanActionLocks(root: string, refs?: { base: string; head: string }) {
  const [workflows, lock] = await Promise.all([workflowSnapshot(root), actionsLock(root)]);
  const pins = collectWorkflowRefs(workflows, lock).map(pinFact);
  const changes = refs
    ? await inspectUpgradeRefs({
        root,
        base: commitOf(root, refs.base),
        head: commitOf(root, refs.head),
        providers: [],
      }).then(({ base, head, lockfile }) => ({
        base,
        head,
        baseLockfile: lockfile.base,
        headLockfile: lockfile.head,
        lockChanges: lockfile.changes.map(changeFact),
      }))
    : undefined;
  return {
    schemaVersion: "offing.actions-lockfile-scan.v1" as const,
    network: "none" as const,
    lockfile: lock.status,
    pins,
    ...(changes ? { comparison: changes } : {}),
  };
}

export function renderActionLocks(report: Awaited<ReturnType<typeof scanActionLocks>>): string {
  const lines = [`Actions lockfile: ${report.lockfile} (offline; no refs were resolved over the network)`];
  for (const { identity, ref, commit, coverage, path, line } of report.pins) {
    lines.push(`${coverage}  ${identity}@${ref}${commit ? ` -> ${commit}` : ""}  ${path}:${line}`);
  }
  for (const { kind, workflow, pin } of report.comparison?.lockChanges ?? []) {
    lines.push(`${kind}  ${pin}  ${workflow}`);
  }
  return lines.join("\n") + "\n";
}
