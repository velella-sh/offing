//! Scaffold for `src/migration-evidence-review/review.ts`.

const SOURCE: &str = "src/migration-evidence-review/review.ts";

/// ```typescript
/// related(job: VerificationJob, entry: UpgradeOccurrence): boolean
/// ```
pub fn related(
    _job_1: &serde_json::Value,
    _entry_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "related")
}

/// ```typescript
/// callback_25_7({ command, directory })
/// ```
pub fn related_callback_25_7(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_7")
}

/// ```typescript
/// migrationProof(upgrade: UpgradeGroup, sha: string, proofs: readonly VerifiedMigrationProof[]): MigrationReview["proof"]
/// ```
pub fn migration_proof(
    _upgrade_1: &serde_json::Value,
    _sha_2: &str,
    _proofs_3: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "migrationProof")
}

/// ```typescript
/// callback_38_5(entry)
/// ```
pub fn migration_proof_callback_38_5(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_5")
}

/// ```typescript
/// jobObservation({ path, job, triggers, matrix }: VerificationJob, sha: string, evidence?: RunEvidence)
/// ```
pub fn job_observation(
    _binding_1: &serde_json::Value,
    _sha_2: &str,
    _evidence_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "jobObservation")
}

/// ```typescript
/// reviewMigrationEvidence(before: readonly VerificationJob[], after: readonly VerificationJob[], groups: readonly ReviewedUpgrade[], sha: string, evidence?: RunEvidence, proofs: readonly VerifiedMigrationProof[] = []): MigrationReview[]
/// ```
pub fn review_migration_evidence(
    _before_1: &[serde_json::Value],
    _after_2: &[serde_json::Value],
    _groups_3: &[serde_json::Value],
    _sha_4: &str,
    _evidence_5: Option<&serde_json::Value>,
    _proofs_6: Option<&[serde_json::Value]>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "reviewMigrationEvidence")
}

/// ```typescript
/// callback_68_35(job)
/// ```
pub fn review_migration_evidence_callback_68_35(
    _job_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_35")
}

/// ```typescript
/// callback_69_25({ evidence: occurrences, ecosystem, identity, workspace, basis, from, to })
/// ```
pub fn review_migration_evidence_callback_69_25(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_25")
}

/// ```typescript
/// callback_71_40({ decision })
/// ```
pub fn review_migration_evidence_callback_69_25_callback_71_40(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_71_40")
}

/// ```typescript
/// callback_73_7(job)
/// ```
pub fn review_migration_evidence_callback_69_25_callback_73_7(
    _job_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_7")
}

/// ```typescript
/// callback_75_22({ head, base })
/// ```
pub fn review_migration_evidence_callback_69_25_callback_73_7_callback_75_22(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_22")
}

/// ```typescript
/// callback_77_44(job)
/// ```
pub fn review_migration_evidence_callback_69_25_callback_77_44(
    _job_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_44")
}

/// ```typescript
/// callback_78_35(job)
/// ```
pub fn review_migration_evidence_callback_69_25_callback_78_35(
    _job_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_35")
}
