//! Scaffold for `src/detectors/ci-images/parse-circleci.ts`.

const SOURCE: &str = "src/detectors/ci-images/parse-circleci.ts";

/// ```typescript
/// parseCircleci(contents: string): CircleciParseResult
/// ```
pub fn parse_circleci(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseCircleci")
}

/// ```typescript
/// collectOrbs(node: unknown, lineCounter: LineCounter, unclassified: CircleciUnclassifiedReference[]): void
/// ```
pub fn collect_orbs(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _unclassified_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectOrbs")
}

/// ```typescript
/// collectExecutors(node: unknown, lineCounter: LineCounter, declarations: CircleciImageReference[], unclassified: CircleciUnclassifiedReference[]): void
/// ```
pub fn collect_executors(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _declarations_3: &[serde_json::Value],
    _unclassified_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectExecutors")
}

/// ```typescript
/// collectDocker(node: unknown, lineCounter: LineCounter, declarations: CircleciImageReference[], unclassified: CircleciUnclassifiedReference[]): void
/// ```
pub fn collect_docker(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _declarations_3: &[serde_json::Value],
    _unclassified_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectDocker")
}

/// ```typescript
/// collectMachine(node: unknown, lineCounter: LineCounter, declarations: CircleciImageReference[], unclassified: CircleciUnclassifiedReference[]): void
/// ```
pub fn collect_machine(
    _node_1: &serde_json::Value,
    _line_counter_2: &serde_json::Value,
    _declarations_3: &[serde_json::Value],
    _unclassified_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectMachine")
}

/// ```typescript
/// collectImage(node: unknown, lineCounter: LineCounter, declarations: CircleciImageReference[], unclassified: CircleciUnclassifiedReference[]): void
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
/// addReference(value: string, offset: number, lineCounter: LineCounter, reason: "orb-not-resolved", unclassified: CircleciUnclassifiedReference[]): void
/// ```
pub fn add_reference(
    _value_1: &str,
    _offset_2: f64,
    _line_counter_3: &serde_json::Value,
    _reason_4: &str,
    _unclassified_5: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addReference")
}

/// ```typescript
/// classify(value: string): "dynamic" | "floating" | undefined
/// ```
pub fn classify(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "classify")
}
