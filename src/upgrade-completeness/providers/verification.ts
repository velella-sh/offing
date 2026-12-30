import { verificationJobs } from "../../migration-evidence-review/config.js";
import { reviewMigrationEvidence } from "../../migration-evidence-review/review.js";
import type { RunEvidence } from "../../migration-evidence-review/runs.js";
import { readCommitments, supportConstraints } from "../../support-matrix-verification/commitments.js";
import { readCoverage } from "../../support-matrix-verification/coverage.js";
import { reviewSupportCoverage } from "../../support-matrix-verification/review.js";
import type { WorkflowSnapshot } from "../actions.js";
import type { ReviewedUpgrade } from "../review.js";
import type { UpgradeOccurrence } from "../scope.js";

export async function verificationSnapshot(
  root: string,
  workflows: readonly WorkflowSnapshot[],
  occurrences: readonly UpgradeOccurrence[],
) {
  return {
    workflows,
    jobs: workflows.flatMap(verificationJobs),
    declarations: [...supportConstraints(occurrences), ...(await readCommitments(root))],
  };
}

type VerificationSnapshot = Awaited<ReturnType<typeof verificationSnapshot>>;

interface Comparison {
  base: string;
  head: string;
  before: VerificationSnapshot;
  after: VerificationSnapshot;
  groups: readonly ReviewedUpgrade[];
  runEvidence?: RunEvidence;
}

export function reviewVerification({ base, head, before, after, groups, runEvidence }: Comparison) {
  const migration = reviewMigrationEvidence(before.jobs, after.jobs, groups, head, runEvidence);
  const support = reviewSupportCoverage(
    { declarations: before.declarations, coverage: readCoverage(before.workflows, before.jobs, base) },
    { declarations: after.declarations, coverage: readCoverage(after.workflows, after.jobs, head, runEvidence) },
  );
  return migration.length || support.length ? { verification: { base, head, migration, support } } : {};
}
