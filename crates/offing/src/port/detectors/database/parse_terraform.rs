//! Scaffold for `src/detectors/database/parse-terraform.ts`.

const SOURCE: &str = "src/detectors/database/parse-terraform.ts";

/// ```typescript
/// resourceSpec(resource: string): ResourceSpec | undefined
/// ```
pub fn resource_spec(_resource_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "resourceSpec")
}

/// ```typescript
/// atLineStart(masked: string, index: number, start: number): boolean
/// ```
pub fn at_line_start(_masked_1: &str, _index_2: f64, _start_3: f64) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "atLineStart")
}

/// ```typescript
/// expressionEnd(masked: string, start: number, end: number): number
/// ```
pub fn expression_end(_masked_1: &str, _start_2: f64, _end_3: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "expressionEnd")
}

/// ```typescript
/// rawAttributes(hcl: HclSource, start: number, end: number): RawAttribute[]
/// ```
pub fn raw_attributes(
    _hcl_1: &serde_json::Value,
    _start_2: f64,
    _end_3: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "rawAttributes")
}

/// ```typescript
/// plainLiteral(value: string): string | undefined
/// ```
pub fn plain_literal(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "plainLiteral")
}

/// ```typescript
/// isUnclassifiable(raw: RawAttribute): boolean
/// ```
pub fn is_unclassifiable(_raw_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isUnclassifiable")
}

/// ```typescript
/// productFor(platform: Platform, engine: DatabaseTerraformEngine): DatabaseTerraformProduct | undefined
/// ```
pub fn product_for(
    _platform_1: &serde_json::Value,
    _engine_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "productFor")
}

/// ```typescript
/// googleEngineAndVersion(value: string): { engine: DatabaseTerraformEngine; value: string } | undefined
/// ```
pub fn google_engine_and_version(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "googleEngineAndVersion")
}

/// ```typescript
/// unclassified(resource: string, name: string, attribute: string, raw: RawAttribute): DatabaseTerraformUnclassified
/// ```
pub fn unclassified(
    _resource_1: &str,
    _name_2: &str,
    _attribute_3: &str,
    _raw_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "unclassified")
}

/// ```typescript
/// literalAttribute(context: BlockContext, attribute: string): { name: string; value: string; line: number } | undefined
/// ```
pub fn literal_attribute(
    _context_1: &serde_json::Value,
    _attribute_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "literalAttribute")
}

/// ```typescript
/// callback_254_32(item)
/// ```
pub fn literal_attribute_callback_254_32(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_254_32")
}

/// ```typescript
/// rawAttribute(context: BlockContext, attribute: string): RawAttribute | undefined
/// ```
pub fn raw_attribute(
    _context_1: &serde_json::Value,
    _attribute_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "rawAttribute")
}

/// ```typescript
/// callback_259_28(item)
/// ```
pub fn raw_attribute_callback_259_28(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_259_28")
}

/// ```typescript
/// parseAwsBlock(context: BlockContext, spec: AwsSpec, declarations: DatabaseEngineVersionDeclaration[], unreadable: DatabaseTerraformUnclassified[]): void
/// ```
pub fn parse_aws_block(
    _context_1: &serde_json::Value,
    _spec_2: &serde_json::Value,
    _declarations_3: &[serde_json::Value],
    _unreadable_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "parseAwsBlock")
}

/// ```typescript
/// parseAzureBlock(context: BlockContext, spec: AzureSpec, declarations: DatabaseEngineVersionDeclaration[], unreadable: DatabaseTerraformUnclassified[]): void
/// ```
pub fn parse_azure_block(
    _context_1: &serde_json::Value,
    _spec_2: &serde_json::Value,
    _declarations_3: &[serde_json::Value],
    _unreadable_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "parseAzureBlock")
}

/// ```typescript
/// parseGoogleBlock(context: BlockContext, spec: GoogleSpec, declarations: DatabaseEngineVersionDeclaration[], unreadable: DatabaseTerraformUnclassified[]): void
/// ```
pub fn parse_google_block(
    _context_1: &serde_json::Value,
    _spec_2: &serde_json::Value,
    _declarations_3: &[serde_json::Value],
    _unreadable_4: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "parseGoogleBlock")
}

/// ```typescript
/// parseDatabaseTerraform(contents: string): DatabaseTerraformParseResult
/// ```
pub fn parse_database_terraform(_contents_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseDatabaseTerraform")
}
