import { immutableCommit } from "../merge-result-review/refs.js";

export interface RunTarget {
  sha: string;
  path: string;
  job: string;
  trigger?: string;
  combination?: string;
}

interface HostRun extends RunTarget {
  id: string;
  conclusion: "success" | "failure" | "cancelled" | "skipped" | "in-progress";
  started: boolean;
}

/** Supplied only by the host from authenticated job records. Repository files are never a source. */
export type RunEvidence =
  | { origin: "github-actions"; runs: readonly HostRun[] }
  | { origin: "unavailable"; reason: "fork-evidence-unavailable" | "run-evidence-unavailable" };

export type RunObservation =
  | {
      status: "unknown";
      reason:
        | "configuration-only"
        | "fork-evidence-unavailable"
        | "run-evidence-unavailable"
        | "run-not-found"
        | "ambiguous-run";
    }
  | { status: "observed"; id: string; started: boolean; successful: boolean; conclusion: HostRun["conclusion"] };

export function observeRun(target: RunTarget, evidence?: RunEvidence): RunObservation {
  if (!evidence) return { status: "unknown", reason: "configuration-only" };
  if (evidence.origin === "unavailable") return { status: "unknown", reason: evidence.reason };
  const matches = evidence.runs.filter(
    ({ sha, path, job, trigger, combination, id }) =>
      immutableCommit(sha) &&
      sha === target.sha &&
      path === target.path &&
      job === target.job &&
      trigger === target.trigger &&
      combination === target.combination &&
      /^[1-9]\d*$/u.test(id),
  );
  const [record, duplicate] = matches;
  if (!record) return { status: "unknown", reason: "run-not-found" };
  if (duplicate) return { status: "unknown", reason: "ambiguous-run" };
  const { id, conclusion } = record;
  const started = record.started && conclusion !== "skipped";
  return { status: "observed", id, started, successful: started && conclusion === "success", conclusion };
}

/** A caller supplies this only after verifying the proof and resolving the upgrade it covers. */
export interface VerifiedMigrationProof {
  sha: string;
  upgrade: import("../upgrade-completeness/scope.js").UpgradeGroup;
  id: string;
  verdict: "passed" | "failed";
}
