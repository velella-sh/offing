//! Scaffold for `src/support-matrix-verification/coverage.ts`.

const SOURCE: &str = "src/support-matrix-verification/coverage.ts";

/// ```typescript
/// readBinding(binding: Binding): Coverage
/// ```
pub fn read_binding(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readBinding")
}

/// ```typescript
/// callback_44_5({ line, directory, command })
/// ```
pub fn read_binding_callback_44_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_5")
}

/// ```typescript
/// callback_52_18(check)
/// ```
pub fn read_binding_callback_52_18(
    _check_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_18")
}

/// ```typescript
/// addCoverage(coverage: Coverage, { job, runtime, input, sha, evidence }: Binding, trigger: string, configuration: CoverageRow["configuration"], entry: RuntimeInput["values"][number]): void
/// ```
pub fn add_coverage(
    _coverage_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
    _trigger_3: &str,
    _configuration_4: &serde_json::Value,
    _entry_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addCoverage")
}

/// ```typescript
/// readCoverage(workflows: readonly WorkflowSnapshot[], jobs: readonly VerificationJob[], sha: string, evidence?: RunEvidence): Coverage
/// ```
pub fn read_coverage(
    _workflows_1: &[serde_json::Value],
    _jobs_2: &[serde_json::Value],
    _sha_3: &str,
    _evidence_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readCoverage")
}

/// ```typescript
/// callback_97_34(job)
/// ```
pub fn read_coverage_callback_97_34(
    _job_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_97_34")
}

/// ```typescript
/// callback_98_47({ path, job, triggers, reusable })
/// ```
pub fn read_coverage_callback_98_47(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_47")
}

/// ```typescript
/// callback_99_29(trigger)
/// ```
pub fn read_coverage_callback_98_47_callback_99_29(
    _trigger_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_29")
}
