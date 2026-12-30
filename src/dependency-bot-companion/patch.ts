import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ciSnapshotRepository } from "../ci-gate/snapshot.js";
import { githubActionsDetector, loadShaRegistry } from "../detectors/github-actions.js";
import { exportRef } from "../diff.js";
import type { Finding } from "../domain.js";
import { scanRepository } from "../engine/index.js";
import { fixVerified } from "../fix-outcome-verification/render.js";
import { recordFixTargets, type FixTarget } from "../fix-outcome-verification/targets.js";
import { evaluateFix } from "../fix-outcome-verification/verify.js";
import { actionBump, githubActionsUsesFixer } from "../fix/github-actions.js";
import { planFixReport, renderPatches, type FixPlan } from "../fix/index.js";
import { suggestionsFromPatch } from "../github-action/diff.js";
import type { ReviewedUpgrade, UpgradeEvidence } from "../upgrade-completeness/review.js";

type Remaining = { location: UpgradeEvidence["head"]["location"]; identity: string; from: string; to: string };

export function remainingActionRefs(groups: readonly ReviewedUpgrade[]): Remaining[] {
  return groups.flatMap(({ ecosystem, basis, identity, from, to, evidence }) =>
    ecosystem === "actions" && basis === "declared"
      ? evidence.flatMap(({ head, decision }) =>
          decision.status === "remaining" && head.source === "workflow"
            ? [{ location: head.location, identity, from, to }]
            : [],
        )
      : [],
  );
}

function lineKey(path: string, line: number): string {
  return JSON.stringify([path, line]);
}

function provenLines(remaining: readonly Remaining[]): Map<string, Remaining> {
  const lines = new Map<string, Remaining[]>();
  for (const candidate of remaining) {
    const { path, line } = candidate.location;
    const key = lineKey(path, line);
    lines.set(key, [...(lines.get(key) ?? []), candidate]);
  }
  return new Map(
    [...lines].flatMap(([key, candidates]) => (candidates.length === 1 && candidates[0] ? [[key, candidates[0]]] : [])),
  );
}

function matchesTransition(
  target: Remaining | undefined,
  finding: Finding | undefined,
  anchor: string | undefined,
  pins: Awaited<ReturnType<typeof loadShaRegistry>>,
): boolean {
  if (!target || !finding || !anchor) return false;
  const bump = actionBump(finding, anchor, pins);
  return bump?.action === target.identity && bump.from === target.from && bump.to === target.to;
}

async function verifiedPatch(root: string, remaining: readonly Remaining[]): Promise<string | undefined> {
  const scan = (directory: string, scannedAt?: string) =>
    scanRepository(directory, [githubActionsDetector], { noCache: true, ...(scannedAt ? { scannedAt } : {}) });
  const before = await scan(root);
  const lines = provenLines(remaining);
  const findings = before.findings.filter(
    ({ location }) => location.line !== undefined && lines.has(lineKey(location.path, location.line)),
  );
  if (findings.length === 0) return undefined;
  const plan = await planFixReport({ ...before, findings }, [githubActionsUsesFixer]);
  if (plan.patches.length === 0) return undefined;
  const proposed = renderPatches(plan.patches);
  if (proposed.length > 3000) return undefined;
  const targets = recordFixTargets(before.findings, plan);
  if (targets.length === 0) return undefined;

  if (!(await exactTransitions(plan.patches, targets, findings, lines))) return undefined;
  const outcome = await evaluateFix(before, targets, plan.patches, (directory) => scan(directory, before.scannedAt));
  return fixVerified(outcome) ? proposed : undefined;
}

async function exactTransitions(
  patches: FixPlan["patches"],
  targets: readonly FixTarget[],
  findings: readonly Finding[],
  lines: ReadonlyMap<string, Remaining>,
): Promise<boolean> {
  const pins = await loadShaRegistry();
  for (const patch of patches) {
    const replacements = suggestionsFromPatch(patch.path, patch.diff, true);
    if (!replacements.length || patch.warnings?.length) return false;
    for (const entry of replacements) {
      if (entry.line !== entry.startLine || entry.replacement.length !== 1) return false;
      const target = lines.get(lineKey(patch.path, entry.line));
      const selected = targets.find((item) => item.path === patch.path && item.line === entry.line);
      const finding = findings.find(
        (item) =>
          item.ruleId === selected?.ruleId && item.location.path === patch.path && item.location.line === entry.line,
      );
      if (!matchesTransition(target, finding, selected?.anchor, pins)) return false;
    }
  }
  return true;
}

export async function companionPatch(root: string, head: string, groups: readonly ReviewedUpgrade[]) {
  const remaining = remainingActionRefs(groups);
  if (remaining.length === 0 || remaining.length > 6) return undefined;
  const temporary = await mkdtemp(join(tmpdir(), "offing-companion-patch-"));
  try {
    const objects = await ciSnapshotRepository(root, temporary);
    const tree = await mkdtemp(join(temporary, "head-"));
    exportRef(objects, head, tree);
    return await verifiedPatch(tree, remaining);
  } catch {
    return undefined;
  } finally {
    await rm(temporary, { force: true, recursive: true });
  }
}
