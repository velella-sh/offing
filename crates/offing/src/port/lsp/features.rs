//! Scaffold for `src/lsp/features.ts`.

const SOURCE: &str = "src/lsp/features.ts";

/// ```typescript
/// hoverResult(document: OpenDocument, position: LspPosition): JsonObject | null
/// ```
pub fn hover_result(
    _document_1: &serde_json::Value,
    _position_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "hoverResult")
}

/// ```typescript
/// codeActionsFor(document: OpenDocument, params: unknown): JsonObject[]
/// ```
pub fn code_actions_for(
    _document_1: &serde_json::Value,
    _params_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "codeActionsFor")
}

/// ```typescript
/// callback_33_37(kind)
/// ```
pub fn code_actions_for_callback_33_37(
    _kind_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_37")
}

/// ```typescript
/// callback_38_12(diagnostic)
/// ```
pub fn code_actions_for_callback_38_12(
    _diagnostic_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_12")
}

/// ```typescript
/// callback_43_29(finding, index)
/// ```
pub fn code_actions_for_callback_43_29(
    _finding_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_29")
}

/// ```typescript
/// findingById(documents: Iterable<OpenDocument>, id: unknown, uri: unknown): Finding | undefined
/// ```
pub fn finding_by_id(
    _documents_1: &serde_json::Value,
    _id_2: &serde_json::Value,
    _uri_3: &serde_json::Value,
) -> crate::StubResult<Option<crate::types::Finding>> {
    crate::stub(SOURCE, "findingById")
}

/// ```typescript
/// callback_80_32(candidate)
/// ```
pub fn finding_by_id_callback_80_32(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_80_32")
}

/// ```typescript
/// callback_81_43(finding)
/// ```
pub fn finding_by_id_callback_81_43(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_81_43")
}

/// ```typescript
/// callback_85_42(finding)
/// ```
pub fn finding_by_id_callback_85_42(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_85_42")
}

/// ```typescript
/// findingIndexAt(document: OpenDocument, position: LspPosition): number
/// ```
pub fn finding_index_at(
    _document_1: &serde_json::Value,
    _position_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "findingIndexAt")
}

/// ```typescript
/// callback_92_49(diagnostic)
/// ```
pub fn finding_index_at_callback_92_49(
    _diagnostic_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_49")
}

/// ```typescript
/// callback_94_41(diagnostic)
/// ```
pub fn finding_index_at_callback_94_41(
    _diagnostic_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_41")
}

/// ```typescript
/// hoverAt(document: OpenDocument, params: unknown): JsonObject | null
/// ```
pub fn hover_at(
    _document_1: &serde_json::Value,
    _params_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "hoverAt")
}
