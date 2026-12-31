//! Scaffold for `src/upgrade/direct.ts`.

const SOURCE: &str = "src/upgrade/direct.ts";

/// ```typescript
/// invalid(message: string): never
/// ```
pub fn invalid(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "invalid")
}

/// ```typescript
/// moveLtsRuntime(root: string, collector: DriftCollector, release: string)
/// ```
pub fn move_lts_runtime(
    _root_1: &str,
    _collector_2: &serde_json::Value,
    _release_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "moveLtsRuntime")
}

/// ```typescript
/// callback_82_87(pin, reason)
/// ```
pub fn move_lts_runtime_callback_82_87(
    _pin_1: &serde_json::Value,
    _reason_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_87")
}

/// ```typescript
/// alignRuntime(root: string, collector: DriftCollector, release: string)
/// ```
pub fn align_runtime(
    _root_1: &str,
    _collector_2: &serde_json::Value,
    _release_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "alignRuntime")
}

/// ```typescript
/// above(floor?: string)
/// ```
pub fn align_runtime_above(_floor_1: Option<&str>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "above")
}

/// ```typescript
/// callback_100_13(pin)
/// ```
pub fn align_runtime_callback_100_13(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_13")
}

/// ```typescript
/// callback_101_10(pin)
/// ```
pub fn align_runtime_callback_101_10(
    _pin_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_10")
}

/// ```typescript
/// planRuntime(root: string, runtime: string, version: string): Promise<Planned | undefined>
/// ```
pub fn plan_runtime(
    _root_1: &str,
    _runtime_2: &str,
    _version_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "planRuntime")
}

/// ```typescript
/// callback_106_42(candidate)
/// ```
pub fn plan_runtime_callback_106_42(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_42")
}

/// ```typescript
/// readManifest(root: string): Promise<string | undefined>
/// ```
pub fn read_manifest(_root_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readManifest")
}

/// ```typescript
/// declaredSections(manifest: string, name: string): { section: string; range: string }[]
/// ```
pub fn declared_sections(
    _manifest_1: &str,
    _name_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "declaredSections")
}

/// ```typescript
/// callback_120_38(section)
/// ```
pub fn declared_sections_callback_120_38(
    _section_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_120_38")
}

/// ```typescript
/// refreshLock(root: string, name: string, { exact, manifest }: { exact: string; manifest: string }, run: PackageManagerRun): Promise<LockRefresh>
/// ```
pub fn refresh_lock(
    _root_1: &str,
    _name_2: &str,
    _binding_3: &serde_json::Value,
    _run_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "refreshLock")
}

/// ```typescript
/// callback_153_48()
/// ```
pub fn refresh_lock_callback_153_48() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_153_48")
}

/// ```typescript
/// rewriteRanges(manifest: string, name: string, target: string, declared: ReturnType<typeof declaredSections>)
/// ```
pub fn rewrite_ranges(
    _manifest_1: &str,
    _name_2: &str,
    _target_3: &str,
    _declared_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteRanges")
}

/// ```typescript
/// planPackage(root: string, name: string, version: string, run: PackageManagerRun): Promise<Planned | undefined>
/// ```
pub fn plan_package(
    _root_1: &str,
    _name_2: &str,
    _version_3: &str,
    _run_4: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "planPackage")
}

/// ```typescript
/// callback_203_96()
/// ```
pub fn plan_package_callback_203_96() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_203_96")
}

/// ```typescript
/// sameImage(value: string, name: string): boolean
/// ```
pub fn same_image(_value_1: &str, _name_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "sameImage")
}

/// ```typescript
/// variantTag(reference: { registry: string; repository: string }, version: string, variant: string)
/// ```
pub fn variant_tag(
    _reference_1: &serde_json::Value,
    _version_2: &str,
    _variant_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "variantTag")
}

/// ```typescript
/// retag(line: string, pattern: RegExp, name: string, version: string): { line: string; change?: string } | { reason: string } | undefined
/// ```
pub fn retag(
    _line_1: &str,
    _pattern_2: &serde_json::Value,
    _name_3: &str,
    _version_4: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "retag")
}

/// ```typescript
/// planImage(root: string, name: string, version: string): Promise<Planned | undefined>
/// ```
pub fn plan_image(
    _root_1: &str,
    _name_2: &str,
    _version_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "planImage")
}

/// ```typescript
/// callback_258_113()
/// ```
pub fn plan_image_callback_258_113() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_258_113")
}

/// ```typescript
/// callback_267_59()
/// ```
pub fn plan_image_callback_267_59() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_267_59")
}

/// ```typescript
/// callback_269_42(line, index)
/// ```
pub fn plan_image_callback_269_42(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_269_42")
}

/// ```typescript
/// planTarget(root: string, name: string, version: string, run: PackageManagerRun): Promise<Planned>
/// ```
pub fn plan_target(
    _root_1: &str,
    _name_2: &str,
    _version_3: &str,
    _run_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planTarget")
}

/// ```typescript
/// lifecycleWarnings(purl: string, version: string, today: string): Promise<string[]>
/// ```
pub fn lifecycle_warnings(
    _purl_1: &str,
    _version_2: &str,
    _today_3: &str,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "lifecycleWarnings")
}

/// ```typescript
/// callback_308_13({ event, deadline })
/// ```
pub fn lifecycle_warnings_callback_308_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_308_13")
}

/// ```typescript
/// callback_309_10({ title })
/// ```
pub fn lifecycle_warnings_callback_309_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_309_10")
}

/// ```typescript
/// targetReleaseDate(root: string, name: string, version: string, today: string)
/// ```
pub fn target_release_date(
    _root_1: &str,
    _name_2: &str,
    _version_3: &str,
    _today_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "targetReleaseDate")
}

/// ```typescript
/// callback_316_50(collector)
/// ```
pub fn target_release_date_callback_316_50(
    _collector_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_316_50")
}

/// ```typescript
/// planUpgrade(root: string, name: string, version: string, run: PackageManagerRun = runPackageManager, today: string = new Date().toISOString().slice(0, 10)): Promise<UpgradePlan>
/// ```
pub fn plan_upgrade(
    _root_1: &str,
    _name_2: &str,
    _version_3: &str,
    _run_4: Option<&serde_json::Value>,
    _today_5: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planUpgrade")
}

/// ```typescript
/// callback_341_16(a, b)
/// ```
pub fn plan_upgrade_callback_341_16(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_341_16")
}
