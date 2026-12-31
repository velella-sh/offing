//! Scaffold for `src/reporters/registry.ts`.

const SOURCE: &str = "src/reporters/registry.ts";

/// ```typescript
/// callback_36_81(reporter)
/// ```
pub fn callback_36_81(_reporter_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_81")
}

/// ```typescript
/// callback_39_81(reporter)
/// ```
pub fn callback_39_81(_reporter_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_81")
}

/// ```typescript
/// getScanReporter(id: string): Reporter | undefined
/// ```
pub fn get_scan_reporter(_id_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "getScanReporter")
}

/// ```typescript
/// formatExpectedList(ids: readonly string[] = SCAN_REPORTERS.map((reporter) => reporter.id)): string
/// ```
pub fn format_expected_list(_ids_1: Option<&[String]>) -> crate::StubResult<String> {
    crate::stub(SOURCE, "formatExpectedList")
}

/// ```typescript
/// callback_50_80(reporter)
/// ```
pub fn format_expected_list_callback_50_80(
    _reporter_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_80")
}

/// ```typescript
/// scanOnlyFormatExtras(): ReadonlyMap<string, readonly string[]>
/// ```
pub fn scan_only_format_extras() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanOnlyFormatExtras")
}

/// ```typescript
/// callback_74_23(command)
/// ```
pub fn scan_only_format_extras_callback_74_23(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_23")
}

/// ```typescript
/// formatCommandGates(): ReadonlyMap<
///   string,
///   { readonly commands: readonly string[]; readonly rejection: string }
/// >
/// ```
pub fn format_command_gates() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "formatCommandGates")
}

/// ```typescript
/// assertReporterContract(reporters: readonly Reporter[] = SCAN_REPORTERS): void
/// ```
pub fn assert_reporter_contract(
    _reporters_1: Option<&[serde_json::Value]>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "assertReporterContract")
}
