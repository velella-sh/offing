//! Scaffold for `src/detectors/browser-extensions.ts`.

const SOURCE: &str = "src/detectors/browser-extensions.ts";

/// ```typescript
/// target(rule: RegistryV2Rule): [string, string]
/// ```
pub fn target(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "target")
}

/// ```typescript
/// manifestFindings(rules: readonly RegistryV2Rule[], path: string, manifest: ExtensionManifest)
/// ```
pub fn manifest_findings(
    _rules_1: &[serde_json::Value],
    _path_2: &str,
    _manifest_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "manifestFindings")
}

/// ```typescript
/// callback_30_35(rule)
/// ```
pub fn manifest_findings_callback_30_35(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_30_35")
}

/// ```typescript
/// callback_32_13(rule)
/// ```
pub fn manifest_findings_callback_32_13(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_13")
}

/// ```typescript
/// callback_33_10(rule)
/// ```
pub fn manifest_findings_callback_33_10(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_10")
}

/// ```typescript
/// callback_44_42(rule)
/// ```
pub fn manifest_findings_callback_44_42(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_42")
}

/// ```typescript
/// callback_47_23(item)
/// ```
pub fn manifest_findings_callback_47_23(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_23")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// include(language)
/// ```
pub fn scan_include(_language_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}

/// ```typescript
/// callback_59_7(file)
/// ```
pub fn scan_callback_59_7(_file_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_7")
}

/// ```typescript
/// callback_63_103(rule)
/// ```
pub fn scan_callback_63_103(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_103")
}

pub mod parse;
