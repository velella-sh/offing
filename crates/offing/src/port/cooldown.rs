//! Scaffold for `src/cooldown.ts`.

const SOURCE: &str = "src/cooldown.ts";

/// ```typescript
/// cooldownDays(root: string): Promise<number>
/// ```
pub fn cooldown_days(_root_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "cooldownDays")
}

/// ```typescript
/// cooldownReason(label: string, released: string | undefined, day: string, days: number): string | undefined
/// ```
pub fn cooldown_reason(
    _label_1: &str,
    _released_2: Option<&str>,
    _day_3: &str,
    _days_4: f64,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "cooldownReason")
}

/// ```typescript
/// lineReleaseDate(runtime: string, version: string, day: string): Promise<string | undefined>
/// ```
pub fn line_release_date(
    _runtime_1: &str,
    _version_2: &str,
    _day_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "lineReleaseDate")
}

/// ```typescript
/// callback_32_55(entry)
/// ```
pub fn line_release_date_callback_32_55(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_55")
}

/// ```typescript
/// undatedReason(root: string, label: string): Promise<string | undefined>
/// ```
pub fn undated_reason(_root_1: &str, _label_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "undatedReason")
}

/// ```typescript
/// unpickedReason(root: string, label: string): Promise<string | undefined>
/// ```
pub fn unpicked_reason(_root_1: &str, _label_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "unpickedReason")
}

/// ```typescript
/// cooldownNote(days: number, day: string): string
/// ```
pub fn cooldown_note(_days_1: f64, _day_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "cooldownNote")
}
