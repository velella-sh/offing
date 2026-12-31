//! Scaffold for `src/sbom/enrich.ts`.

const SOURCE: &str = "src/sbom/enrich.ts";

/// ```typescript
/// enrichSbomFile(path: string, enrich: typeof enrichSbom = enrichSbom): Promise<ReturnType<typeof enrichSbom>["document"]>
/// ```
pub fn enrich_sbom_file(
    _path_1: &str,
    _enrich_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "enrichSbomFile")
}
