//! Scaffold for `src/detectors/container/parse-image.ts`.

const SOURCE: &str = "src/detectors/container/parse-image.ts";

/// ```typescript
/// isInterpolated(value: string): boolean
/// ```
pub fn is_interpolated(_value_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isInterpolated")
}

/// ```typescript
/// splitDigest(value: string): { rest: string; digest?: string } | undefined
/// ```
pub fn split_digest(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "splitDigest")
}

/// ```typescript
/// splitTag(value: string): { rest: string; tag?: string } | undefined
/// ```
pub fn split_tag(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "splitTag")
}

/// ```typescript
/// splitRepository(reference: string): { registry: string; parts: string[] } | undefined
/// ```
pub fn split_repository(_reference_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "splitRepository")
}

/// ```typescript
/// callback_54_42(part)
/// ```
pub fn split_repository_callback_54_42(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_54_42")
}

/// ```typescript
/// parseImageReference(value: string): ImageReference | undefined
/// ```
pub fn parse_image_reference(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseImageReference")
}
