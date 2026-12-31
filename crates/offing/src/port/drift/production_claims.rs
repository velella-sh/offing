//! Scaffold for `src/drift/production-claims.ts`.

const SOURCE: &str = "src/drift/production-claims.ts";

/// ```typescript
/// files(directory: string, found: string[] = []): Promise<string[]>
/// ```
pub fn files(_directory_1: &str, _found_2: Option<&[String]>) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "files")
}

/// ```typescript
/// callback_32_75()
/// ```
pub fn files_callback_32_75() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_75")
}

/// ```typescript
/// callback_33_36(a, b)
/// ```
pub fn files_callback_33_36(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_36")
}

/// ```typescript
/// literalOf(attributes: readonly HclAttributeValue[], name: string): string | undefined
/// ```
pub fn literal_of(
    _attributes_1: &[serde_json::Value],
    _name_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "literalOf")
}

/// ```typescript
/// callback_43_33(attribute)
/// ```
pub fn literal_of_callback_43_33(
    _attribute_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_33")
}

/// ```typescript
/// terraformShape(block: HclBlock, attributes: readonly HclAttributeValue[]): TerraformShape | undefined
/// ```
pub fn terraform_shape(
    _block_1: &serde_json::Value,
    _attributes_2: &[serde_json::Value],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "terraformShape")
}

/// ```typescript
/// terraformClaim(hcl: HclSource, block: HclBlock, path: string): Claim | undefined
/// ```
pub fn terraform_claim(
    _hcl_1: &serde_json::Value,
    _block_2: &serde_json::Value,
    _path_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "terraformClaim")
}

/// ```typescript
/// callback_68_32(key)
/// ```
pub fn terraform_claim_callback_68_32(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_32")
}

/// ```typescript
/// callback_68_74(value)
/// ```
pub fn terraform_claim_callback_68_74(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_74")
}

/// ```typescript
/// callback_69_35(attribute)
/// ```
pub fn terraform_claim_callback_69_35(
    _attribute_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_35")
}

/// ```typescript
/// terraformClaims(contents: string, path: string): Claim[]
/// ```
pub fn terraform_claims(
    _contents_1: &str,
    _path_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "terraformClaims")
}

/// ```typescript
/// callback_82_58(block)
/// ```
pub fn terraform_claims_callback_82_58(
    _block_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_58")
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// field(value: unknown, key: string): unknown
/// ```
pub fn field(_value_1: &serde_json::Value, _key_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "field")
}

/// ```typescript
/// overriddenImages(contents: string): string[]
/// ```
pub fn overridden_images(_contents_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "overriddenImages")
}

/// ```typescript
/// callback_95_25(image: unknown)
/// ```
pub fn overridden_images_callback_95_25(
    _image_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_25")
}

/// ```typescript
/// valueAt(document: unknown, pointer: string): unknown
/// ```
pub fn value_at(
    _document_1: &serde_json::Value,
    _pointer_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "valueAt")
}

/// ```typescript
/// callback_105_10(part)
/// ```
pub fn value_at_callback_105_10(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_105_10")
}

/// ```typescript
/// imageTag(document: unknown, pointer: string): string | undefined
/// ```
pub fn image_tag(
    _document_1: &serde_json::Value,
    _pointer_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "imageTag")
}

/// ```typescript
/// manifestClaims(contents: string, path: string): Claim[]
/// ```
pub fn manifest_claims(
    _contents_1: &str,
    _path_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "manifestClaims")
}

/// ```typescript
/// claimsIn(contents: string, path: string): Claim[]
/// ```
pub fn claims_in(_contents_1: &str, _path_2: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "claimsIn")
}

/// ```typescript
/// callback_138_41({ name, runtime, line })
/// ```
pub fn claims_in_callback_138_41(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_138_41")
}

/// ```typescript
/// repositoryClaims(root: string): Promise<Claim[]>
/// ```
pub fn repository_claims(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "repositoryClaims")
}

/// ```typescript
/// callback_163_21(claim)
/// ```
pub fn repository_claims_callback_163_21(
    _claim_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_163_21")
}
