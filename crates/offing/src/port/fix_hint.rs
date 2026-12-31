//! Scaffold for `src/fix-hint.ts`.

const SOURCE: &str = "src/fix-hint.ts";

/// ```typescript
/// packageFixCommand(purl: string, replacement: string | null | undefined): string | undefined
/// ```
pub fn package_fix_command(
    _purl_1: &str,
    _replacement_2: Option<&str>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "packageFixCommand")
}

/// ```typescript
/// callback_33_34(value)
/// ```
pub fn package_fix_command_callback_33_34(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_34")
}

/// ```typescript
/// rulePurl(ruleId: string): Promise<string | undefined>
/// ```
pub fn rule_purl(_rule_id_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "rulePurl")
}

/// ```typescript
/// callback_42_38(rule)
/// ```
pub fn rule_purl_callback_42_38(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_38")
}

/// ```typescript
/// suggestedVersion({ ruleId, replacement }: Hinted, runtimes: boolean): Promise<string | undefined>
/// ```
pub fn suggested_version(
    _binding_1: &serde_json::Value,
    _runtimes_2: bool,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "suggestedVersion")
}

/// ```typescript
/// callback_47_33([prefix])
/// ```
pub fn suggested_version_callback_47_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_33")
}

/// ```typescript
/// fixHint(finding: Hinted, purl?: string, runtimes = true): Promise<FixHint>
/// ```
pub fn fix_hint(
    _finding_1: &serde_json::Value,
    _purl_2: Option<&str>,
    _runtimes_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "fixHint")
}

/// ```typescript
/// withFixHints<T extends Hinted>(findings: readonly T[], runtimes = true): Promise<(T & FixHint)[]>
/// ```
pub fn with_fix_hints(
    _findings_1: &[serde_json::Value],
    _runtimes_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "withFixHints")
}

/// ```typescript
/// callback_68_18(finding)
/// ```
pub fn with_fix_hints_callback_68_18(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_18")
}

/// ```typescript
/// fixHintLines(finding: FixHint): string[]
/// ```
pub fn fix_hint_lines(_finding_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "fixHintLines")
}
