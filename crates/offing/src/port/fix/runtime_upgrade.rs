//! Scaffold for `src/fix/runtime-upgrade.ts`.

const SOURCE: &str = "src/fix/runtime-upgrade.ts";

/// ```typescript
/// isUpgradeRuntime(value: string): value is UpgradeRuntime
/// ```
pub fn is_upgrade_runtime(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isUpgradeRuntime")
}

/// ```typescript
/// goFloor(day: string): Promise<string | undefined>
/// ```
pub fn go_floor(_day_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "goFloor")
}

/// ```typescript
/// callback_52_91(rule)
/// ```
pub fn go_floor_callback_52_91(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_91")
}

/// ```typescript
/// upgradeTarget(runtime: UpgradeRuntime, day: string, highest: string | undefined, cooldown = 0): Promise<string | undefined>
/// ```
pub fn upgrade_target(
    _runtime_1: &serde_json::Value,
    _day_2: &str,
    _highest_3: Option<&str>,
    _cooldown_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "upgradeTarget")
}

/// ```typescript
/// callback_74_13(line)
/// ```
pub fn upgrade_target_callback_74_13(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_13")
}

/// ```typescript
/// callback_75_13(line)
/// ```
pub fn upgrade_target_callback_75_13(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_13")
}

/// ```typescript
/// callback_76_13(line)
/// ```
pub fn upgrade_target_callback_76_13(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_13")
}

/// ```typescript
/// callback_77_11(a, b)
/// ```
pub fn upgrade_target_callback_77_11(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_11")
}

/// ```typescript
/// callback_79_22(line)
/// ```
pub fn upgrade_target_callback_79_22(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_22")
}

/// ```typescript
/// isAlternative(pin: RuntimePin, pins: readonly RuntimePin[]): boolean
/// ```
pub fn is_alternative(
    _pin_1: &serde_json::Value,
    _pins_2: &[serde_json::Value],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isAlternative")
}

/// ```typescript
/// callback_86_44(other)
/// ```
pub fn is_alternative_callback_86_44(
    _other_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_44")
}

/// ```typescript
/// respell(pin: RuntimePin, target: string, pins: readonly RuntimePin[]): string | undefined
/// ```
pub fn respell(
    _pin_1: &serde_json::Value,
    _target_2: &str,
    _pins_3: &[serde_json::Value],
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "respell")
}

/// ```typescript
/// callback_101_7(other)
/// ```
pub fn respell_callback_101_7(
    _other_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_7")
}

/// ```typescript
/// replaceValue(line: string, value: string, next: string): string | undefined
/// ```
pub fn replace_value(
    _line_1: &str,
    _value_2: &str,
    _next_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "replaceValue")
}

/// ```typescript
/// callback_118_53()
/// ```
pub fn replace_value_callback_118_53() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_118_53")
}

/// ```typescript
/// unquoted(value: string): string
/// ```
pub fn unquoted(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "unquoted")
}

/// ```typescript
/// collapse(lines: string[], group: readonly number[], removed: Set<number>): void
/// ```
pub fn collapse(
    _lines_1: &[String],
    _group_2: &[f64],
    _removed_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collapse")
}

/// ```typescript
/// callback_129_51(_, list: string)
/// ```
pub fn collapse_callback_129_51(
    _unnamed_1: &serde_json::Value,
    _list_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_129_51")
}

/// ```typescript
/// callback_130_53(item)
/// ```
pub fn collapse_callback_129_51_callback_130_53(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_130_53")
}

/// ```typescript
/// fileDiff(path: string, before: string, after: string): string
/// ```
pub fn file_diff(_path_1: &str, _before_2: &str, _after_3: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "fileDiff")
}

/// ```typescript
/// callback_152_16(line)
/// ```
pub fn file_diff_callback_152_16(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_152_16")
}

/// ```typescript
/// callback_154_17(line)
/// ```
pub fn file_diff_callback_154_17(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_154_17")
}

