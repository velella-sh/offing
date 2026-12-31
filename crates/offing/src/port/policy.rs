//! Scaffold for `src/policy.ts`.

const SOURCE: &str = "src/policy.ts";

/// ```typescript
/// findingsAtSeverity(findings: readonly Finding[], gate: SeverityGate): Finding[]
/// ```
pub fn findings_at_severity(
    _findings_1: &[crate::types::Finding],
    _gate_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "findingsAtSeverity")
}

/// ```typescript
/// callback_25_26(finding)
/// ```
pub fn findings_at_severity_callback_25_26(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_25_26")
}

/// ```typescript
/// supportWarning(result: ScanResult, days: number | undefined, today: string): ScanResult
/// ```
pub fn support_warning(
    _result_1: &crate::types::ScanResult,
    _days_2: Option<f64>,
    _today_3: &str,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "supportWarning")
}

/// ```typescript
/// parseLookahead(input: string): number | undefined
/// ```
pub fn parse_lookahead(_input_1: &str) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "parseLookahead")
}

/// ```typescript
/// parseFailWithin(input: string): number | undefined
/// ```
pub fn parse_fail_within(_input_1: &str) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "parseFailWithin")
}

/// ```typescript
/// lifecycleGateRules(failOnEol: boolean, failWithin?: number): PolicyRule[]
/// ```
pub fn lifecycle_gate_rules(
    _fail_on_eol_1: bool,
    _fail_within_2: Option<f64>,
) -> crate::StubResult<Vec<crate::types::PolicyRule>> {
    crate::stub(SOURCE, "lifecycleGateRules")
}

/// ```typescript
/// matchesScope(scope: PolicyScope, finding: Finding): boolean
/// ```
pub fn matches_scope(
    _scope_1: &crate::types::PolicyScope,
    _finding_2: &crate::types::Finding,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matchesScope")
}

/// ```typescript
/// matchingPolicyException(exceptions: readonly PolicyException[], detector: string, ruleId: string, path: string | undefined, today: string): PolicyException | undefined
/// ```
pub fn matching_policy_exception(
    _exceptions_1: &[crate::types::PolicyException],
    _detector_2: &str,
    _rule_id_3: &str,
    _path_4: Option<&str>,
    _today_5: &str,
) -> crate::StubResult<Option<crate::types::PolicyException>> {
    crate::stub(SOURCE, "matchingPolicyException")
}

/// ```typescript
/// callback_68_5(scope)
/// ```
pub fn matching_policy_exception_callback_68_5(
    _scope_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_5")
}

/// ```typescript
/// callback_72_23(match)
/// ```
pub fn matching_policy_exception_callback_72_23(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_23")
}

/// ```typescript
/// matchesDeadline(rule: PolicyRule, deadline: string | undefined, today: string): boolean
/// ```
pub fn matches_deadline(
    _rule_1: &crate::types::PolicyRule,
    _deadline_2: Option<&str>,
    _today_3: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matchesDeadline")
}

/// ```typescript
/// matchesRule(rule: PolicyRule, finding: Finding, today: string): boolean
/// ```
pub fn matches_rule(
    _rule_1: &crate::types::PolicyRule,
    _finding_2: &crate::types::Finding,
    _today_3: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matchesRule")
}

/// ```typescript
/// policyViolation(rule: PolicyRule, finding: Finding, exceptions: readonly PolicyException[], today: string): PolicyViolation[]
/// ```
pub fn policy_violation(
    _rule_1: &crate::types::PolicyRule,
    _finding_2: &crate::types::Finding,
    _exceptions_3: &[crate::types::PolicyException],
    _today_4: &str,
) -> crate::StubResult<Vec<crate::types::PolicyViolation>> {
    crate::stub(SOURCE, "policyViolation")
}

/// ```typescript
/// checkedViolation(rule: string, findingId: string, path: string, detector: string, ruleId: string, exceptions: readonly PolicyException[], today: string): PolicyViolation[]
/// ```
pub fn checked_violation(
    _rule_1: &str,
    _finding_id_2: &str,
    _path_3: &str,
    _detector_4: &str,
    _rule_id_5: &str,
    _exceptions_6: &[crate::types::PolicyException],
    _today_7: &str,
) -> crate::StubResult<Vec<crate::types::PolicyViolation>> {
    crate::stub(SOURCE, "checkedViolation")
}

/// ```typescript
/// predictionRuleId(runtime: string): string
/// ```
pub fn prediction_rule_id(_runtime_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "predictionRuleId")
}

