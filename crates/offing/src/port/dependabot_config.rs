//! Scaffold for `src/dependabot-config.ts`.

const SOURCE: &str = "src/dependabot-config.ts";

/// ```typescript
/// dependabotDirectory(path: string): string
/// ```
pub fn dependabot_directory(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "dependabotDirectory")
}

/// ```typescript
/// dependabotPackageName(purl: string): string | undefined
/// ```
pub fn dependabot_package_name(_purl_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "dependabotPackageName")
}

/// ```typescript
/// compareEntry(left: DependabotUpdateEntry, right: DependabotUpdateEntry): number
/// ```
pub fn compare_entry(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareEntry")
}

/// ```typescript
/// combineEntry(packageEcosystem: string, directory: string, entries: Map<string, { packageEcosystem: string; directory: string; patterns: Set<string> }>): Set<string>
/// ```
pub fn combine_entry(
    _package_ecosystem_1: &str,
    _directory_2: &str,
    _entries_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "combineEntry")
}

/// ```typescript
/// packageEcosystemFor(purl: string, path: string): string | undefined
/// ```
pub fn package_ecosystem_for(_purl_1: &str, _path_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "packageEcosystemFor")
}

/// ```typescript
/// buildDependabotUpdates(result: ScanResult, rules: readonly RegistryV2Rule[]): DependabotUpdateEntry[]
/// ```
pub fn build_dependabot_updates(
    _result_1: &crate::types::ScanResult,
    _rules_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "buildDependabotUpdates")
}

/// ```typescript
/// callback_111_34(rule)
/// ```
pub fn build_dependabot_updates_callback_111_34(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_34")
}

/// ```typescript
/// callback_126_10({ packageEcosystem, directory, patterns })
/// ```
pub fn build_dependabot_updates_callback_126_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_126_10")
}

/// ```typescript
/// callback_129_36(left, right)
/// ```
pub fn build_dependabot_updates_callback_126_10_callback_129_36(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_129_36")
}

/// ```typescript
/// renderDependabotConfig(entries: readonly DependabotUpdateEntry[]): string
/// ```
pub fn render_dependabot_config(_entries_1: &[serde_json::Value]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderDependabotConfig")
}

/// ```typescript
/// buildDependabotConfig(result: ScanResult, rules: readonly RegistryV2Rule[]): string
/// ```
pub fn build_dependabot_config(
    _result_1: &crate::types::ScanResult,
    _rules_2: &[serde_json::Value],
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "buildDependabotConfig")
}
