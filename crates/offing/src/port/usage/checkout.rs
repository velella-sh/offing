//! Scaffold for `src/usage/checkout.ts`.

const SOURCE: &str = "src/usage/checkout.ts";

/// ```typescript
/// checkoutSourceIgnored(path: string): boolean
/// ```
pub fn checkout_source_ignored(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "checkoutSourceIgnored")
}

/// ```typescript
/// callback_5_31(segment)
/// ```
pub fn checkout_source_ignored_callback_5_31(
    _segment_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_5_31")
}
