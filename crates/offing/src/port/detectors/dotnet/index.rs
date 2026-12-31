//! Scaffold for `src/detectors/dotnet/index.ts`.

const SOURCE: &str = "src/detectors/dotnet/index.ts";

/// ```typescript
/// dotnetFiles(root: string): Promise<string[]>
/// ```
pub fn dotnet_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "dotnetFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn dotnet_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_63_38(left, right)
/// ```
pub fn dotnet_files_walk_callback_63_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_38")
}

/// ```typescript
/// targetVersion(moniker: string): Target
/// ```
pub fn target_version(_moniker_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "targetVersion")
}

/// ```typescript
/// coversEveryVersion(rule: RegistryV2Rule): boolean
/// ```
pub fn covers_every_version(_rule_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "coversEveryVersion")
}

/// ```typescript
/// contains(rule: RegistryV2Rule, version: string): boolean
/// ```
pub fn contains(_rule_1: &serde_json::Value, _version_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "contains")
}

/// ```typescript
/// nugetPackageRules(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]>
/// ```
pub fn nuget_package_rules(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "nugetPackageRules")
}

/// ```typescript
/// readUtf8(file: string): Promise<string | undefined>
/// ```
pub fn read_utf8(_file_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readUtf8")
}

/// ```typescript
/// judgeGlobalJson(path: string, contents: string, unclassified: Unclassified[], judgeRuntime: RuntimeJudge): void
/// ```
pub fn judge_global_json(
    _path_1: &str,
    _contents_2: &str,
    _unclassified_3: &[serde_json::Value],
    _judge_runtime_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeGlobalJson")
}

/// ```typescript
/// judgeTargets(path: string, declarations: MsbuildDeclarations, unclassified: Unclassified[], judgeRuntime: RuntimeJudge): void
/// ```
pub fn judge_targets(
    _path_1: &str,
    _declarations_2: &serde_json::Value,
    _unclassified_3: &[serde_json::Value],
    _judge_runtime_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeTargets")
}

/// ```typescript
/// isCentral(centralDirectories: readonly string[], path: string): boolean
/// ```
pub fn is_central(_central_directories_1: &[String], _path_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isCentral")
}

/// ```typescript
/// callback_179_5(directory)
/// ```
pub fn is_central_callback_179_5(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_179_5")
}

/// ```typescript
/// judgePackages(path: string, declarations: MsbuildDeclarations, centralDirectories: readonly string[], packageRules: ReadonlyMap<string, RegistryV2Rule[]>, report: Report, unclassified: Unclassified[]): void
/// ```
pub fn judge_packages(
    _path_1: &str,
    _declarations_2: &serde_json::Value,
    _central_directories_3: &[String],
    _package_rules_4: &serde_json::Value,
    _report_5: &serde_json::Value,
    _unclassified_6: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgePackages")
}

/// ```typescript
/// judgeLockedPackages(locks: ReadonlyArray<{ path: string; packages: LockedPackage[] }>, packageRules: ReadonlyMap<string, RegistryV2Rule[]>, report: Report): void
/// ```
pub fn judge_locked_packages(
    _locks_1: &[serde_json::Value],
    _package_rules_2: &serde_json::Value,
    _report_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeLockedPackages")
}

/// ```typescript
/// attachUsage(root: string, findings: ReadonlyMap<string, DetectorFinding>, rules: readonly RegistryV2Rule[]): Promise<void>
/// ```
pub fn attach_usage(
    _root_1: &str,
    _findings_2: &serde_json::Value,
    _rules_3: &[serde_json::Value],
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "attachUsage")
}

/// ```typescript
/// callback_251_39(rule)
/// ```
pub fn attach_usage_callback_251_39(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_251_39")
}

/// ```typescript
/// callback_253_10(finding)
/// ```
pub fn attach_usage_callback_253_10(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_253_10")
}

/// ```typescript
/// callback_254_13(entry)
/// ```
pub fn attach_usage_callback_254_13(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_254_13")
}

/// ```typescript
/// callback_260_23(entry)
/// ```
pub fn attach_usage_callback_260_23(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_260_23")
}

/// ```typescript
/// callback_262_11(analysis)
/// ```
pub fn attach_usage_callback_262_11(
    _analysis_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_262_11")
}

/// ```typescript
/// sortedFindings(findings: ReadonlyMap<string, DetectorFinding>): DetectorFinding[]
/// ```
pub fn sorted_findings(
    _findings_1: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "sortedFindings")
}

/// ```typescript
/// callback_272_5(left, right)
/// ```
pub fn sorted_findings_callback_272_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_272_5")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/dotnet.json")).rules)
/// ```
pub fn dotnet_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_291_67()
/// ```
pub fn dotnet_detector_new_callback_291_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_291_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn dotnet_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn dotnet_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_304_39(rule)
/// ```
pub fn dotnet_detector_analyze_callback_304_39(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_304_39")
}

/// ```typescript
/// report(rule, path, line, summary)
/// ```
pub fn dotnet_detector_analyze_report(
    _rule_1: &serde_json::Value,
    _path_2: &serde_json::Value,
    _line_3: &serde_json::Value,
    _summary_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "report")
}

/// ```typescript
/// judgeRuntime(version, path, line, text)
/// ```
pub fn dotnet_detector_analyze_judge_runtime(
    _version_1: &serde_json::Value,
    _path_2: &serde_json::Value,
    _line_3: &serde_json::Value,
    _text_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "judgeRuntime")
}

/// ```typescript
/// callback_315_38(item)
/// ```
pub fn dotnet_detector_analyze_judge_runtime_callback_315_38(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_315_38")
}

/// ```typescript
/// callback_334_15(file)
/// ```
pub fn dotnet_detector_analyze_callback_334_15(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_334_15")
}

/// ```typescript
/// callback_335_12(file)
/// ```
pub fn dotnet_detector_analyze_callback_335_12(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_335_12")
}
