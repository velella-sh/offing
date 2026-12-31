//! Scaffold for `src/conformance/trace-reads.ts`.

const SOURCE: &str = "src/conformance/trace-reads.ts";

/// ```typescript
/// relativeInsideRoot(base: string, target: string, pathApi: TracePathApi = hostPath): string | undefined
/// ```
pub fn relative_inside_root(
    _base_1: &str,
    _target_2: &str,
    _path_api_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "relativeInsideRoot")
}

/// ```typescript
/// traceReads(root: string, operation: () => Promise<unknown>): Promise<string[]>
/// ```
pub fn trace_reads(
    _root_1: &str,
    _operation_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "traceReads")
}

/// ```typescript
/// note(target: unknown): void
/// ```
pub fn trace_reads_note(_target_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "note")
}

/// ```typescript
/// callback_51_19(target: unknown, ...rest: unknown[])
/// ```
pub fn trace_reads_callback_51_19(
    _target_1: &serde_json::Value,
    _rest_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_19")
}

/// ```typescript
/// callback_55_15(target: unknown, ...rest: unknown[])
/// ```
pub fn trace_reads_callback_55_15(
    _target_1: &serde_json::Value,
    _rest_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_15")
}

/// ```typescript
/// callback_59_22(target: unknown, ...rest: unknown[])
/// ```
pub fn trace_reads_callback_59_22(
    _target_1: &serde_json::Value,
    _rest_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_22")
}

/// ```typescript
/// callback_63_26(target: unknown, ...rest: unknown[])
/// ```
pub fn trace_reads_callback_63_26(
    _target_1: &serde_json::Value,
    _rest_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_26")
}
