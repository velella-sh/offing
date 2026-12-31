//! Scaffold for `src/engine/detect.ts`.

const SOURCE: &str = "src/engine/detect.ts";

/// ```typescript
/// shouldDisableCacheForDetector(detector: Detector): boolean
/// ```
pub fn should_disable_cache_for_detector(
    _detector_1: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "shouldDisableCacheForDetector")
}

/// ```typescript
/// callback_55_25(d)
/// ```
pub fn should_disable_cache_for_detector_callback_55_25(
    _d_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_25")
}

/// ```typescript
/// defaultConfidence(finding: DetectorFinding): Confidence
/// ```
pub fn default_confidence(
    _finding_1: &crate::types::DetectorFinding,
) -> crate::StubResult<crate::types::Confidence> {
    crate::stub(SOURCE, "defaultConfidence")
}

/// ```typescript
/// detectorCode(detector: Detector): string
/// ```
pub fn detector_code(_detector_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "detectorCode")
}

/// ```typescript
/// detectorVersion(detector: Detector): string
/// ```
pub fn detector_version(_detector_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "detectorVersion")
}

/// ```typescript
/// buildRepoFileIndex(repoFiles: readonly string[]): RepoFileIndex
/// ```
pub fn build_repo_file_index(_repo_files_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildRepoFileIndex")
}

/// ```typescript
/// detectAll(detectors: readonly Detector[], options: DetectOptions): Promise<DetectorResult[]>
/// ```
pub fn detect_all(
    _detectors_1: &[serde_json::Value],
    _options_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "detectAll")
}

/// ```typescript
/// callback_137_36(detector)
/// ```
pub fn detect_all_callback_137_36(
    _detector_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_137_36")
}

/// ```typescript
/// readCurrentDetections(detectors: readonly Detector[], options: DetectOptions): Promise<DetectorResult[] | undefined>
/// ```
pub fn read_current_detections(
    _detectors_1: &[serde_json::Value],
    _options_2: &serde_json::Value,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "readCurrentDetections")
}

/// ```typescript
/// callback_148_15(detector)
/// ```
pub fn read_current_detections_callback_148_15(
    _detector_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_148_15")
}

/// ```typescript
/// callback_149_12(detector)
/// ```
pub fn read_current_detections_callback_149_12(
    _detector_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_149_12")
}

/// ```typescript
/// callback_164_24(result)
/// ```
pub fn read_current_detections_callback_164_24(
    _result_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_164_24")
}

/// ```typescript
/// detectOne(detector: Detector, options: DetectOptions): Promise<DetectorResult>
/// ```
pub fn detect_one(
    _detector_1: &serde_json::Value,
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "detectOne")
}

/// ```typescript
/// collectNamedInputs(names: readonly string[], index: RepoFileIndex, matched: Set<string>): void
/// ```
pub fn collect_named_inputs(
    _names_1: &[String],
    _index_2: &serde_json::Value,
    _matched_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectNamedInputs")
}

/// ```typescript
/// collectExtensionInputs(extensions: readonly string[], index: RepoFileIndex, matched: Set<string>): void
/// ```
pub fn collect_extension_inputs(
    _extensions_1: &[String],
    _index_2: &serde_json::Value,
    _matched_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectExtensionInputs")
}

/// ```typescript
/// collectDirectoryInputs(directories: readonly string[], index: RepoFileIndex, matched: Set<string>): void
/// ```
pub fn collect_directory_inputs(
    _directories_1: &[String],
    _index_2: &serde_json::Value,
    _matched_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectDirectoryInputs")
}

/// ```typescript
/// collectInputPaths(inputs: NonNullable<Detector["inputs"]>, index: RepoFileIndex, matched: Set<string>): void
/// ```
pub fn collect_input_paths(
    _inputs_1: &serde_json::Value,
    _index_2: &serde_json::Value,
    _matched_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectInputPaths")
}

/// ```typescript
/// inputFiles(detector: Detector, options: DetectOptions): string[]
/// ```
pub fn input_files(
    _detector_1: &serde_json::Value,
    _options_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "inputFiles")
}

/// ```typescript
/// callback_228_65(left, right)
/// ```
pub fn input_files_callback_228_65(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_228_65")
}

/// ```typescript
/// callback_231_28(left, right)
/// ```
pub fn input_files_callback_231_28(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_231_28")
}

/// ```typescript
/// describeFingerprints(files: readonly string[], options: DetectOptions): Promise<Array<{ path: string; size: number; mtimeMs: number } | undefined>>
/// ```
pub fn describe_fingerprints(
    _files_1: &[String],
    _options_2: &serde_json::Value,
) -> crate::StubResult<Vec<Option<serde_json::Value>>> {
    crate::stub(SOURCE, "describeFingerprints")
}

/// ```typescript
/// callback_244_19(path)
/// ```
pub fn describe_fingerprints_callback_244_19(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_244_19")
}

/// ```typescript
/// fingerprintsEqual(recorded: readonly { path: string; size?: number; mtimeMs?: number }[], live: readonly ({ path: string; size: number; mtimeMs: number } | undefined)[]): boolean
/// ```
pub fn fingerprints_equal(
    _recorded_1: &[serde_json::Value],
    _live_2: &[Option<serde_json::Value>],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "fingerprintsEqual")
}

/// ```typescript
/// callback_264_23(file)
/// ```
pub fn fingerprints_equal_callback_264_23(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_264_23")
}

