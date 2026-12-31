//! Scaffold for `src/pull-request-limits.ts`.

const SOURCE: &str = "src/pull-request-limits.ts";

/// ```typescript
/// clock(window: PullRequestWindow, now: Date): { day: string; time: string }
/// ```
pub fn clock(
    _window_1: &serde_json::Value,
    _now_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "clock")
}

/// ```typescript
/// part(type: Intl.DateTimeFormatPartTypes)
/// ```
pub fn clock_part(_ts_type_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "part")
}

/// ```typescript
/// callback_35_67(item)
/// ```
pub fn clock_part_callback_35_67(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_67")
}

/// ```typescript
/// windowRefusal(window: PullRequestWindow | undefined, now: Date): string | undefined
/// ```
pub fn window_refusal(
    _window_1: Option<&serde_json::Value>,
    _now_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "windowRefusal")
}

/// ```typescript
/// callback_44_36(allowed)
/// ```
pub fn window_refusal_callback_44_36(
    _allowed_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_44_36")
}

/// ```typescript
/// isObject(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_object(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isObject")
}

/// ```typescript
/// isWeekDay(value: unknown): value is WeekDay
/// ```
pub fn is_week_day(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isWeekDay")
}

/// ```typescript
/// callback_55_24(day)
/// ```
pub fn is_week_day_callback_55_24(
    _day_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_24")
}

/// ```typescript
/// ownBranch(pull: unknown, repository: string): string | undefined
/// ```
pub fn own_branch(
    _pull_1: &serde_json::Value,
    _repository_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "ownBranch")
}

/// ```typescript
/// openOffingBranches(repository: string, list: (path: string) => Promise<unknown>): Promise<string[]>
/// ```
pub fn open_offing_branches(
    _repository_1: &str,
    _list_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "openOffingBranches")
}

/// ```typescript
/// callback_74_32(pull: unknown)
/// ```
pub fn open_offing_branches_callback_74_32(
    _pull_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_32")
}

/// ```typescript
/// callback_74_87(ref)
/// ```
pub fn open_offing_branches_callback_74_87(
    _ts_ref_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_87")
}

/// ```typescript
/// openingRefusal(limits: PullRequestLimits | undefined, repository: string, list: (path: string) => Promise<unknown>, now = new Date()): Promise<string | undefined>
/// ```
pub fn opening_refusal(
    _limits_1: Option<&serde_json::Value>,
    _repository_2: &str,
    _list_3: &serde_json::Value,
    _now_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "openingRefusal")
}

/// ```typescript
/// object(value: unknown, keys: readonly string[], at: string, invalid: Invalid): Record<string, unknown>
/// ```
pub fn object(
    _value_1: &serde_json::Value,
    _keys_2: &[String],
    _at_3: &str,
    _invalid_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "object")
}

/// ```typescript
/// callback_99_43(key)
/// ```
pub fn object_callback_99_43(_key_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_43")
}

/// ```typescript
/// time(value: unknown, pattern: RegExp, at: string, invalid: Invalid): string | undefined
/// ```
pub fn time(
    _value_1: &serde_json::Value,
    _pattern_2: &serde_json::Value,
    _at_3: &str,
    _invalid_4: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "time")
}

/// ```typescript
/// days(value: unknown, invalid: Invalid): WeekDay[] | undefined
/// ```
pub fn days(
    _value_1: &serde_json::Value,
    _invalid_2: &serde_json::Value,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "days")
}

/// ```typescript
/// knownZone(zone: string): boolean
/// ```
pub fn known_zone(_zone_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "knownZone")
}

/// ```typescript
/// timezone(value: unknown, invalid: Invalid): string | undefined
/// ```
pub fn timezone(
    _value_1: &serde_json::Value,
    _invalid_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "timezone")
}

/// ```typescript
/// window(value: unknown, invalid: Invalid): PullRequestWindow
/// ```
pub fn window(
    _value_1: &serde_json::Value,
    _invalid_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "window")
}

/// ```typescript
/// callback_139_59([, item])
/// ```
pub fn window_callback_139_59(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_139_59")
}

/// ```typescript
/// parsePullRequestLimits(value: unknown, invalid: Invalid): PullRequestLimits
/// ```
pub fn parse_pull_request_limits(
    _value_1: &serde_json::Value,
    _invalid_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parsePullRequestLimits")
}

/// ```typescript
/// cap(value: unknown, invalid: Invalid): number
/// ```
pub fn cap(_value_1: &serde_json::Value, _invalid_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "cap")
}

/// ```typescript
/// grouping(value: unknown, invalid: Invalid): "all" | "ecosystem"
/// ```
pub fn grouping(
    _value_1: &serde_json::Value,
    _invalid_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "grouping")
}
