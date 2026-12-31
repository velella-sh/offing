//! Scaffold for `src/check-dependency.ts`.

const SOURCE: &str = "src/check-dependency.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn check_dependency_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_35_49(severity, index)
/// ```
pub fn callback_35_49(
    _severity_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_49")
}

/// ```typescript
/// toFinding(rule: RegistryV2Rule, match?: CheckMatch): DependencyFinding
/// ```
pub fn to_finding(
    _rule_1: &serde_json::Value,
    _ts_match_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toFinding")
}

/// ```typescript
/// bySeverity(left: DependencyFinding, right: DependencyFinding): number
/// ```
pub fn by_severity(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "bySeverity")
}

/// ```typescript
/// summarize(status: CheckStatus, purl: string, version: string | undefined, findings: DependencyFinding[]): string
/// ```
pub fn summarize(
    _status_1: &serde_json::Value,
    _purl_2: &str,
    _version_3: Option<&str>,
    _findings_4: &[serde_json::Value],
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "summarize")
}

/// ```typescript
/// callback_75_159(finding)
/// ```
pub fn summarize_callback_75_159(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_159")
}

/// ```typescript
/// createDependencyChecker(rules: readonly RegistryV2Rule[]): DependencyChecker
/// ```
pub fn create_dependency_checker(
    _rules_1: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createDependencyChecker")
}

/// ```typescript
/// callback_92_33({ event })
/// ```
pub fn create_dependency_checker_callback_92_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_33")
}

/// ```typescript
/// check({ purl, version })
/// ```
pub fn create_dependency_checker_check(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "check")
}

/// ```typescript
/// reportCheck(ebb: EbbInstance, purl: string, version: string | undefined): DependencyCheck
/// ```
pub fn report_check(
    _ebb_1: &serde_json::Value,
    _purl_2: &str,
    _version_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reportCheck")
}

/// ```typescript
/// callback_106_46(match)
/// ```
pub fn report_check_callback_106_46(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_46")
}

/// ```typescript
/// callback_112_19({ id })
/// ```
pub fn report_check_callback_112_19(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_112_19")
}

/// ```typescript
/// callback_113_16(rule)
/// ```
pub fn report_check_callback_113_16(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_16")
}

/// ```typescript
/// evaluate(ebb: EbbInstance, purl: string, version: string | undefined): ReturnType<EbbInstance["check"]>
/// ```
pub fn evaluate(
    _ebb_1: &serde_json::Value,
    _purl_2: &str,
    _version_3: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluate")
}

/// ```typescript
/// reportStatus(ebb: EbbInstance, purl: string, status: ReturnType<EbbInstance["check"]>["status"]): CheckStatus
/// ```
pub fn report_status(
    _ebb_1: &serde_json::Value,
    _purl_2: &str,
    _status_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reportStatus")
}

/// ```typescript
/// parseCheckPurl(purl: string): ReturnType<typeof parsePurl>
/// ```
pub fn parse_check_purl(_purl_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseCheckPurl")
}

/// ```typescript
/// systemToolRules(): Promise<RegistryV2Rule[]>
/// ```
pub fn system_tool_rules() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "systemToolRules")
}

/// ```typescript
/// checkDependency(input: CheckDependencyInput | string): Promise<DependencyCheck>
/// ```
pub fn check_dependency(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkDependency")
}
