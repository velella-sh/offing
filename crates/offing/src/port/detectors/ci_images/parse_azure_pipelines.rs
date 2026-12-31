//! Scaffold for `src/detectors/ci-images/parse-azure-pipelines.ts`.

const SOURCE: &str = "src/detectors/ci-images/parse-azure-pipelines.ts";

/// ```typescript
/// parseAzurePipelines(contents: string): AzurePipelinesParseResult
/// ```
pub fn parse_azure_pipelines(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseAzurePipelines")
}

/// ```typescript
/// collectJobs(node: unknown, lineCounter: LineCounter, declarations: AzureImageReference[], unclassified: AzureUnclassifiedReference[]): void
/// ```
pub fn collect_jobs(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _declarations_3: &[serde_json::Value],
    _unclassified_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectJobs")
}

/// ```typescript
/// collectPool(node: unknown, lineCounter: LineCounter, declarations: AzureImageReference[], unclassified: AzureUnclassifiedReference[]): void
/// ```
pub fn collect_pool(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _declarations_3: &[serde_json::Value],
    _unclassified_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectPool")
}

/// ```typescript
/// collectImage(node: unknown, lineCounter: LineCounter, declarations: AzureImageReference[], unclassified: AzureUnclassifiedReference[]): void
/// ```
pub fn collect_image(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _declarations_3: &[serde_json::Value],
    _unclassified_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectImage")
}

/// ```typescript
/// classify(value: string): AzureUnclassifiedReason | undefined
/// ```
pub fn classify(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "classify")
}
