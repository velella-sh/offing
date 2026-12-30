import { workflowWorkspace } from "../upgrade-completeness/runtimes.js";
import type { ReviewedUpgrade } from "../upgrade-completeness/review.js";
import { scopeKey, type UpgradeGroup, type UpgradeOccurrence } from "../upgrade-completeness/scope.js";
import {
  compareVerificationJob,
  jobKey,
  validationRuntime,
  type ConfigurationChange,
  type VerificationJob,
} from "./config.js";
import { observeRun, type RunEvidence, type RunObservation, type VerifiedMigrationProof } from "./runs.js";

export interface MigrationReview {
  upgrade: UpgradeGroup;
  configuration: ConfigurationChange[];
  proof:
    | { status: "unknown"; reason: "proof-unavailable" | "ambiguous-proof" }
    | { status: "verified"; id: string; verdict: "passed" | "failed" };
  runs: { path: string; job: string; evidence: RunObservation }[];
}

function related(job: VerificationJob, entry: UpgradeOccurrence): boolean {
  if (entry.source === "manifest")
    return job.checks.some(
      ({ command, directory }) =>
        workflowWorkspace(directory) === entry.workspace && validationRuntime(command) === entry.ecosystem,
    );
  if (entry.source === "composite") return false;
  return job.path === entry.location.path && job.job === entry.job;
}

function migrationProof(
  upgrade: UpgradeGroup,
  sha: string,
  proofs: readonly VerifiedMigrationProof[],
): MigrationReview["proof"] {
  const [proof, duplicate] = proofs.filter(
    (entry) =>
      entry.sha === sha &&
      /^[a-f0-9]{64}$/u.test(entry.id) &&
      scopeKey(entry.upgrade) === scopeKey(upgrade) &&
      entry.upgrade.basis === upgrade.basis &&
      entry.upgrade.from === upgrade.from &&
      entry.upgrade.to === upgrade.to,
  );
  if (duplicate) return { status: "unknown", reason: "ambiguous-proof" };
  if (!proof) return { status: "unknown", reason: "proof-unavailable" };
  return { status: "verified", id: proof.id, verdict: proof.verdict };
}

function jobObservation({ path, job, triggers, matrix }: VerificationJob, sha: string, evidence?: RunEvidence) {
  const trigger = triggers.length === 1 ? triggers[0] : undefined;
  const source =
    evidence?.origin === "github-actions" && (!trigger || matrix !== undefined)
      ? ({ origin: "unavailable", reason: "run-evidence-unavailable" } as const)
      : evidence;
  return { path, job, evidence: observeRun({ sha, path, job, ...(trigger ? { trigger } : {}) }, source) };
}

export function reviewMigrationEvidence(
  before: readonly VerificationJob[],
  after: readonly VerificationJob[],
  groups: readonly ReviewedUpgrade[],
  sha: string,
  evidence?: RunEvidence,
  proofs: readonly VerifiedMigrationProof[] = [],
): MigrationReview[] {
  const heads = new Map(after.map((job) => [jobKey(job), job]));
  return groups.flatMap(({ evidence: occurrences, ecosystem, identity, workspace, basis, from, to }) => {
    const upgrade = { ecosystem, identity, workspace, basis, from, to };
    const changed = occurrences.filter(({ decision }) => decision.status === "updated");
    const relevant = before.filter(
      (job) =>
        job.checks.length &&
        changed.some(({ head, base }) => related(job, head) || (base !== undefined && related(job, base))),
    );
    const configuration = relevant.flatMap((job) => compareVerificationJob(job, heads.get(jobKey(job))));
    const runs = relevant.flatMap((job) => {
      const current = heads.get(jobKey(job));
      return current?.checks.length ? [jobObservation(current, sha, evidence)] : [];
    });
    const proof = migrationProof(upgrade, sha, proofs);
    return configuration.length || runs.length || proof.status === "verified"
      ? [{ upgrade, configuration, runs, proof }]
      : [];
  });
}
