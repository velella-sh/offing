//! Scaffold for `src/fix/codemods/shared/python-ini.ts`.

const SOURCE: &str = "src/fix/codemods/shared/python-ini.ts";

/// ```typescript
/// raiseSetupCfg(line: string, original: string, supported: string): string | undefined
/// ```
pub fn raise_setup_cfg(
    _line_1: &str,
    _original_2: &str,
    _supported_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "raiseSetupCfg")
}

/// ```typescript
/// raiseTox(line: string, versions: ReadonlySet<string>, supported: string): string
/// ```
pub fn raise_tox(
    _line_1: &str,
    _versions_2: &serde_json::Value,
    _supported_3: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "raiseTox")
}

/// ```typescript
/// update(environment: string): string
/// ```
pub fn raise_tox_update(_environment_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "update")
}

/// ```typescript
/// callback_26_37(_, prefix: string, pin: string)
/// ```
pub fn raise_tox_update_callback_26_37(
    _unnamed_1: &serde_json::Value,
    _prefix_2: &str,
    _pin_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_37")
}

/// ```typescript
/// callback_28_32(key)
/// ```
pub fn raise_tox_update_callback_26_37_callback_28_32(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_28_32")
}

/// ```typescript
/// callback_29_25(key, index)
/// ```
pub fn raise_tox_update_callback_26_37_callback_29_25(
    _key_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_25")
}

/// ```typescript
/// rewritePythonIni(name: IniFile, path: string, source: string, findings: readonly Finding[], supported: string, refuse: Refuse | undefined): string
/// ```
pub fn rewrite_python_ini(
    _name_1: &serde_json::Value,
    _path_2: &str,
    _source_3: &str,
    _findings_4: &[crate::types::Finding],
    _supported_5: &str,
    _refuse_6: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rewritePythonIni")
}

/// ```typescript
/// callback_48_43(finding)
/// ```
pub fn rewrite_python_ini_callback_48_43(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_43")
}

/// ```typescript
/// callback_50_40(declaration)
/// ```
pub fn rewrite_python_ini_callback_50_40(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_40")
}

/// ```typescript
/// callback_50_88({ value })
/// ```
pub fn rewrite_python_ini_callback_50_88(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_88")
}

/// ```typescript
/// callback_56_43(entry)
/// ```
pub fn rewrite_python_ini_callback_56_43(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_43")
}

/// ```typescript
/// editLine(name: IniFile, line: string, values: string[], supported: string): string | undefined
/// ```
pub fn edit_line(
    _name_1: &serde_json::Value,
    _line_2: &str,
    _values_3: &[String],
    _supported_4: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "editLine")
}

/// ```typescript
/// callback_70_42(value)
/// ```
pub fn edit_line_callback_70_42(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_42")
}
