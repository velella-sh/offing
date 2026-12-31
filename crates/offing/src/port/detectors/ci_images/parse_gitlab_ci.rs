//! Scaffold for `src/detectors/ci-images/parse-gitlab-ci.ts`.

const SOURCE: &str = "src/detectors/ci-images/parse-gitlab-ci.ts";

/// ```typescript
/// parseGitlabCi(contents: string): GitlabCiParseResult
/// ```
pub fn parse_gitlab_ci(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseGitlabCi")
}

/// ```typescript
/// gitlabReferences(contents: string): Array<GitlabImageReference & { reason?: GitlabUnclassifiedReason }>
/// ```
pub fn gitlab_references(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "gitlabReferences")
}

/// ```typescript
/// callback_72_50(left, right)
/// ```
pub fn gitlab_references_callback_72_50(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_72_50")
}

/// ```typescript
/// collectImage(node: unknown, lineCounter: LineCounter, references: GitlabImageReference[]): void
/// ```
pub fn collect_image(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _references_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectImage")
}

/// ```typescript
/// collectPool(node: unknown, lineCounter: LineCounter, references: GitlabImageReference[]): void
/// ```
pub fn collect_pool(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _references_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectPool")
}

/// ```typescript
/// collectServices(node: unknown, lineCounter: LineCounter, references: GitlabImageReference[]): void
/// ```
pub fn collect_services(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _references_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectServices")
}

/// ```typescript
/// callback_96_59(item)
/// ```
pub fn collect_services_callback_96_59(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_59")
}

/// ```typescript
/// addReference(value: string, offset: number, lineCounter: LineCounter, references: GitlabImageReference[]): void
/// ```
pub fn add_reference(
    _value_1: &str,
    _offset_2: f64,
    _line_counter_3: &serde_json::Value,
    _references_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addReference")
}

/// ```typescript
/// classify(value: string): GitlabUnclassifiedReason | undefined
/// ```
pub fn classify(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "classify")
}
