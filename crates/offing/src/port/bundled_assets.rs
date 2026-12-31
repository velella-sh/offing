//! Scaffold for `src/bundled-assets.ts`.

const SOURCE: &str = "src/bundled-assets.ts";

/// ```typescript
/// readBundledText(location: string | URL): Promise<string>
/// ```
pub fn read_bundled_text(_location_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "readBundledText")
}