/// ```typescript
/// predictionViolation(rule: PolicyRule, prediction: RuntimePrediction, exceptions: readonly PolicyException[], today: string): PolicyViolation[]
/// ```
pub fn prediction_violation(
    _rule_1: &crate::types::PolicyRule,
    _prediction_2: &serde_json::Value,
    _exceptions_3: &[crate::types::PolicyException],
    _today_4: &str,
) -> crate::StubResult<Vec<crate::types::PolicyViolation>> {
    crate::stub(SOURCE, "predictionViolation")
}

/// ```typescript
/// callback_154_5(violation)
/// ```
pub fn prediction_violation_callback_154_5(
    _violation_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_154_5")
}

/// ```typescript
/// policySuppressedFindings(findings: readonly Finding[], policy: LifecyclePolicy | undefined, today: string, extraRules: readonly PolicyRule[] = []): Finding[]
/// ```
pub fn policy_suppressed_findings(
    _findings_1: &[crate::types::Finding],
    _policy_2: Option<&crate::types::LifecyclePolicy>,
    _today_3: &str,
    _extra_rules_4: Option<&[crate::types::PolicyRule]>,
) -> crate::StubResult<Vec<crate::types::Finding>> {
    crate::stub(SOURCE, "policySuppressedFindings")
}

/// ```typescript
/// callback_168_26(finding)
/// ```
pub fn policy_suppressed_findings_callback_168_26(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_168_26")
}

/// ```typescript
/// callback_177_75(rule)
/// ```
pub fn policy_suppressed_findings_callback_168_26_callback_177_75(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_177_75")
}

/// ```typescript
/// applyPolicy(result: ScanResult, policy: LifecyclePolicy | undefined, today: string, extraRules: readonly PolicyRule[], predictions: readonly RuntimePrediction[] = []): ScanResult
/// ```
pub fn apply_policy(
    _result_1: &crate::types::ScanResult,
    _policy_2: Option<&crate::types::LifecyclePolicy>,
    _today_3: &str,
    _extra_rules_4: &[crate::types::PolicyRule],
    _predictions_5: Option<&[serde_json::Value]>,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "applyPolicy")
}

/// ```typescript
/// callback_192_36(rule)
/// ```
pub fn apply_policy_callback_192_36(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_192_36")
}

/// ```typescript
/// callback_193_32(finding)
/// ```
pub fn apply_policy_callback_192_36_callback_193_32(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_193_32")
}

/// ```typescript
/// callback_194_28(prediction)
/// ```
pub fn apply_policy_callback_192_36_callback_194_28(
    _prediction_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_194_28")
}

/// ```typescript
/// predictionSelected(prediction: RuntimePrediction, result: ScanResult, ignore: readonly string[]): boolean
/// ```
pub fn prediction_selected(
    _prediction_1: &serde_json::Value,
    _result_2: &crate::types::ScanResult,
    _ignore_3: &[String],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "predictionSelected")
}

/// ```typescript
/// matches(scope: string)
/// ```
pub fn prediction_selected_matches(_scope_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// applyRepositoryPolicy(result: ScanResult, policy: LifecyclePolicy | undefined, today: string, extraRules: readonly PolicyRule[] = [], repository?: { ignore?: readonly string[] | undefined }): Promise<ScanResult>
/// ```
pub fn apply_repository_policy(
    _result_1: &crate::types::ScanResult,
    _policy_2: Option<&crate::types::LifecyclePolicy>,
    _today_3: &str,
    _extra_rules_4: Option<&[crate::types::PolicyRule]>,
    _repository_5: Option<&serde_json::Value>,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "applyRepositoryPolicy")
}

/// ```typescript
/// callback_218_5(rule)
/// ```
pub fn apply_repository_policy_callback_218_5(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_218_5")
}

/// ```typescript
/// callback_223_83(prediction)
/// ```
pub fn apply_repository_policy_callback_223_83(
    _prediction_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_223_83")
}

/// ```typescript
/// callback_228_19(prediction)
/// ```
pub fn apply_repository_policy_callback_228_19(
    _prediction_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_228_19")
}

/// ```typescript
/// callback_233_10(a, b)
/// ```
pub fn apply_repository_policy_callback_233_10(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_233_10")
}

/// ```typescript
/// policyViolationText(violation: PolicyViolation): string
/// ```
pub fn policy_violation_text(
    _violation_1: &crate::types::PolicyViolation,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "policyViolationText")
}
