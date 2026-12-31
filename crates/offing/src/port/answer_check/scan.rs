//! Scaffold for `src/answer-check/scan.ts`.

const SOURCE: &str = "src/answer-check/scan.ts";

/// ```typescript
/// dependency(input: Parameters<DependencyChecker>[0])
/// ```
pub fn dependency(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "dependency")
}

/// ```typescript
/// evidence(finding: Omit<AnswerFinding, "line" | "localLine" | "replacement"> & { replacement?: string | null }, localLine: number, block: AnswerBlock): AnswerFinding
/// ```
pub fn evidence(
    _finding_1: &serde_json::Value,
    _local_line_2: f64,
    _block_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evidence")
}

/// ```typescript
/// unsupported(line: number, reason: string, localLine?: number): AnswerCheck
/// ```
pub fn unsupported(
    _line_1: f64,
    _reason_2: &str,
    _local_line_3: Option<f64>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unsupported")
}

/// ```typescript
/// scanCandidate(block: AnswerBlock, candidate: Instruction, scanners: AnswerScanners): Promise<AnswerCheck>
/// ```
pub fn scan_candidate(
    _block_1: &serde_json::Value,
    _candidate_2: &serde_json::Value,
    _scanners_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanCandidate")
}

/// ```typescript
/// callback_84_68(item)
/// ```
pub fn scan_candidate_callback_84_68(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_68")
}

/// ```typescript
/// callback_92_42(item)
/// ```
pub fn scan_candidate_callback_92_42(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_42")
}

/// ```typescript
/// scanAnswerBlock(block: AnswerBlock, limit: number, scanners = defaultScanners)
/// ```
pub fn scan_answer_block(
    _block_1: &serde_json::Value,
    _limit_2: f64,
    _scanners_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanAnswerBlock")
}
