//! Scaffold for `src/inventory/command.ts`.

const SOURCE: &str = "src/inventory/command.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn inventory_usage_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// redactResource(resource: string): string
/// ```
pub fn redact_resource(_resource_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "redactResource")
}

/// ```typescript
/// redactReport(report: InventoryReport): InventoryReport
/// ```
pub fn redact_report(_report_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "redactReport")
}

/// ```typescript
/// callback_31_33(result)
/// ```
pub fn redact_report_callback_31_33(
    _result_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_33")
}

/// ```typescript
/// row(result: InventoryResult, withRules: boolean): string
/// ```
pub fn row(_result_1: &serde_json::Value, _with_rules_2: bool) -> crate::StubResult<String> {
    crate::stub(SOURCE, "row")
}

/// ```typescript
/// callback_45_36(finding)
/// ```
pub fn row_callback_45_36(_finding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_36")
}

/// ```typescript
/// renderInventoryText(report: InventoryReport, options: { color?: boolean } = {}): string
/// ```
pub fn render_inventory_text(
    _report_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderInventoryText")
}

/// ```typescript
/// dim(text: string): string
/// ```
pub fn render_inventory_text_dim(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "dim")
}

/// ```typescript
/// callback_56_42(result)
/// ```
pub fn render_inventory_text_callback_56_42(
    _result_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_42")
}

/// ```typescript
/// callback_58_5(result)
/// ```
pub fn render_inventory_text_callback_58_5(
    _result_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_58_5")
}

/// ```typescript
/// callback_60_40(result)
/// ```
pub fn render_inventory_text_callback_60_40(
    _result_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_40")
}

/// ```typescript
/// parseArguments(args: string[]): InventoryOptions
/// ```
pub fn parse_arguments(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseArguments")
}

/// ```typescript
/// gateOf(option: string | undefined, configured: Severity | "none" | undefined): Severity | "none"
/// ```
pub fn gate_of(
    _option_1: Option<&str>,
    _configured_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gateOf")
}

/// ```typescript
/// reachesGate(results: readonly InventoryResult[], gate: Severity | "none"): boolean
/// ```
pub fn reaches_gate(
    _results_1: &[serde_json::Value],
    _gate_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "reachesGate")
}

/// ```typescript
/// callback_144_5(result)
/// ```
pub fn reaches_gate_callback_144_5(
    _result_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_144_5")
}

/// ```typescript
/// readableFile(file: string): Promise<boolean>
/// ```
pub fn readable_file(_file_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "readableFile")
}

/// ```typescript
/// inventoryCommand(args: string[]): Promise<number>
/// ```
pub fn inventory_command(_args_1: &[String]) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "inventoryCommand")
}

/// ```typescript
/// callback_172_52(importer)
/// ```
pub fn inventory_command_callback_172_52(
    _importer_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_52")
}

/// ```typescript
/// callback_173_31(importer)
/// ```
pub fn inventory_command_callback_173_31(
    _importer_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_31")
}