/// ```typescript
/// keeps(pin: RuntimePin, target: string, alternative: boolean): boolean
/// ```
pub fn keeps(
    _pin_1: &serde_json::Value,
    _target_2: &str,
    _alternative_3: bool,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "keeps")
}

/// ```typescript
/// movedLine(line: string, pin: RuntimePin, target: string, pins: readonly RuntimePin[]): { line: string } | { reason: string }
/// ```
pub fn moved_line(
    _line_1: &str,
    _pin_2: &serde_json::Value,
    _target_3: &str,
    _pins_4: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "movedLine")
}

/// ```typescript
/// rewriteFile(contents: string, pins: readonly RuntimePin[], target: string, refuse: (pin: RuntimePin, reason: string) => void): string
/// ```
pub fn rewrite_file(
    _contents_1: &str,
    _pins_2: &[serde_json::Value],
    _target_3: &str,
    _refuse_4: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rewriteFile")
}

/// ```typescript
/// callback_206_23(_, index)
/// ```
pub fn rewrite_file_callback_206_23(
    _unnamed_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_206_23")
}

/// ```typescript
/// cooldownStory(runtime: UpgradeRuntime, day: string, highest: string | undefined, target: string | undefined, cooldown: number): Promise<string>
/// ```
pub fn cooldown_story(
    _runtime_1: &serde_json::Value,
    _day_2: &str,
    _highest_3: Option<&str>,
    _target_4: Option<&str>,
    _cooldown_5: f64,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "cooldownStory")
}

/// ```typescript
/// callback_219_29(line)
/// ```
pub fn cooldown_story_callback_219_29(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_219_29")
}

/// ```typescript
/// callback_221_13(line)
/// ```
pub fn cooldown_story_callback_221_13(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_221_13")
}

/// ```typescript
/// callback_222_13(line)
/// ```
pub fn cooldown_story_callback_222_13(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_222_13")
}

/// ```typescript
/// callback_223_14(line)
/// ```
pub fn cooldown_story_callback_223_14(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_223_14")
}

/// ```typescript
/// planRuntimeUpgrade(root: string, runtime: UpgradeRuntime, day: string): Promise<RuntimeUpgrade>
/// ```
pub fn plan_runtime_upgrade(
    _root_1: &str,
    _runtime_2: &serde_json::Value,
    _day_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planRuntimeUpgrade")
}

/// ```typescript
/// callback_234_13(pin)
/// ```
pub fn plan_runtime_upgrade_callback_234_13(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_234_13")
}

/// ```typescript
/// callback_235_14(pin)
/// ```
pub fn plan_runtime_upgrade_callback_235_14(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_235_14")
}

/// ```typescript
/// refuse(pin: RuntimePin, reason: string): void
/// ```
pub fn plan_runtime_upgrade_refuse(
    _pin_1: &serde_json::Value,
    _reason_2: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "refuse")
}

/// ```typescript
/// callback_264_29({ path, before, after })
/// ```
pub fn plan_runtime_upgrade_callback_264_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_264_29")
}

/// ```typescript
/// moveRuntimePins(root: string, pins: readonly RuntimePin[], target: string, refuse: (pin: RuntimePin, reason: string) => void): Promise<{ path: string; before: string; after: string }[]>
/// ```
pub fn move_runtime_pins(
    _root_1: &str,
    _pins_2: &[serde_json::Value],
    _target_3: &str,
    _refuse_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "moveRuntimePins")
}

/// ```typescript
/// callback_278_44(other)
/// ```
pub fn move_runtime_pins_callback_278_44(
    _other_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_278_44")
}

/// ```typescript
/// callback_284_43(pin)
/// ```
pub fn move_runtime_pins_callback_284_43(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_284_43")
}

/// ```typescript
/// callback_286_29(pin)
/// ```
pub fn move_runtime_pins_callback_286_29(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_286_29")
}
