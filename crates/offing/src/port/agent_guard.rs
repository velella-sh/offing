//! Scaffold for `src/agent-guard.ts`.

const SOURCE: &str = "src/agent-guard.ts";

/// ```typescript
/// meetsGuardThreshold(severity: Severity | undefined, gate: AgentGuardGate): boolean
/// ```
pub fn meets_guard_threshold(
    _severity_1: Option<&crate::types::Severity>,
    _gate_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "meetsGuardThreshold")
}

/// ```typescript
/// reply(decision: AgentGuardResponse["decision"], reason: string): AgentGuardResponse
/// ```
pub fn reply(
    _decision_1: &serde_json::Value,
    _reason_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reply")
}

/// ```typescript
/// wireText(text: string, max: number): string
/// ```
pub fn wire_text(_text_1: &str, _max_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "wireText")
}

/// ```typescript
/// callback_38_34(char)
/// ```
pub fn wire_text_callback_38_34(
    _char_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_38_34")
}

/// ```typescript
/// describeFinding(finding: FixHint & {
///     title: string;
///     severity: Severity;
///     replacement?: string | null;
///     sources: readonly { url: string }[];
///   }, gate: AgentGuardGate): AgentGuardResponse
/// ```
pub fn describe_finding(
    _finding_1: &serde_json::Value,
    _gate_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "describeFinding")
}

/// ```typescript
/// callback_60_5(entry)
/// ```
pub fn describe_finding_callback_60_5(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_5")
}

/// ```typescript
/// assessGuardDependency(input: CheckDependencyInput, gate: AgentGuardGate = "high")
/// ```
pub fn assess_guard_dependency(
    _input_1: &serde_json::Value,
    _gate_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "assessGuardDependency")
}

/// ```typescript
/// mostSevere(findings: readonly SnippetFinding[]): SnippetFinding | undefined
/// ```
pub fn most_severe(
    _findings_1: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "mostSevere")
}

/// ```typescript
/// callback_96_54(highest, finding)
/// ```
pub fn most_severe_callback_96_54(
    _highest_1: &serde_json::Value,
    _finding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_54")
}

/// ```typescript
/// assessGuardSnippet(input: SnippetInput, gate: AgentGuardGate = "high")
/// ```
pub fn assess_guard_snippet(
    _input_1: &serde_json::Value,
    _gate_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "assessGuardSnippet")
}

/// ```typescript
/// checkAgentGuard(request: AgentGuardRequest): Promise<AgentGuardResponse>
/// ```
pub fn check_agent_guard(_request_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkAgentGuard")
}
