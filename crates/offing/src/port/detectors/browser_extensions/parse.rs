//! Scaffold for `src/detectors/browser-extensions/parse.ts`.

const SOURCE: &str = "src/detectors/browser-extensions/parse.ts";

/// ```typescript
/// parseBrowserExtensions(contents: string): ExtensionManifest | undefined
/// ```
pub fn parse_browser_extensions(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseBrowserExtensions")
}

/// ```typescript
/// callback_47_5(key)
/// ```
pub fn parse_browser_extensions_callback_47_5(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_5")
}
