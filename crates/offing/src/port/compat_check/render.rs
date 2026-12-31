//! Scaffold for `src/compat-check/render.ts`.

const SOURCE: &str = "src/compat-check/render.ts";

/// ```typescript
/// side({ purl, version, location }: Incompatibility["subject"]): string
/// ```
pub fn side(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "side")
}

/// ```typescript
/// incompatibilityTextLines(entries: readonly Incompatibility[] | undefined): string[]
/// ```
pub fn incompatibility_text_lines(
    _entries_1: Option<&[crate::types::Incompatibility]>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "incompatibilityTextLines")
}

/// ```typescript
/// callback_18_24(entry)
/// ```
pub fn incompatibility_text_lines_callback_18_24(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_18_24")
}

/// ```typescript
/// incompatibilityHtml(entries: readonly Incompatibility[] | undefined, escape: (value: string) => string): string[]
/// ```
pub fn incompatibility_html(
    _entries_1: Option<&[crate::types::Incompatibility]>,
    _escape_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "incompatibilityHtml")
}

/// ```typescript
/// callback_31_29(entry)
/// ```
pub fn incompatibility_html_callback_31_29(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_29")
}
