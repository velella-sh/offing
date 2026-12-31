//! Scaffold for `src/detectors/ci-images/parse-yaml-ci.ts`.

const SOURCE: &str = "src/detectors/ci-images/parse-yaml-ci.ts";

/// ```typescript
/// parseWith(contents: string, collect: (root: unknown, add: Add) => void): CiParseResult
/// ```
pub fn parse_with(
    _contents_1: &str,
    _collect_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseWith")
}

/// ```typescript
/// callback_18_24(document)
/// ```
pub fn parse_with_callback_18_24(
    _document_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_18_24")
}

/// ```typescript
/// add(node, runtime)
/// ```
pub fn parse_with_add(
    _node_1: &serde_json::Value,
    _runtime_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// runtimeReference(runtime: string, version: string, line: number): CiReference
/// ```
pub fn runtime_reference(
    _runtime_1: &str,
    _version_2: &str,
    _line_3: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runtimeReference")
}

/// ```typescript
/// child(node: unknown, key: string): unknown
/// ```
pub fn child(_node_1: &serde_json::Value, _key_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "child")
}

/// ```typescript
/// entries(node: unknown): unknown[]
/// ```
pub fn entries(_node_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "entries")
}

/// ```typescript
/// callback_49_39(item)
/// ```
pub fn entries_callback_49_39(_item_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_39")
}

/// ```typescript
/// everyImage(node: unknown, add: Add): void
/// ```
pub fn every_image(
    _node_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "everyImage")
}

/// ```typescript
/// parseBitbucketPipelines(contents: string): CiParseResult
/// ```
pub fn parse_bitbucket_pipelines(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseBitbucketPipelines")
}

/// ```typescript
/// callback_63_30(root, add)
/// ```
pub fn parse_bitbucket_pipelines_callback_63_30(
    _root_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_30")
}

/// ```typescript
/// parseContainerSteps(contents: string): CiParseResult
/// ```
pub fn parse_container_steps(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseContainerSteps")
}

/// ```typescript
/// callback_73_30(root, add)
/// ```
pub fn parse_container_steps_callback_73_30(
    _root_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_30")
}

/// ```typescript
/// dockerPlugin(node: unknown, add: Add): void
/// ```
pub fn docker_plugin(
    _node_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "dockerPlugin")
}

/// ```typescript
/// buildkiteSteps(node: unknown, add: Add): void
/// ```
pub fn buildkite_steps(
    _node_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "buildkiteSteps")
}

/// ```typescript
/// parseBuildkite(contents: string): CiParseResult
/// ```
pub fn parse_buildkite(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseBuildkite")
}

/// ```typescript
/// callback_100_30(root, add)
/// ```
pub fn parse_buildkite_callback_100_30(
    _root_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_30")
}

/// ```typescript
/// parseCloudBuild(contents: string): CiParseResult
/// ```
pub fn parse_cloud_build(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseCloudBuild")
}

/// ```typescript
/// callback_107_30(root, add)
/// ```
pub fn parse_cloud_build_callback_107_30(
    _root_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_30")
}

/// ```typescript
/// travisVersions(job: unknown, add: Add): void
/// ```
pub fn travis_versions(
    _job_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "travisVersions")
}

/// ```typescript
/// parseTravis(contents: string): CiParseResult
/// ```
pub fn parse_travis(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseTravis")
}

/// ```typescript
/// callback_130_30(root, add)
/// ```
pub fn parse_travis_callback_130_30(
    _root_1: &serde_json::Value,
    _add_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_130_30")
}
