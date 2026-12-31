//! Scaffold for `src/forecast-tool/report.ts`.

const SOURCE: &str = "src/forecast-tool/report.ts";

/// ```typescript
/// readStandardReferences(text: string, data: ForecastData, path?: string): Reference[]
/// ```
pub fn read_standard_references(
    _text_1: &str,
    _data_2: &serde_json::Value,
    _path_3: Option<&str>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readStandardReferences")
}

/// ```typescript
/// readReferences(contents: string, data: ForecastData, path?: string): Reference[]
/// ```
pub fn read_references(
    _contents_1: &str,
    _data_2: &serde_json::Value,
    _path_3: Option<&str>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readReferences")
}

/// ```typescript
/// matchingRules(rules: readonly RegistryV2Rule[], version: string, runtime: Reference["runtime"]): RegistryV2Rule[]
/// ```
pub fn matching_rules(
    _rules_1: &[serde_json::Value],
    _version_2: &str,
    _runtime_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "matchingRules")
}

/// ```typescript
/// callback_45_37(rule)
/// ```
pub fn matching_rules_callback_45_37(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_37")
}

/// ```typescript
/// callback_59_36({ rule })
/// ```
pub fn matching_rules_callback_59_36(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_36")
}

/// ```typescript
/// callback_65_23(rule)
/// ```
pub fn matching_rules_callback_65_23(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_65_23")
}

/// ```typescript
/// indexRules(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]>
/// ```
pub fn index_rules(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "indexRules")
}

/// ```typescript
/// reportFromReferences(references: Reference[], data: ForecastData, today: string, root: string, limit = Infinity)
/// ```
pub fn report_from_references(
    _references_1: &[serde_json::Value],
    _data_2: &serde_json::Value,
    _today_3: &str,
    _root_4: &str,
    _limit_5: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reportFromReferences")
}

/// ```typescript
/// callback_122_7(left, right)
/// ```
pub fn report_from_references_callback_122_7(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_122_7")
}

/// ```typescript
/// createReport(contents: string, data: ForecastData, today: string, path?: string)
/// ```
pub fn create_report(
    _contents_1: &str,
    _data_2: &serde_json::Value,
    _today_3: &str,
    _path_4: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createReport")
}

/// ```typescript
/// checkDeclarationLimit(total: number): void
/// ```
pub fn check_declaration_limit(_total_1: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "checkDeclarationLimit")
}

/// ```typescript
/// createToolReport(contents: string, data: ForecastData, today: string, path?: string)
/// ```
pub fn create_tool_report(
    _contents_1: &str,
    _data_2: &serde_json::Value,
    _today_3: &str,
    _path_4: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createToolReport")
}

/// ```typescript
/// createRepositoryReport(files: readonly { path: string; contents: string }[], data: ForecastData, today: string, root: string)
/// ```
pub fn create_repository_report(
    _files_1: &[serde_json::Value],
    _data_2: &serde_json::Value,
    _today_3: &str,
    _root_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createRepositoryReport")
}
