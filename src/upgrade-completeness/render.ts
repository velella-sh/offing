import { lstat, mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { compareActionLocks } from "../actions-lockfile/compare.js";
import { lockfilePath, parseActionsLockfile } from "../actions-lockfile/reader.js";
import type { ActionsLockfile } from "../actions-lockfile/reader.js";
import { ciSnapshotRepository } from "../ci-gate/snapshot.js";
import { exportRef } from "../diff.js";
import type { RunEvidence } from "../migration-evidence-review/runs.js";
import type { MergeRefs } from "../merge-result-review/refs.js";
import { reviewMergeResult } from "../merge-result-review/review.js";
import { verifyResultTree } from "../merge-result-review/trees.js";
import { collectWorkflowRefs } from "../workflow-version-consistency/collect.js";
import { workflowConsistencyEvidence } from "../workflow-version-consistency/evidence.js";
import { workflowSnapshot } from "./actions.js";
import type { WorkflowSnapshot } from "./actions.js";
import { runtimeOccurrences } from "./providers/runtimes.js";
import { reviewVerification, verificationSnapshot } from "./providers/verification.js";
import { reviewUpgrades, unmatchedEvidence } from "./review.js";
import type { UpgradeOccurrence } from "./scope.js";

type SnapshotProvider = (root: string, workflows: readonly WorkflowSnapshot[]) => Promise<readonly UpgradeOccurrence[]>;

interface Snapshot {
  occurrences: readonly UpgradeOccurrence[];
  lock: ActionsLockfile["status"];
  verification: Awaited<ReturnType<typeof verificationSnapshot>>;
}

export async function actionsLock(root: string) {
  for (const relative of [".github", ".github/workflows", lockfilePath]) {
    const stat = await lstat(join(root, relative)).catch((error: NodeJS.ErrnoException) => {
      if (error.code !== "ENOENT" && error.code !== "ENOTDIR") throw error;
      return undefined;
    });
    if (!stat || stat.isSymbolicLink()) return parseActionsLockfile(undefined);
    if (relative === lockfilePath && (!stat.isFile() || stat.size > 2 * 1024 * 1024))
      return { status: "invalid" as const };
  }
  return parseActionsLockfile(await readFile(join(root, lockfilePath), "utf8"));
}

async function readSnapshot(
  repository: string,
  sha: string,
  providers: readonly SnapshotProvider[],
): Promise<Snapshot> {
  const root = await mkdtemp(join(tmpdir(), "offing-upgrade-tree-"));
  try {
    exportRef(repository, sha, root);
    const [workflows, lock] = await Promise.all([workflowSnapshot(root), actionsLock(root)]);
    const extra = await Promise.all(providers.map((provider) => provider(root, workflows)));
    const occurrences = [...collectWorkflowRefs(workflows, lock), ...extra.flat()];
    return { occurrences, lock: lock.status, verification: await verificationSnapshot(root, workflows, occurrences) };
  } finally {
    await rm(root, { force: true, recursive: true });
  }
}

interface ReviewInputs {
  root: string;
  base: string;
  head: string;
  merge?: MergeRefs;
  providers?: readonly SnapshotProvider[];
  runEvidence?: RunEvidence;
  onExceptions?: (occurrences: readonly UpgradeOccurrence[]) => void;
}

export async function inspectUpgradeRefs(options: ReviewInputs) {
  const { root, providers = [runtimeOccurrences] } = options;
  const directory = await mkdtemp(join(tmpdir(), "offing-upgrade-review-"));
  try {
    const repository = await ciSnapshotRepository(root, directory);
    const snapshots = new Map<string, Promise<Snapshot>>();
    const read = (sha: string): Promise<Snapshot> => {
      const known = snapshots.get(sha);
      if (known) return known;
      const snapshot = readSnapshot(repository, sha, providers);
      snapshots.set(sha, snapshot);
      return snapshot;
    };
    return await inspectSnapshots(options, read);
  } finally {
    await rm(directory, { force: true, recursive: true });
  }
}

function verificationRunInput(merge: MergeRefs | undefined, runEvidence: RunEvidence | undefined) {
  if (runEvidence) return { runEvidence };
  if (merge?.kind === "pull-request" && merge.fork) {
    return { runEvidence: { origin: "unavailable", reason: "fork-evidence-unavailable" } as const };
  }
  return {};
}

async function inspectSnapshots(
  { root, base, head, merge, onExceptions, runEvidence }: ReviewInputs,
  read: (sha: string) => Promise<Snapshot>,
) {
  const [before, after] = await Promise.all([read(base), read(head)]);
  const groups = reviewUpgrades(before.occurrences, after.occurrences);
  const result = merge
    ? await reviewMergeResult(verifyResultTree(root, merge), async (sha) => (await read(sha)).occurrences)
    : undefined;
  const comparison =
    result?.status === "reviewed"
      ? {
          base: result.refs.destination,
          head: result.refs.result,
          groups: result.groups,
        }
      : { base, head, groups };
  const [prior, current] = await Promise.all([read(comparison.base), read(comparison.head)]);
  onExceptions?.(current.occurrences.filter(({ exception }) => exception !== undefined));
  return {
    schemaVersion: "offing.upgrade-review.v1" as const,
    base,
    head,
    groups,
    unmatched: unmatchedEvidence(before.occurrences, after.occurrences, groups),
    lockfile: {
      base: before.lock,
      head: after.lock,
      changes: compareActionLocks(before.occurrences, after.occurrences, { base: before.lock, head: after.lock }),
    },
    consistency: workflowConsistencyEvidence(before.occurrences, after.occurrences, groups),
    ...reviewVerification({
      ...comparison,
      before: prior.verification,
      after: current.verification,
      ...verificationRunInput(merge, runEvidence),
    }),
    ...(result ? { merge: result } : {}),
  };
}

type UpgradeReport = Awaited<ReturnType<typeof inspectUpgradeRefs>>;

function evidenceText(head: UpgradeOccurrence): string {
  const { location, declared } = head;
  return `${location.path}:${location.line} (${declared})`;
}

function verificationText(report: UpgradeReport): string[] {
  const data = report.verification;
  if (!data) return [];
  const lines = ["", "## Verification evidence"];
  for (const row of data.support) {
    lines.push(
      "- " +
        row.runtime +
        " " +
        row.version +
        " (" +
        row.workspace +
        ", " +
        row.trigger +
        "): " +
        row.reason +
        " [" +
        row.support +
        "]",
    );
    for (const item of row.retained)
      lines.push("  - " + item.trigger + ": " + item.configuration + " · " + item.path + ":" + item.line);
    if (row.reviewOptions.length) lines.push("  - Review options: restore tests or revise the declared support scope.");
  }
  for (const row of data.migration) {
    for (const change of row.configuration)
      lines.push(
        "- " +
          row.upgrade.identity +
          ": " +
          change.reason +
          " · " +
          change.path +
          ":" +
          change.line +
          " (" +
          change.job +
          ")",
      );
    if (row.proof.status === "verified")
      lines.push("- Verified migration proof " + row.proof.id + " · " + row.proof.verdict);
    for (const { evidence, path, job } of row.runs)
      lines.push(
        "- " + path + " (" + job + "): " + (evidence.status === "unknown" ? evidence.reason : evidence.conclusion),
      );
  }
  return lines;
}

export function renderUpgradeReview(report: UpgradeReport): string {
  const lines = ["## Upgrade review"];
  for (const group of report.groups) {
    lines.push(
      "",
      `- ${group.identity} (${group.workspace}): ${group.from} → ${group.to} · ${group.updated}/${group.total} updated, ${group.remaining} remaining, ${group.unresolved} unresolved`,
    );
    for (const entry of group.evidence) {
      if (entry.decision.status === "updated") continue;
      lines.push(`  - ${entry.decision.status}: ${evidenceText(entry.head)} [${entry.decision.reason}]`);
    }
  }
  if (!report.groups.length) lines.push("", "No comparable ref transitions.");
  for (const entry of report.unmatched)
    lines.push(`- unresolved: ${evidenceText(entry.head)} [${entry.decision.reason}]`);
  for (const lock of report.lockfile.changes) lines.push(`- Lockfile ${lock.kind}: ${lock.workflow} ${lock.pin}`);
  for (const item of report.consistency)
    lines.push(`- Workflow consistency (${item.kind}): ${evidenceText(item.occurrence)}`);
  if (report.merge?.status === "unknown") lines.push(`- Merge result unknown: ${report.merge.reason}`);
  if (report.merge?.status === "reviewed") {
    lines.push(`- Merge result ${report.merge.refs.result} (${report.merge.attribution})`);
    for (const item of report.merge.destinationOnly) lines.push(`  - Destination-only: ${evidenceText(item)}`);
    for (const group of report.merge.groups) {
      lines.push(
        `  - ${group.identity}: ${group.updated}/${group.total} updated, ${group.remaining} remaining, ${group.unresolved} unresolved`,
      );
    }
  }
  return [...lines, ...verificationText(report)].join("\n");
}
