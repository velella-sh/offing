//! Scaffold for `src/config-validate.ts`.

const SOURCE: &str = "src/config-validate.ts";

/// ```typescript
/// compileSchema(): Promise<ValidateFunction<unknown>>
/// ```
pub fn compile_schema() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compileSchema")
}

/// ```typescript
/// pointerFor(path: JSONPath): string
/// ```
pub fn pointer_for(_path_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "pointerFor")
}

/// ```typescript
/// callback_50_19(part)
/// ```
pub fn pointer_for_callback_50_19(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_19")
}

/// ```typescript
/// diagnostic(file: string, issue: Issue, position: Position = { line: 1, column: 1 }): ConfigDiagnostic
/// ```
pub fn diagnostic(
    _file_1: &str,
    _issue_2: &serde_json::Value,
    _position_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "diagnostic")
}

/// ```typescript
/// syntaxIssue(message: string): Issue
/// ```
pub fn syntax_issue(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "syntaxIssue")
}

/// ```typescript
/// sourceLocations(text: string, file: string)
/// ```
pub fn source_locations(_text_1: &str, _file_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sourceLocations")
}

/// ```typescript
/// recordValue(_offset: number, _length: number, line: number, column: number, path: () => JSONPath)
/// ```
pub fn source_locations_record_value(
    _offset_1: f64,
    _length_2: f64,
    _line_3: f64,
    _column_4: f64,
    _path_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "recordValue")
}

/// ```typescript
/// onLiteralValue(_value, ...location)
/// ```
pub fn source_locations_on_literal_value(
    _value_1: &serde_json::Value,
    _location_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "onLiteralValue")
}

/// ```typescript
/// onObjectProperty(key, _offset, _length, line, column, path)
/// ```
pub fn source_locations_on_object_property(
    _key_1: &serde_json::Value,
    _offset_2: &serde_json::Value,
    _length_3: &serde_json::Value,
    _line_4: &serde_json::Value,
    _column_5: &serde_json::Value,
    _path_6: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "onObjectProperty")
}

/// ```typescript
/// onError(code, _offset, _length, line, column)
/// ```
pub fn source_locations_on_error(
    _code_1: &serde_json::Value,
    _offset_2: &serde_json::Value,
    _length_3: &serde_json::Value,
    _line_4: &serde_json::Value,
    _column_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "onError")
}

/// ```typescript
/// expectedValue(error: ErrorObject): string
/// ```
pub fn expected_value(_error_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "expectedValue")
}

/// ```typescript
/// callback_101_58(value: unknown)
/// ```
pub fn expected_value_callback_101_58(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_58")
}

/// ```typescript
/// schemaDiagnostic(file: string, error: ErrorObject, locations: ReturnType<typeof sourceLocations>): ConfigDiagnostic
/// ```
pub fn schema_diagnostic(
    _file_1: &str,
    _error_2: &serde_json::Value,
    _locations_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "schemaDiagnostic")
}

/// ```typescript
/// deprecations(file: string, keys: Map<string, Position>): ConfigDiagnostic[]
/// ```
pub fn deprecations(
    _file_1: &str,
    _keys_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "deprecations")
}

/// ```typescript
/// callback_150_50(key)
/// ```
pub fn deprecations_callback_150_50(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_150_50")
}

/// ```typescript
/// limitDiagnostic(file: string, detail: string): ConfigDiagnostic
/// ```
pub fn limit_diagnostic(_file_1: &str, _detail_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "limitDiagnostic")
}

/// ```typescript
/// validateText(file: string, text: string): Promise<InspectedSource>
/// ```
pub fn validate_text(_file_1: &str, _text_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "validateText")
}

/// ```typescript
/// callback_193_38(error)
/// ```
pub fn validate_text_callback_193_38(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_193_38")
}

/// ```typescript
/// callback_195_12(left, right)
/// ```
pub fn validate_text_callback_195_12(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_195_12")
}

/// ```typescript
/// unreadable(file: string, detail: string): ConfigDiagnostic
/// ```
pub fn unreadable(_file_1: &str, _detail_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unreadable")
}

/// ```typescript
/// inspectFile(file: string): Promise<InspectedSource>
/// ```
pub fn inspect_file(_file_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inspectFile")
}

/// ```typescript
/// explicitConfigPath(path: string): Promise<string>
/// ```
pub fn explicit_config_path(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "explicitConfigPath")
}

/// ```typescript
/// callback_225_43()
/// ```
pub fn explicit_config_path_callback_225_43() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_225_43")
}

/// ```typescript
/// inspectConfig(path?: string): Promise<ConfigValidationResult>
/// ```
pub fn inspect_config(_path_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inspectConfig")
}

/// ```typescript
/// inspectDiscoveredConfig(path: string)
/// ```
pub fn inspect_discovered_config(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inspectDiscoveredConfig")
}

/// ```typescript
/// callback_242_43()
/// ```
pub fn inspect_discovered_config_callback_242_43() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_242_43")
}

/// ```typescript
/// inspectResolvedConfig(file: string | null)
/// ```
pub fn inspect_resolved_config(_file_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "inspectResolvedConfig")
}

/// ```typescript
/// callback_252_30(item)
/// ```
pub fn inspect_resolved_config_callback_252_30(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_252_30")
}

/// ```typescript
/// renderConfigDiagnostic({
///   file,
///   line,
///   column,
///   message,
///   severity,
///   suggestion,
/// }: ConfigDiagnostic): string
/// ```
pub fn render_config_diagnostic(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderConfigDiagnostic")
}
