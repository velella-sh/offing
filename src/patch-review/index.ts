import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { exportRef } from "../diff.js";
import type { Detector } from "../sdk.js";
import { scanRepository } from "../engine/index.js";
import { planFixes } from "../fix/index.js";
import { applySnapshotPatch, patchBase } from "./apply.js";
import { comparePatchFindings } from "./compare.js";
import { readPatch } from "./input.js";

export async function reviewPatch(
  root: string,
  base: string,
  file: string | undefined,
  detectors: readonly Detector[],
) {
  const bytes = await readPatch(file);
  const commit = patchBase(root, base);
  const snapshot = await mkdtemp(join(tmpdir(), "offing-patch-review-"));
  const scannedAt = new Date().toISOString();
  try {
    exportRef(root, commit, snapshot);
    const before = await scanRepository(snapshot, detectors, { scannedAt });
    const moved = applySnapshotPatch(snapshot, bytes);
    const after = await scanRepository(snapshot, detectors, { scannedAt });
    const findings = comparePatchFindings(before.findings, after.findings, moved);
    const repair = await verifyRepair(snapshot, after, findings.introduced, detectors);
    const coverage = after.coverage;
    const status = coverage?.ecosystems.length ? "compared" : "no-data";
    return {
      schemaVersion: "offing.patch-review.v1",
      status,
      base: commit,
      ...findings,
      coverage,
      data: after.data,
      repair,
    };
  } finally {
    await rm(snapshot, { recursive: true, force: true });
  }
}

async function verifyRepair(
  snapshot: string,
  after: Awaited<ReturnType<typeof scanRepository>>,
  introduced: typeof after.findings,
  detectors: readonly Detector[],
) {
  if (introduced.length === 0) return undefined;
  const patches = await planFixes({ ...after, findings: introduced });
  if (patches.length === 0) return undefined;
  try {
    const preview = patches.map(({ diff }) => diff.trimEnd() + "\n").join("");
    applySnapshotPatch(snapshot, Buffer.from(preview));
    const repaired = await scanRepository(snapshot, detectors, { scannedAt: after.scannedAt });
    const verification = comparePatchFindings(after.findings, repaired.findings, new Map());
    const eligible = new Set(introduced);
    if (verification.introduced.length || !verification.fixed.some((finding) => eligible.has(finding))) {
      return { status: "unverified", reason: "Repair did not remove an introduced finding without adding risk." };
    }
    return { status: "verified", patch: preview, fixed: verification.fixed.map(({ id }) => id) };
  } catch (error) {
    return { status: "unverified", reason: error instanceof Error ? error.message : String(error) };
  }
}
