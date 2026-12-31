//! Scaffold for `src/detectors/android/parse-settings-gradle.ts`.

const SOURCE: &str = "src/detectors/android/parse-settings-gradle.ts";

/// ```typescript
/// isWs(code: number): boolean
/// ```
pub fn is_ws(_code_1: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isWs")
}

/// ```typescript
/// skipWhitespace(source: string, offset: number): number | undefined
/// ```
pub fn skip_whitespace(_source_1: &str, _offset_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "skipWhitespace")
}

/// ```typescript
/// readQuoted(source: string, offset: number): { value: string; end: number } | undefined
/// ```
pub fn read_quoted(
    _source_1: &str,
    _offset_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readQuoted")
}

/// ```typescript
/// skipOptionalToken(source: string, offset: number, token: number): number | undefined
/// ```
pub fn skip_optional_token(
    _source_1: &str,
    _offset_2: f64,
    _token_3: f64,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "skipOptionalToken")
}

/// ```typescript
/// isIdentifierCode(code: number): boolean
/// ```
pub fn is_identifier_code(_code_1: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isIdentifierCode")
}

/// ```typescript
/// afterVersionKeyword(source: string, index: number): number | undefined
/// ```
pub fn after_version_keyword(_source_1: &str, _index_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "afterVersionKeyword")
}

/// ```typescript
/// readVersionLiteral(source: string, index: number): string | undefined
/// ```
pub fn read_version_literal(_source_1: &str, _index_2: f64) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readVersionLiteral")
}

/// ```typescript
/// readPluginPin(source: string, afterId: number): { kind: AndroidSettingsPluginKind; value: string } | undefined
/// ```
pub fn read_plugin_pin(
    _source_1: &str,
    _after_id_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readPluginPin")
}

/// ```typescript
/// parseAndroidSettingsGradle(contents: string): AndroidSettingsPluginDeclaration[]
/// ```
pub fn parse_android_settings_gradle(
    _contents_1: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseAndroidSettingsGradle")
}

/// ```typescript
/// callback_164_21(left, right)
/// ```
pub fn parse_android_settings_gradle_callback_164_21(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_164_21")
}
