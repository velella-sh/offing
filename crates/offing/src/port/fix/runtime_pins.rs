//! Scaffold for `src/fix/runtime-pins.ts`.

const SOURCE: &str = "src/fix/runtime-pins.ts";

/// ```typescript
/// pinFor(finding: Finding): Pin | undefined
/// ```
pub fn pin_for(_finding_1: &crate::types::Finding) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "pinFor")
}

/// ```typescript
/// versionFileValue(line: string): string | undefined
/// ```
pub fn version_file_value(_line_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "versionFileValue")
}

/// ```typescript
/// enginesValue(line: string): string | undefined
/// ```
pub fn engines_value(_line_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "enginesValue")
}

/// ```typescript
/// pinned(value: string, target: string): string | undefined
/// ```
pub fn pinned(_value_1: &str, _target_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "pinned")
}

/// ```typescript
/// rewriteVersionFile(line: string, target: string): string
/// ```
pub fn rewrite_version_file(_line_1: &str, _target_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rewriteVersionFile")
}

/// ```typescript
/// rewriteEngines(line: string, target: string): string
/// ```
pub fn rewrite_engines(_line_1: &str, _target_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rewriteEngines")
}

/// ```typescript
/// isRuntimeRule(finding: Finding, runtime: Runtime): boolean
/// ```
pub fn is_runtime_rule(
    _finding_1: &crate::types::Finding,
    _runtime_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRuntimeRule")
}

/// ```typescript
/// plan(result, refuse)
/// ```
pub fn plan(
    _result_1: &serde_json::Value,
    _refuse_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// targetFor(pin: Pin, value: string)
/// ```
pub fn plan_target_for(
    _pin_1: &serde_json::Value,
    _value_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "targetFor")
}

/// ```typescript
/// callback_125_51([a], [b])
/// ```
pub fn plan_callback_125_51(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_51")
}

/// ```typescript
/// runtimeTargets(findings: readonly Finding[], refuse: Refuse | undefined): Map<string, Targets>
/// ```
pub fn runtime_targets(
    _findings_1: &[crate::types::Finding],
    _refuse_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runtimeTargets")
}

/// ```typescript
/// runtimeTarget(result: ScanResult): TargetFor
/// ```
pub fn runtime_target(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runtimeTarget")
}

/// ```typescript
/// nextLine(runtime: Runtime, value: string)
/// ```
pub fn runtime_target_next_line(
    _runtime_1: &serde_json::Value,
    _value_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "nextLine")
}

/// ```typescript
/// select(runtime: Runtime, value: string)
/// ```
pub fn runtime_target_select(
    _runtime_1: &serde_json::Value,
    _value_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "select")
}

/// ```typescript
/// held(runtime: Runtime)
/// ```
pub fn runtime_target_held(_runtime_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "held")
}

/// ```typescript
/// scheduleLines(runtime: "node" | "python", day: string): Promise<RuntimeLine[]>
/// ```
pub fn schedule_lines(_runtime_1: &str, _day_2: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "scheduleLines")
}

/// ```typescript
/// planFile(root: string, path: string, { lines, findings }: Targets, targetFor: (pin: Pin, value: string) => Promise<string | undefined>, held: (runtime: Runtime) => string | undefined, refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_file(
    _root_1: &str,
    _path_2: &str,
    _binding_3: &serde_json::Value,
    _target_for_4: &serde_json::Value,
    _held_5: &serde_json::Value,
    _refuse_6: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planFile")
}

/// ```typescript
/// rewritePins(text: string[], lines: ReadonlyMap<number, Pin>, targetFor: (pin: Pin, value: string) => Promise<string | undefined>): Promise<Set<number>>
/// ```
pub fn rewrite_pins(
    _text_1: &[String],
    _lines_2: &serde_json::Value,
    _target_for_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewritePins")
}

/// ```typescript
/// refusalReason(line: string, pin: Pin, target: string | undefined, held?: string): string | undefined
/// ```
pub fn refusal_reason(
    _line_1: &str,
    _pin_2: &serde_json::Value,
    _target_3: Option<&str>,
    _held_4: Option<&str>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "refusalReason")
}

/// ```typescript
/// coveredNodeMajors(day: string): Promise<Set<number>>
/// ```
pub fn covered_node_majors(_day_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "coveredNodeMajors")
}

/// ```typescript
/// nextSupportedNode(covered: Set<number>, lines: readonly RuntimeLine[], value: string, day: string): string | undefined
/// ```
pub fn next_supported_node(
    _covered_1: &serde_json::Value,
    _lines_2: &[serde_json::Value],
    _value_3: &str,
    _day_4: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "nextSupportedNode")
}

/// ```typescript
/// callback_312_30(line)
/// ```
pub fn next_supported_node_callback_312_30(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_312_30")
}

/// ```typescript
/// lowestSupportedPython(day: string): Promise<string | undefined>
/// ```
pub fn lowest_supported_python(_day_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "lowestSupportedPython")
}

/// ```typescript
/// callback_318_61(line)
/// ```
pub fn lowest_supported_python_callback_318_61(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_318_61")
}

/// ```typescript
/// toolPin(name: string, runtime: Runtime): Pin
/// ```
pub fn tool_pin(
    _name_1: &str,
    _runtime_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toolPin")
}

/// ```typescript
/// value(line)
/// ```
pub fn tool_pin_value(_line_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "value")
}

/// ```typescript
/// rewrite(line, target)
/// ```
pub fn tool_pin_rewrite(
    _line_1: &serde_json::Value,
    _target_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewrite")
}

/// ```typescript
/// callback_340_9(_, prefix: string, version: string, tail: string)
/// ```
pub fn tool_pin_rewrite_callback_340_9(
    _unnamed_1: &serde_json::Value,
    _prefix_2: &str,
    _version_3: &str,
    _tail_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_340_9")
}

/// ```typescript
/// validateToolPins(path: string, before: string, lines: Map<number, Pin>): void
/// ```
pub fn validate_tool_pins(
    _path_1: &str,
    _before_2: &str,
    _lines_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "validateToolPins")
}

/// ```typescript
/// callback_350_33({ line, tool, value })
/// ```
pub fn validate_tool_pins_callback_350_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_350_33")
}

/// ```typescript
/// callback_352_38(entry)
/// ```
pub fn validate_tool_pins_callback_352_38(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_352_38")
}

/// ```typescript
/// value()
/// ```
pub fn validate_tool_pins_value() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "value")
}

/// ```typescript
/// validatePins(path: string, before: string, lines: Map<number, Pin>): void
/// ```
pub fn validate_pins(
    _path_1: &str,
    _before_2: &str,
    _lines_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "validatePins")
}

/// ```typescript
/// value(text)
/// ```
pub fn validate_pins_value(_text_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "value")
}

/// ```typescript
/// rewrite(text, target)
/// ```
pub fn validate_pins_rewrite(
    _text_1: &serde_json::Value,
    _target_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewrite")
}

/// ```typescript
/// callback_386_11(_, key: string, _value: string, end: string)
/// ```
pub fn validate_pins_rewrite_callback_386_11(
    _unnamed_1: &serde_json::Value,
    _key_2: &str,
    _value_3: &str,
    _end_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_386_11")
}

/// ```typescript
/// readEnginesNode(before: string): string | undefined
/// ```
pub fn read_engines_node(_before_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readEnginesNode")
}

/// ```typescript
/// raisesVersion(original: string, target: string): boolean
/// ```
pub fn raises_version(_original_1: &str, _target_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "raisesVersion")
}
