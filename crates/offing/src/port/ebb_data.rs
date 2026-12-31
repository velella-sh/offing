//! Scaffold for `src/ebb-data.ts`.

const SOURCE: &str = "src/ebb-data.ts";

/// ```typescript
/// configureActiveData(options: DataSourceOptions = {}): void
/// ```
pub fn configure_active_data(_options_1: Option<&serde_json::Value>) -> crate::StubResult<()> {
    crate::stub(SOURCE, "configureActiveData")
}

/// ```typescript
/// getActiveData(): Promise<ActiveData>
/// ```
pub fn get_active_data() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "getActiveData")
}

/// ```typescript
/// loadDataFile(path: string): Promise<unknown>
/// ```
pub fn load_data_file(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadDataFile")
}

/// ```typescript
/// callback_36_36(rule)
/// ```
pub fn load_data_file_callback_36_36(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_36_36")
}

/// ```typescript
/// callback_39_29(rule, index)
/// ```
pub fn load_data_file_callback_39_29(
    _rule_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_29")
}

/// ```typescript
/// getDataStatus(now?: Date)
/// ```
pub fn get_data_status(_now_1: Option<&serde_json::Value>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "getDataStatus")
}

/// ```typescript
/// bundledRules(): Promise<RegistryV2Rule[]>
/// ```
pub fn bundled_rules() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "bundledRules")
}

/// ```typescript
/// callback_54_7(name)
/// ```
pub fn bundled_rules_callback_54_7(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_7")
}

/// ```typescript
/// callback_56_10(rules)
/// ```
pub fn bundled_rules_callback_56_10(
    _rules_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_10")
}

/// ```typescript
/// lookupProduct(name: string, version?: string)
/// ```
pub fn lookup_product(
    _name_1: &str,
    _version_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lookupProduct")
}
