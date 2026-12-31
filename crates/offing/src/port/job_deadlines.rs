//! Scaffold for `src/job-deadlines.ts`.

const SOURCE: &str = "src/job-deadlines.ts";

/// ```typescript
/// workflowJobs(contents: string): WorkflowJob[]
/// ```
pub fn workflow_jobs(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "workflowJobs")
}

/// ```typescript
/// callback_27_56({ key, value })
/// ```
pub fn workflow_jobs_callback_27_56(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_27_56")
}

/// ```typescript
/// callback_32_29({ key, value })
/// ```
pub fn workflow_jobs_callback_32_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_29")
}

/// ```typescript
/// callback_40_17({ name })
/// ```
pub fn workflow_jobs_callback_32_29_callback_40_17(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_17")
}

/// ```typescript
/// callback_41_14(e)
/// ```
pub fn workflow_jobs_callback_32_29_callback_41_14(
    _e_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_14")
}

/// ```typescript
/// owns(line)
/// ```
pub fn workflow_jobs_callback_32_29_owns(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "owns")
}

/// ```typescript
/// earliest(left: DatedFinding, right: DatedFinding): number
/// ```
pub fn earliest(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "earliest")
}

/// ```typescript
/// judgeJob(path: string, job: WorkflowJob, result: ScanResult, today: string): JobDeadline
/// ```
pub fn judge_job(
    _path_1: &str,
    _job_2: &serde_json::Value,
    _result_3: &crate::types::ScanResult,
    _today_4: &str,
) -> crate::StubResult<crate::types::JobDeadline> {
    crate::stub(SOURCE, "judgeJob")
}

/// ```typescript
/// here<T extends { location: { path: string; line?: number } }>(items: readonly T[]): T[]
/// ```
pub fn judge_job_here(_items_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "here")
}

/// ```typescript
/// callback_67_18({ location })
/// ```
pub fn judge_job_here_callback_67_18(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_18")
}

/// ```typescript
/// callback_69_13(finding): finding is DatedFinding
/// ```
pub fn judge_job_callback_69_13(_finding_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_69_13")
}

/// ```typescript
/// withJobDeadlines(result: ScanResult): Promise<ScanResult>
/// ```
pub fn with_job_deadlines(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "withJobDeadlines")
}

/// ```typescript
/// callback_111_45(job)
/// ```
pub fn with_job_deadlines_callback_111_45(
    _job_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_45")
}

/// ```typescript
/// callback_115_5(left, right)
/// ```
pub fn with_job_deadlines_callback_115_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_115_5")
}
