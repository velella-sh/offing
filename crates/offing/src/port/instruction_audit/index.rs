//! Scaffold for `src/instruction-audit/index.ts`.

const SOURCE: &str = "src/instruction-audit/index.ts";

/// ```typescript
/// maskManaged(content: string): string
/// ```
pub fn mask_managed(_content_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "maskManaged")
}

/// ```typescript
/// callback_20_10(line)
/// ```
pub fn mask_managed_callback_20_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_20_10")
}

/// ```typescript
/// evidenceOf(scan: {
///     ruleId: string;
///     title: string;
///     severity: InstructionEvidence["severity"];
///     sources: readonly NonNullable<InstructionEvidence["source"]>[];
///     replacement?: string | null;
///   }, item: InstructionEvidence): InstructionEvidence
/// ```
pub fn evidence_of(
    _scan_1: &serde_json::Value,
    _item_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evidenceOf")
}

/// ```typescript
/// scanCandidate(file: string, candidate: Instruction, check: Checker): Promise<InstructionEvidence[]>
/// ```
pub fn scan_candidate(
    _file_1: &str,
    _candidate_2: &serde_json::Value,
    _check_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "scanCandidate")
}

/// ```typescript
/// callback_64_62(finding)
/// ```
pub fn scan_candidate_callback_64_62(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_62")
}

/// ```typescript
/// callback_69_29(finding)
/// ```
pub fn scan_candidate_callback_69_29(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_29")
}

/// ```typescript
/// readFileCandidates(root: string, path: string, issues: InputIssue[]): Promise<Instruction[]>
/// ```
pub fn read_file_candidates(
    _root_1: &str,
    _path_2: &str,
    _issues_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readFileCandidates")
}

/// ```typescript
/// callback_80_47()
/// ```
pub fn read_file_candidates_callback_80_47() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_47")
}

/// ```typescript
/// auditInstructions(target: string): Promise<InstructionReport>
/// ```
pub fn audit_instructions(_target_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "auditInstructions")
}
