//! Scaffold for `src/detectors/elixir/index.ts`.

const SOURCE: &str = "src/detectors/elixir/index.ts";

/// ```typescript
/// callback_56_17({ value, line }: { value: string; line: number })
/// ```
pub fn callback_56_17(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_17")
}

/// ```typescript
/// callback_57_17({ value, line }: { value: string; line: number })
/// ```
pub fn callback_57_17(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_17")
}

/// ```typescript
/// elixirFiles(root: string): Promise<string[]>
/// ```
pub fn elixir_files(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "elixirFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn elixir_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_74_38(left, right)
/// ```
pub fn elixir_files_walk_callback_74_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_38")
}

/// ```typescript
/// firstMatchingRule(rules: readonly RegistryV2Rule[], version: string): RegistryV2Rule | undefined
/// ```
pub fn first_matching_rule(
    _rules_1: &[serde_json::Value],
    _version_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "firstMatchingRule")
}

/// ```typescript
/// coversEveryVersion(rule: RegistryV2Rule): boolean
/// ```
pub fn covers_every_version(_rule_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "coversEveryVersion")
}

/// ```typescript
/// ruleForDeclared(rules: readonly RegistryV2Rule[], value: string): RegistryV2Rule | undefined
/// ```
pub fn rule_for_declared(
    _rules_1: &[serde_json::Value],
    _value_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "ruleForDeclared")
}

/// ```typescript
/// hexPackageRules(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]>
/// ```
pub fn hex_package_rules(_rules_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "hexPackageRules")
}

/// ```typescript
/// readUtf8(file: string): Promise<string | undefined>
/// ```
pub fn read_utf8(_file_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readUtf8")
}

/// ```typescript
/// judgeRuntimeDeclarations(path: string, declarations: ElixirRuntimeDeclaration[], elixirRules: readonly RegistryV2Rule[], erlangRules: readonly RegistryV2Rule[], report: Report): void
/// ```
pub fn judge_runtime_declarations(
    _path_1: &str,
    _declarations_2: &[serde_json::Value],
    _elixir_rules_3: &[serde_json::Value],
    _erlang_rules_4: &[serde_json::Value],
    _report_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeRuntimeDeclarations")
}

/// ```typescript
/// judgeMixExs(path: string, contents: string, elixirRules: readonly RegistryV2Rule[], packageRules: ReadonlyMap<string, RegistryV2Rule[]>, report: Report): void
/// ```
pub fn judge_mix_exs(
    _path_1: &str,
    _contents_2: &str,
    _elixir_rules_3: &[serde_json::Value],
    _package_rules_4: &serde_json::Value,
    _report_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeMixExs")
}

/// ```typescript
/// judgeMixLock(path: string, contents: string, packageRules: ReadonlyMap<string, RegistryV2Rule[]>, report: Report): void
/// ```
pub fn judge_mix_lock(
    _path_1: &str,
    _contents_2: &str,
    _package_rules_3: &serde_json::Value,
    _report_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeMixLock")
}

/// ```typescript
/// new(private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
///       validateRegistryV2(await loadDataFile("registry/elixir.json")).rules)
/// ```
pub fn elixir_detector_new(
    _load_rules_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_208_67()
/// ```
pub fn elixir_detector_new_callback_208_67() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_208_67")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn elixir_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context: DetectorContext): Promise<DetectorAnalysis>
/// ```
pub fn elixir_detector_analyze(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<crate::types::DetectorAnalysis> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_221_38(rule)
/// ```
pub fn elixir_detector_analyze_callback_221_38(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_221_38")
}

/// ```typescript
/// callback_222_38(rule)
/// ```
pub fn elixir_detector_analyze_callback_222_38(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_222_38")
}

/// ```typescript
/// report(rule, path, line, summary)
/// ```
pub fn elixir_detector_analyze_report(
    _rule_1: &serde_json::Value,
    _path_2: &serde_json::Value,
    _line_3: &serde_json::Value,
    _summary_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "report")
}

/// ```typescript
/// callback_258_19(left, right)
/// ```
pub fn elixir_detector_analyze_callback_258_19(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_258_19")
}
