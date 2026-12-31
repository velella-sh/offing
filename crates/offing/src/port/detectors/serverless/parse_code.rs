//! Scaffold for `src/detectors/serverless/parse-code.ts`.

const SOURCE: &str = "src/detectors/serverless/parse-code.ts";

/// ```typescript
/// cdkRuntime(member: string): string | undefined
/// ```
pub fn cdk_runtime(_member_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "cdkRuntime")
}

/// ```typescript
/// pulumiRuntime(member: string): string | undefined
/// ```
pub fn pulumi_runtime(_member_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "pulumiRuntime")
}

/// ```typescript
/// lastSegment(node: Node): string
/// ```
pub fn last_segment(_node_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "lastSegment")
}

/// ```typescript
/// stringValue(node: Node): string | undefined
/// ```
pub fn string_value(_node_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "stringValue")
}

/// ```typescript
/// callback_51_31(child)
/// ```
pub fn string_value_callback_51_31(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_31")
}

/// ```typescript
/// sdkRuntime(node: Node, sdk: Sdk): string | undefined
/// ```
pub fn sdk_runtime(
    _node_1: &serde_json::Value,
    _sdk_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "sdkRuntime")
}

/// ```typescript
/// property(node: Node): [string, Node] | undefined
/// ```
pub fn property(_node_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "property")
}

/// ```typescript
/// properties(node: Node): Array<[string, Node]>
/// ```
pub fn properties(_node_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "properties")
}

/// ```typescript
/// callback_83_39(child)
/// ```
pub fn properties_callback_83_39(
    _child_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_83_39")
}

/// ```typescript
/// declare(collector: Collector, value: Node, platform: "aws" | "gcp" | undefined): void
/// ```
pub fn declare(
    _collector_1: &serde_json::Value,
    _value_2: &serde_json::Value,
    _platform_3: Option<&str>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "declare")
}

/// ```typescript
/// readFunction(collector: Collector, node: Node): void
/// ```
pub fn read_function(
    _collector_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readFunction")
}

/// ```typescript
/// isServerlessRuntime(pair: Node): boolean
/// ```
pub fn is_serverless_runtime(_pair_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isServerlessRuntime")
}

/// ```typescript
/// visit(collector: Collector, node: Node): void
/// ```
pub fn visit(
    _collector_1: &serde_json::Value,
    _node_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "visit")
}

/// ```typescript
/// sdkOf(fileName: string, contents: string): Sdk | undefined
/// ```
pub fn sdk_of(
    _file_name_1: &str,
    _contents_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "sdkOf")
}

/// ```typescript
/// grammarOf(fileName: string): TreeSitterGrammar
/// ```
pub fn grammar_of(_file_name_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "grammarOf")
}

/// ```typescript
/// parseCode(fileName: string, contents: string): Promise<CodeRuntimes>
/// ```
pub fn parse_code(_file_name_1: &str, _contents_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseCode")
}