/// ```typescript
/// callback_265_25(file, index)
/// ```
pub fn fingerprints_equal_callback_265_25(
    _file_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_265_25")
}

/// ```typescript
/// fingerprintsMatch(manifest: DetectorManifest, files: readonly string[], options: DetectOptions): Promise<boolean>
/// ```
pub fn fingerprints_match(
    _manifest_1: &serde_json::Value,
    _files_2: &[String],
    _options_3: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "fingerprintsMatch")
}

/// ```typescript
/// describeFiles(files: readonly string[], options: DetectOptions): Promise<DetectorFileDescriptor[]>
/// ```
pub fn describe_files(
    _files_1: &[String],
    _options_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "describeFiles")
}

/// ```typescript
/// callback_293_19(path)
/// ```
pub fn describe_files_callback_293_19(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_293_19")
}

/// ```typescript
/// callback_296_69()
/// ```
pub fn describe_files_callback_293_19_callback_296_69() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_296_69")
}

/// ```typescript
/// contentHashesEqual(recorded: readonly { path: string; hash: string }[], live: readonly { path: string; hash: string }[]): boolean
/// ```
pub fn content_hashes_equal(
    _recorded_1: &[serde_json::Value],
    _live_2: &[serde_json::Value],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "contentHashesEqual")
}

/// ```typescript
/// callback_313_20(file, index)
/// ```
pub fn content_hashes_equal_callback_313_20(
    _file_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_313_20")
}

/// ```typescript
/// contentHashesMatch(manifest: DetectorManifest, descriptors: readonly DetectorFileDescriptor[]): boolean
/// ```
pub fn content_hashes_match(
    _manifest_1: &serde_json::Value,
    _descriptors_2: &[serde_json::Value],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "contentHashesMatch")
}

/// ```typescript
/// analyzeDetector(detector: Detector, context: DetectorContext): Promise<DetectorResult>
/// ```
pub fn analyze_detector(
    _detector_1: &serde_json::Value,
    _context_2: &crate::types::DetectorContext,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analyzeDetector")
}

/// ```typescript
/// attribute(detector: Detector, analysis: DetectorAnalysis): DetectorResult
/// ```
pub fn attribute(
    _detector_1: &serde_json::Value,
    _analysis_2: &crate::types::DetectorAnalysis,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "attribute")
}

/// ```typescript
/// callback_334_37(finding)
/// ```
pub fn attribute_callback_334_37(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_334_37")
}

/// ```typescript
/// callback_337_45(reference)
/// ```
pub fn attribute_callback_337_45(
    _reference_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_337_45")
}

/// ```typescript
/// detectAcrossFiles(detector: Detector, options: DetectOptions, descriptors: readonly DetectorFileDescriptor[], version: string): Promise<DetectorResult>
/// ```
pub fn detect_across_files(
    _detector_1: &serde_json::Value,
    _options_2: &serde_json::Value,
    _descriptors_3: &[serde_json::Value],
    _version_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "detectAcrossFiles")
}

/// ```typescript
/// detectPerFile(detector: Detector, options: DetectOptions, descriptors: readonly DetectorFileDescriptor[], version: string): Promise<DetectorResult>
/// ```
pub fn detect_per_file(
    _detector_1: &serde_json::Value,
    _options_2: &serde_json::Value,
    _descriptors_3: &[serde_json::Value],
    _version_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "detectPerFile")
}

/// ```typescript
/// readCachedFiles(detector: Detector, options: DetectOptions, version: string, descriptors: readonly DetectorFileDescriptor[]): Promise<{ cached: DetectorResult; changed: DetectorFileDescriptor[] }>
/// ```
pub fn read_cached_files(
    _detector_1: &serde_json::Value,
    _options_2: &serde_json::Value,
    _version_3: &str,
    _descriptors_4: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readCachedFiles")
}

/// ```typescript
/// callback_402_17(descriptor)
/// ```
pub fn read_cached_files_callback_402_17(
    _descriptor_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_402_17")
}

/// ```typescript
/// analyzeSubset(detector: Detector, options: DetectOptions, changed: readonly DetectorFileDescriptor[]): Promise<DetectorResult>
/// ```
pub fn analyze_subset(
    _detector_1: &serde_json::Value,
    _options_2: &serde_json::Value,
    _changed_3: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analyzeSubset")
}

/// ```typescript
/// callback_442_53()
/// ```
pub fn analyze_subset_callback_442_53() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_442_53")
}

/// ```typescript
/// cacheFiles(detector: Detector, options: DetectOptions, version: string, descriptors: readonly DetectorFileDescriptor[], result: DetectorResult): Promise<void>
/// ```
pub fn cache_files(
    _detector_1: &serde_json::Value,
    _options_2: &serde_json::Value,
    _version_3: &str,
    _descriptors_4: &[serde_json::Value],
    _result_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "cacheFiles")
}

/// ```typescript
/// callback_461_40(finding)
/// ```
pub fn cache_files_callback_461_40(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_461_40")
}

/// ```typescript
/// callback_462_48(reference)
/// ```
pub fn cache_files_callback_462_48(
    _reference_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_462_48")
}

/// ```typescript
/// mergeResults(first: DetectorResult, second: DetectorResult): DetectorResult
/// ```
pub fn merge_results(
    _first_1: &serde_json::Value,
    _second_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mergeResults")
}
