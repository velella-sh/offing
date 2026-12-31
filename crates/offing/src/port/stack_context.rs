//! Scaffold for `src/stack-context.ts`.

const SOURCE: &str = "src/stack-context.ts";

/// ```typescript
/// order(a: string, b: string)
/// ```
pub fn order(_a_1: &str, _b_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "order")
}

/// ```typescript
/// rank(a: Ranked, b: Ranked): number
/// ```
pub fn rank(_a_1: &serde_json::Value, _b_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "rank")
}

/// ```typescript
/// boundedReleaseVersion(range: string): string | undefined
/// ```
pub fn bounded_release_version(_range_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "boundedReleaseVersion")
}

/// ```typescript
/// releaseLine(rule: RegistryV2Rule, today: string): SupportedLine | undefined
/// ```
pub fn release_line(
    _rule_1: &serde_json::Value,
    _today_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "releaseLine")
}

/// ```typescript
/// supportedLines(rules: readonly RegistryV2Rule[], today: string): SupportedLine[]
/// ```
pub fn supported_lines(
    _rules_1: &[serde_json::Value],
    _today_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "supportedLines")
}

/// ```typescript
/// callback_99_14(rule)
/// ```
pub fn supported_lines_callback_99_14(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_14")
}

/// ```typescript
/// callback_103_9(other)
/// ```
pub fn supported_lines_callback_99_14_callback_103_9(
    _other_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_103_9")
}

/// ```typescript
/// callback_111_11(a, b)
/// ```
pub fn supported_lines_callback_111_11(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_11")
}

/// ```typescript
/// runtimeEntry(pin: RuntimePin, rules: readonly RegistryV2Rule[], today: string): Ranked
/// ```
pub fn runtime_entry(
    _pin_1: &serde_json::Value,
    _rules_2: &[serde_json::Value],
    _today_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runtimeEntry")
}

/// ```typescript
/// callback_116_28(rule)
/// ```
pub fn runtime_entry_callback_116_28(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_116_28")
}

/// ```typescript
/// callback_118_13(rule)
/// ```
pub fn runtime_entry_callback_118_13(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_13")
}

/// ```typescript
/// callback_119_11(a, b)
/// ```
pub fn runtime_entry_callback_119_11(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_119_11")
}

/// ```typescript
/// stackApiContracts(rules: readonly RegistryV2Rule[], pins: readonly RuntimePin[], asOf: string): SourceUsageContract[]
/// ```
pub fn stack_api_contracts(
    _rules_1: &[serde_json::Value],
    _pins_2: &[serde_json::Value],
    _as_of_3: &str,
) -> crate::StubResult<Vec<crate::types::SourceUsageContract>> {
    crate::stub(SOURCE, "stackApiContracts")
}

/// ```typescript
/// callback_141_24(rule)
/// ```
pub fn stack_api_contracts_callback_141_24(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_141_24")
}

/// ```typescript
/// callback_143_41({ kind })
/// ```
pub fn stack_api_contracts_callback_141_24_callback_143_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_143_41")
}

/// ```typescript
/// callback_147_7({ runtime: actual, value, ambiguous })
/// ```
pub fn stack_api_contracts_callback_141_24_callback_147_7(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_147_7")
}

/// ```typescript
/// avoidEntries(findings: ScanResult["findings"], rules: readonly RegistryV2Rule[], apiIds: ReadonlySet<string>): Ranked[]
/// ```
pub fn avoid_entries(
    _findings_1: &serde_json::Value,
    _rules_2: &[serde_json::Value],
    _api_ids_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "avoidEntries")
}

/// ```typescript
/// callback_162_34(rule)
/// ```
pub fn avoid_entries_callback_162_34(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_34")
}

/// ```typescript
/// callback_163_45({ ruleId })
/// ```
pub fn avoid_entries_callback_163_45(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_163_45")
}

/// ```typescript
/// callback_164_32(id)
/// ```
pub fn avoid_entries_callback_164_32(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_164_32")
}

/// ```typescript
/// callback_168_51(prefix)
/// ```
pub fn avoid_entries_callback_164_32_callback_168_51(
    _prefix_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_168_51")
}

/// ```typescript
/// addWithinBudget(context: StackContext, entry: Component | Avoid): boolean
/// ```
pub fn add_within_budget(
    _context_1: &serde_json::Value,
    _entry_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "addWithinBudget")
}

/// ```typescript
/// buildStackContext(scan: Pick<ScanResult, "scannedAt" | "data" | "findings">, rules: readonly RegistryV2Rule[], pins: readonly RuntimePin[], apiIds: ReadonlySet<string> = new Set()): StackContext
/// ```
pub fn build_stack_context(
    _scan_1: &serde_json::Value,
    _rules_2: &[serde_json::Value],
    _pins_3: &[serde_json::Value],
    _api_ids_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildStackContext")
}

/// ```typescript
/// callback_205_33(rule)
/// ```
pub fn build_stack_context_callback_205_33(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_205_33")
}

/// ```typescript
/// callback_208_15(pin)
/// ```
pub fn build_stack_context_callback_208_15(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_208_15")
}

/// ```typescript
/// callback_209_12(pin)
/// ```
pub fn build_stack_context_callback_209_12(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_12")
}

/// ```typescript
/// callback_212_37(item)
/// ```
pub fn build_stack_context_callback_212_37(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_212_37")
}

/// ```typescript
/// callback_218_7({ entry })
/// ```
pub fn build_stack_context_callback_218_7(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_218_7")
}

/// ```typescript
/// attachStackPredictions(context: StackContext, predict: (runtime: string, version: string) => ForecastPrediction | undefined): StackContext
/// ```
pub fn attach_stack_predictions(
    _context_1: &serde_json::Value,
    _predict_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "attachStackPredictions")
}

/// ```typescript
/// stackComponentSummary({ component, inUse, endOfLife, predicted }: Component): string
/// ```
pub fn stack_component_summary(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stackComponentSummary")
}

/// ```typescript
/// stackSummary(context: StackContext): string
/// ```
pub fn stack_summary(_context_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "stackSummary")
}
