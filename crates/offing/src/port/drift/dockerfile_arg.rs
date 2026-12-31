//! Scaffold for `src/drift/dockerfile-arg.ts`.

const SOURCE: &str = "src/drift/dockerfile-arg.ts";

/// ```typescript
/// argImages(contents: string, images: readonly string[]): ArgImage[]
/// ```
pub fn arg_images(
    _contents_1: &str,
    _images_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "argImages")
}
