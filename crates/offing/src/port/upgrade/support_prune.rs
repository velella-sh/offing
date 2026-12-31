//! Scaffold for `src/upgrade/support-prune.ts`.

const SOURCE: &str = "src/upgrade/support-prune.ts";

/// ```typescript
/// dropUncovered(context: PruneContext, entry: ComponentEntry): void
/// ```
pub fn drop_uncovered(
    _context_1: &serde_json::Value,
    _entry_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "dropUncovered")
}

/// ```typescript
/// callback_24_41(candidate)
/// ```
pub fn drop_uncovered_callback_24_41(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_24_41")
}

/// ```typescript
/// requirementIssue(context: PruneContext, row: ActiveRow, requirement: CompiledRequirement): RequirementIssue | undefined
/// ```
pub fn requirement_issue(
    _context_1: &serde_json::Value,
    _row_2: &serde_json::Value,
    _requirement_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "requirementIssue")
}

/// ```typescript
/// callback_52_26(candidate)
/// ```
pub fn requirement_issue_callback_52_26(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_26")
}

/// ```typescript
/// survives(context: PruneContext, candidate: Candidate): boolean
/// ```
pub fn survives(
    _context_1: &serde_json::Value,
    _candidate_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "survives")
}

/// ```typescript
/// callback_61_27(row)
/// ```
pub fn survives_callback_61_27(_row_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_27")
}

/// ```typescript
/// callback_63_12(requirement)
/// ```
pub fn survives_callback_61_27_callback_63_12(
    _requirement_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_12")
}

/// ```typescript
/// callback_64_15(issue): issue is RequirementIssue
/// ```
pub fn survives_callback_61_27_callback_64_15(
    _issue_1: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_64_15")
}

/// ```typescript
/// callback_67_19(list)
/// ```
pub fn survives_callback_67_19(
    _list_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_19")
}

/// ```typescript
/// prunePass(context: PruneContext): boolean
/// ```
pub fn prune_pass(_context_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "prunePass")
}

/// ```typescript
/// callback_81_43(candidate)
/// ```
pub fn prune_pass_callback_81_43(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_43")
}

/// ```typescript
/// pruneCandidates(context: PruneContext): void
/// ```
pub fn prune_candidates(_context_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "pruneCandidates")
}
