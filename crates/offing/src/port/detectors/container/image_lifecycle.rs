//! Scaffold for `src/detectors/container/image-lifecycle.ts`.

const SOURCE: &str = "src/detectors/container/image-lifecycle.ts";

/// ```typescript
/// callback_23_56(name)
/// ```
pub fn callback_23_56(_name_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_56")
}

/// ```typescript
/// distroCodenameVersion(distro: string, name: string): string | undefined
/// ```
pub fn distro_codename_version(
    _distro_1: &str,
    _name_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "distroCodenameVersion")
}

/// ```typescript
/// resolveCodename(repository: string, tag: string): string
/// ```
pub fn resolve_codename(_repository_1: &str, _tag_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "resolveCodename")
}

/// ```typescript
/// classifyTag(tag: string | undefined, digest: string | undefined, extraVariant?: RegExp, displayTag: string | undefined = tag): TagClass
/// ```
pub fn classify_tag(
    _tag_1: Option<&str>,
    _digest_2: Option<&str>,
    _extra_variant_3: Option<&serde_json::Value>,
    _display_tag_4: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classifyTag")
}

/// ```typescript
/// callback_99_30(part)
/// ```
pub fn classify_tag_callback_99_30(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_30")
}

/// ```typescript
/// callback_105_48(part)
/// ```
pub fn classify_tag_callback_105_48(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_105_48")
}

/// ```typescript
/// tagVariant(image: ImageReference): RegExp | undefined
/// ```
pub fn tag_variant(_image_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "tagVariant")
}

/// ```typescript
/// runtimeTag(image: ImageReference, tag: string): string
/// ```
pub fn runtime_tag(_image_1: &serde_json::Value, _tag_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "runtimeTag")
}

/// ```typescript
/// otpBounds(tag: string): { lowest: string; highest: string; version: string } | undefined
/// ```
pub fn otp_bounds(_tag_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "otpBounds")
}

/// ```typescript
/// rulesByRepository(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]>
/// ```
pub fn rules_by_repository(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rulesByRepository")
}

/// ```typescript
/// rulesFor(image: ImageReference, { rules, dotnetRules }: ImageRules): readonly RegistryV2Rule[] | undefined
/// ```
pub fn rules_for(
    _image_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "rulesFor")
}

/// ```typescript
/// loadImageRules(): Promise<ImageRules>
/// ```
pub fn load_image_rules() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadImageRules")
}

/// ```typescript
/// callback_166_64({ file })
/// ```
pub fn load_image_rules_callback_166_64(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_64")
}

/// ```typescript
/// callback_172_64(rule)
/// ```
pub fn load_image_rules_callback_172_64(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_172_64")
}

/// ```typescript
/// callback_173_24(source)
/// ```
pub fn load_image_rules_callback_172_64_callback_173_24(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_24")
}

/// ```typescript
/// callback_184_15(rule)
/// ```
pub fn load_image_rules_callback_184_15(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_184_15")
}

/// ```typescript
/// lifecycleMatches(result: ImageLifecycleResult): ReadonlyArray<{ rule: RegistryV2Rule; version: string }>
/// ```
pub fn lifecycle_matches(
    _result_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "lifecycleMatches")
}

/// ```typescript
/// imageLifecycle(image: ImageReference, rules: ImageRules): ImageLifecycleResult
/// ```
pub fn image_lifecycle(
    _image_1: &serde_json::Value,
    _rules_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "imageLifecycle")
}

/// ```typescript
/// callback_223_7(item)
/// ```
pub fn image_lifecycle_callback_223_7(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_223_7")
}

/// ```typescript
/// callback_228_32(item)
/// ```
pub fn image_lifecycle_callback_228_32(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_228_32")
}

/// ```typescript
/// callback_230_23(item)
/// ```
pub fn image_lifecycle_callback_230_23(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_230_23")
}

/// ```typescript
/// isOfficialApplicationImage(image: ImageReference): boolean
/// ```
pub fn is_official_application_image(_image_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isOfficialApplicationImage")
}
