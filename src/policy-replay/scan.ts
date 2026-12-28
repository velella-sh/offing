import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { collectCiEvidence, type CiGateConfiguration } from "../ci-gate/evidence.js";
import type { CiGateEvidence, CiGateFinding } from "../ci-gate/contracts.js";
import { exportRef } from "../diff.js";
import { severityValues, type Severity } from "../domain.js";
import { scanRepository } from "../engine/index.js";
import type { Detector } from "../sdk.js";
import type { ReplayProvenance, ReplayRevisions } from "./contracts.js";

function isFinding(value: unknown): value is CiGateFinding {
  return (
    typeof value === "object" &&
    value !== null &&
    "id" in value &&
    typeof value.id === "string" &&
    "severity" in value &&
    severityValues.some((severity) => severity === value.severity) &&
    "fixable" in value &&
    typeof value.fixable === "boolean" &&
    "eligible" in value &&
    typeof value.eligible === "boolean"
  );
}

export function isReplayEvidence(value: unknown): value is CiGateEvidence {
  return (
    typeof value === "object" &&
    value !== null &&
    "introduced" in value &&
    Array.isArray(value.introduced) &&
    value.introduced.every(isFinding) &&
    "existing" in value &&
    Array.isArray(value.existing) &&
    value.existing.every(isFinding) &&
    "resolved" in value &&
    Array.isArray(value.resolved) &&
    value.resolved.every((item) => typeof item === "string") &&
    "policyViolations" in value &&
    typeof value.policyViolations === "number" &&
    Number.isSafeInteger(value.policyViolations) &&
    value.policyViolations >= 0
  );
}

interface ScanSetup {
  historyRoot: string;
  repositorySettings: NonNullable<Parameters<typeof scanRepository>[2]>["repositorySettings"];
  detectors: readonly Detector[];
  gate: CiGateConfiguration;
}

export function scanChange(setup: ScanSetup) {
  return async (pair: ReplayRevisions, provenance: ReplayProvenance, signal: AbortSignal) => {
    const parent = await mkdtemp(join(tmpdir(), "offing-replay-"));
    try {
      const base = await scanSnapshot(setup, parent, pair.base, provenance, signal);
      const head = await scanSnapshot(setup, parent, pair.head, provenance, signal);
      if (base.coverage?.truncated || head.coverage?.truncated) {
        return { kind: "unsupported", reason: "scan-coverage-truncated" } as const;
      }
      if (!base.coverage?.ecosystems.length && !head.coverage?.ecosystems.length) {
        return { kind: "no-data", reason: "no-detector-inputs" } as const;
      }
      if (
        (base.coverage?.unsupportedFiles.length || head.coverage?.unsupportedFiles.length) &&
        !base.findings.length &&
        !head.findings.length
      ) {
        return { kind: "unsupported", reason: "unsupported-detector-inputs" } as const;
      }
      signal.throwIfAborted();
      return { kind: "scanned", value: await collectCiEvidence(base, head, setup.gate) } as const;
    } finally {
      await rm(parent, { recursive: true, force: true });
    }
  };
}

async function scanSnapshot(
  setup: ScanSetup,
  workspace: string,
  ref: string,
  provenance: ReplayProvenance,
  signal: AbortSignal,
) {
  signal.throwIfAborted();
  const snapshot = await mkdtemp(join(workspace, "snapshot-"));
  exportRef(setup.historyRoot, ref, snapshot);
  const result = await scanRepository(snapshot, setup.detectors, {
    scannedAt: provenance.evaluatedAt,
    dataVersion: provenance.ebbDataVersion,
    noCache: true,
    repositorySettings: setup.repositorySettings ?? {},
  });
  signal.throwIfAborted();
  if (result.data?.version !== provenance.ebbDataVersion) throw new Error("Ebb data version changed during replay.");
  return result;
}

export function replayThresholds(input: readonly string[]): Severity[] {
  return severityValues.filter((severity) => input.includes(severity));
}
