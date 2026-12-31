//! Scaffold for `src/upgrade/support-components.ts`.

const SOURCE: &str = "src/upgrade/support-components.ts";

/// ```typescript
/// componentScheme(component: SupportOptimizerComponent, type: string, rows: readonly ActiveRow[] | undefined): string
/// ```
pub fn component_scheme(
    _component_1: &serde_json::Value,
    _ts_type_2: &str,
    _rows_3: Option<&[serde_json::Value]>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "componentScheme")
}

/// ```typescript
/// isText(value: unknown): boolean
/// ```
pub fn is_text(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isText")
}

/// ```typescript
/// isTextList(value: unknown): boolean
/// ```
pub fn is_text_list(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTextList")
}

/// ```typescript
/// requireShape(component: SupportOptimizerComponent): void
/// ```
pub fn require_shape(_component_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "requireShape")
}

/// ```typescript
/// requireWindows(component: SupportOptimizerComponent, purl: string): void
/// ```
pub fn require_windows(_component_1: &serde_json::Value, _purl_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "requireWindows")
}

/// ```typescript
/// constraintOf(component: SupportOptimizerComponent, purl: string): VersRange | undefined
/// ```
pub fn constraint_of(
    _component_1: &serde_json::Value,
    _purl_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "constraintOf")
}

/// ```typescript
/// withinConstraint(range: VersRange, text: string, version: string, reject: Reject): boolean
/// ```
pub fn within_constraint(
    _range_1: &serde_json::Value,
    _text_2: &str,
    _version_3: &str,
    _reject_4: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "withinConstraint")
}

/// ```typescript
/// selectVersions(component: SupportOptimizerComponent, purl: string, versions: readonly string[], range: VersRange | undefined, reject: Reject): string[]
/// ```
pub fn select_versions(
    _component_1: &serde_json::Value,
    _purl_2: &str,
    _versions_3: &[String],
    _range_4: Option<&serde_json::Value>,
    _reject_5: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "selectVersions")
}

/// ```typescript
/// callback_132_26(version)
/// ```
pub fn select_versions_callback_132_26(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_132_26")
}

/// ```typescript
/// schemeAccepts(version: string, scheme: string, reject: Reject): boolean
/// ```
pub fn scheme_accepts(
    _version_1: &str,
    _scheme_2: &str,
    _reject_3: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "schemeAccepts")
}

/// ```typescript
/// candidatesFor(context: ComponentContext, component: SupportOptimizerComponent, purl: string, type: string, versions: readonly string[]): Candidate[]
/// ```
pub fn candidates_for(
    _context_1: &serde_json::Value,
    _component_2: &serde_json::Value,
    _purl_3: &str,
    _ts_type_4: &str,
    _versions_5: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "candidatesFor")
}

/// ```typescript
/// reject(version, reason, detail)
/// ```
pub fn candidates_for_reject(
    _version_1: &serde_json::Value,
    _reason_2: &serde_json::Value,
    _detail_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "reject")
}

/// ```typescript
/// callback_168_13(version)
/// ```
pub fn candidates_for_callback_168_13(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_168_13")
}

/// ```typescript
/// callback_169_10(version)
/// ```
pub fn candidates_for_callback_169_10(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_169_10")
}

/// ```typescript
/// callback_170_13(candidate): candidate is Candidate
/// ```
pub fn candidates_for_callback_170_13(_candidate_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_170_13")
}

/// ```typescript
/// buildComponents(list: readonly SupportOptimizerComponent[], context: ComponentContext): Components
/// ```
pub fn build_components(
    _list_1: &[serde_json::Value],
    _context_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildComponents")
}
