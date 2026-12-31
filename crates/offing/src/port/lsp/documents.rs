//! Scaffold for `src/lsp/documents.ts`.

const SOURCE: &str = "src/lsp/documents.ts";

/// ```typescript
/// new(options: DocumentStoreOptions)
/// ```
pub fn document_store_new(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// setWorkspaceRoot(root: string | undefined): void
/// ```
pub fn document_store_set_workspace_root(_root_1: Option<&str>) -> crate::StubResult<()> {
    crate::stub(SOURCE, "setWorkspaceRoot")
}

/// ```typescript
/// get(uri: string): OpenDocument | undefined
/// ```
pub fn document_store_get(_uri_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "get")
}

/// ```typescript
/// values(): IterableIterator<OpenDocument>
/// ```
pub fn document_store_values() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "values")
}

/// ```typescript
/// open(params: unknown): void
/// ```
pub fn document_store_open(_params_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "open")
}

/// ```typescript
/// callback_84_40(error: unknown)
/// ```
pub fn document_store_open_callback_84_40(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_40")
}

/// ```typescript
/// change(params: unknown): void
/// ```
pub fn document_store_change(_params_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "change")
}

/// ```typescript
/// save(params: unknown): void
/// ```
pub fn document_store_save(_params_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "save")
}

/// ```typescript
/// close(params: unknown): Promise<void>
/// ```
pub fn document_store_close(_params_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "close")
}

/// ```typescript
/// settled(): Promise<void>
/// ```
pub fn document_store_settled() -> crate::StubResult<()> {
    crate::stub(SOURCE, "settled")
}

/// ```typescript
/// callback_130_56(document)
/// ```
pub fn document_store_settled_callback_130_56(
    _document_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_130_56")
}

/// ```typescript
/// dispose(): Promise<void>
/// ```
pub fn document_store_dispose() -> crate::StubResult<()> {
    crate::stub(SOURCE, "dispose")
}

/// ```typescript
/// callback_137_56(document)
/// ```
pub fn document_store_dispose_callback_137_56(
    _document_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_137_56")
}

/// ```typescript
/// callback_139_40(document)
/// ```
pub fn document_store_dispose_callback_139_40(
    _document_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_139_40")
}

/// ```typescript
/// retire(document: OpenDocument): Promise<void>
/// ```
pub fn document_store_retire(_document_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "retire")
}

/// ```typescript
/// scanDocument(document: OpenDocument): Promise<void>
/// ```
pub fn document_store_scan_document(_document_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "scanDocument")
}

/// ```typescript
/// callback_170_41(finding)
/// ```
pub fn document_store_scan_document_callback_170_41(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_170_41")
}

/// ```typescript
/// callback_174_41(finding)
/// ```
pub fn document_store_scan_document_callback_174_41(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_174_41")
}

/// ```typescript
/// schedule(document: OpenDocument, immediate: boolean): void
/// ```
pub fn document_store_schedule(
    _document_1: &serde_json::Value,
    _immediate_2: bool,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "schedule")
}

/// ```typescript
/// run(): void
/// ```
pub fn document_store_schedule_run() -> crate::StubResult<()> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_184_15()
/// ```
pub fn document_store_schedule_run_callback_184_15() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_184_15")
}

/// ```typescript
/// callback_185_16(error: unknown)
/// ```
pub fn document_store_schedule_run_callback_185_16(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_185_16")
}

/// ```typescript
/// cancel(document: OpenDocument): void
/// ```
pub fn document_store_cancel(_document_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "cancel")
}

/// ```typescript
/// publishDiagnostics(document: OpenDocument): void
/// ```
pub fn document_store_publish_diagnostics(
    _document_1: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "publishDiagnostics")
}

/// ```typescript
/// documentPath(uri: string): string | undefined
/// ```
pub fn document_store_document_path(_uri_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "documentPath")
}

/// ```typescript
/// workspaceRootFrom(params: JsonObject | undefined): string | undefined
/// ```
pub fn workspace_root_from(
    _params_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "workspaceRootFrom")
}

/// ```typescript
/// uriToFilePath(uri: string): string | undefined
/// ```
pub fn uri_to_file_path(_uri_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "uriToFilePath")
}
