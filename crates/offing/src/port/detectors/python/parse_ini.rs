//! Scaffold for `src/detectors/python/parse-ini.ts`.

const SOURCE: &str = "src/detectors/python/parse-ini.ts";

/// ```typescript
/// isRuntimeOption(name: IniFile, section: string, option: string | undefined): boolean
/// ```
pub fn is_runtime_option(
    _name_1: &serde_json::Value,
    _section_2: &str,
    _option_3: Option<&str>,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRuntimeOption")
}

/// ```typescript
/// toxPythonVersions(value: string): Set<string>
/// ```
pub fn tox_python_versions(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toxPythonVersions")
}

/// ```typescript
/// iniDeclarations(path: string, name: IniFile, line: number, value: string, previous?: Declaration)
/// ```
pub fn ini_declarations(
    _path_1: &str,
    _name_2: &serde_json::Value,
    _line_3: f64,
    _value_4: &str,
    _previous_5: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "iniDeclarations")
}

/// ```typescript
/// callback_36_5(version): Declaration
/// ```
pub fn ini_declarations_callback_36_5(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_5")
}

/// ```typescript
/// collectIniRuntime(path: string, contents: string, name: IniFile): Declaration[]
/// ```
pub fn collect_ini_runtime(
    _path_1: &str,
    _contents_2: &str,
    _name_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "collectIniRuntime")
}
