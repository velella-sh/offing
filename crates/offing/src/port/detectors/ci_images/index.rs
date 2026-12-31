//! Scaffold for `src/detectors/ci-images/index.ts`.

const SOURCE: &str = "src/detectors/ci-images/index.ts";

/// ```typescript
/// fileKind(name: string, directory: string): CiImageFileKind | undefined
/// ```
pub fn file_kind(
    _name_1: &str,
    _directory_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "fileKind")
}

/// ```typescript
/// ciImageFiles(root: string): Promise<CiImageFile[]>
/// ```
pub fn ci_image_files(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "ciImageFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn ci_image_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_113_38(left, right)
/// ```
pub fn ci_image_files_walk_callback_113_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_38")
}

/// ```typescript
/// azureNormalize(label: string): { purl: string; version: string } | undefined
/// ```
pub fn azure_normalize(_label_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "azureNormalize")
}

/// ```typescript
/// unclassifiedFrom(component: string, path: string, items: readonly { value: string; reason: string; line: number }[]): Unclassified[]
/// ```
pub fn unclassified_from(
    _component_1: &str,
    _path_2: &str,
    _items_3: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "unclassifiedFrom")
}

/// ```typescript
/// callback_145_20(item)
/// ```
pub fn unclassified_from_callback_145_20(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_20")
}

/// ```typescript
/// ciFinding(rule: RegistryV2Rule, path: string, line: number, summary: string): DetectorFinding
/// ```
pub fn ci_finding(
    _rule_1: &serde_json::Value,
    _path_2: &str,
    _line_3: f64,
    _summary_4: &str,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "ciFinding")
}

/// ```typescript
/// runtimeImage(value: string): ImageReference | undefined
/// ```
pub fn runtime_image(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "runtimeImage")
}

/// ```typescript
/// judgeImages(service: string, component: string, path: string, parsed: {
///     declarations: readonly { value: string; line: number; image?: string }[];
///     unclassified: readonly { value: string; reason: string; line: number }[];
///   }, imageRules: ImageRules): DetectorAnalysis
/// ```
pub fn judge_images(
    _service_1: &str,
    _component_2: &str,
    _path_3: &str,
    _parsed_4: &serde_json::Value,
    _image_rules_5: &serde_json::Value,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "judgeImages")
}

/// ```typescript
/// callback_218_21(left, right)
/// ```
pub fn judge_images_callback_218_21(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_218_21")
}

/// ```typescript
/// analyzeCiFile(name: CiImageFileKind, path: string, contents: string, rulesByPurl: ReadonlyMap<string, RegistryV2Rule[]>, imageRules: () => Promise<ImageRules>): Promise<DetectorAnalysis>
/// ```
pub fn analyze_ci_file(
    _name_1: &serde_json::Value,
    _path_2: &str,
    _contents_3: &str,
    _rules_by_purl_4: &serde_json::Value,
    _image_rules_5: &serde_json::Value,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyzeCiFile")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/ci-images.json")).rules)
/// ```
pub fn ci_images_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_266_67()
/// ```
pub fn ci_images_detector_new_callback_266_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_266_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn ci_images_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn ci_images_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// imageRules(): Promise<ImageRules>
/// ```
pub fn ci_images_detector_analyze_image_rules() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "imageRules")
}

/// ```typescript
/// callback_304_7(left, right)
/// ```
pub fn ci_images_detector_analyze_callback_304_7(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_304_7")
}
