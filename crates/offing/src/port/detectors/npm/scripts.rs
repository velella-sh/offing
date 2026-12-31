//! Scaffold for `src/detectors/npm/scripts.ts`.

const SOURCE: &str = "src/detectors/npm/scripts.ts";

/// ```typescript
/// specifierFinding({ rule, range }: MatchedPackageRule, specifier: ImportSpecifier, file: SourceFile, excerpt: string): DetectorFinding
/// ```
pub fn specifier_finding(
    _binding_1: &serde_json::Value,
    _specifier_2: &serde_json::Value,
    _file_3: &serde_json::Value,
    _excerpt_4: &str,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "specifierFinding")
}

/// ```typescript
/// findingsFor(specifier: ImportSpecifier, rules: PackageRules, file: SourceFile, excerpt: string)
/// ```
pub fn findings_for(
    _specifier_1: &serde_json::Value,
    _rules_2: &serde_json::Value,
    _file_3: &serde_json::Value,
    _excerpt_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "findingsFor")
}

/// ```typescript
/// callback_60_48(match)
/// ```
pub fn findings_for_callback_60_48(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_48")
}

/// ```typescript
/// scanScripts(root: string): Promise<DetectorAnalysis & { findings: DetectorFinding[] }>
/// ```
pub fn scan_scripts(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scanScripts")
}

/// ```typescript
/// include(language)
/// ```
pub fn scan_scripts_include(
    _language_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}

/// ```typescript
/// callback_73_68()
/// ```
pub fn scan_scripts_callback_73_68() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_68")
}

/// ```typescript
/// unknown(component: string, reference: string, line: number, reason: string)
/// ```
pub fn scan_scripts_unknown(
    _component_1: &str,
    _reference_2: &str,
    _line_3: f64,
    _reason_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unknown")
}
