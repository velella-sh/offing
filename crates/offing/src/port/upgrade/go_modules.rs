//! Scaffold for `src/upgrade/go-modules.ts`.

const SOURCE: &str = "src/upgrade/go-modules.ts";

/// ```typescript
/// normalizeGoVersion(value: string): string | undefined
/// ```
pub fn normalize_go_version(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "normalizeGoVersion")
}

/// ```typescript
/// compareGoVersions(left: string, right: string): number
/// ```
pub fn compare_go_versions(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareGoVersions")
}

/// ```typescript
/// parseVendorModules(contents: string): VendoredModule[]
/// ```
pub fn parse_vendor_modules(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseVendorModules")
}

/// ```typescript
/// callback_73_12(part)
/// ```
pub fn parse_vendor_modules_callback_73_12(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_12")
}

/// ```typescript
/// callback_74_13(part)
/// ```
pub fn parse_vendor_modules_callback_74_13(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_13")
}

/// ```typescript
/// readOptional(path: string): Promise<string | undefined>
/// ```
pub fn read_optional(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "readOptional")
}

/// ```typescript
/// goRequirementBelowTarget(module: VendoredModule, targetVersion: string): VendoredModule["go"]
/// ```
pub fn go_requirement_below_target(
    _module_1: &serde_json::Value,
    _target_version_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "goRequirementBelowTarget")
}

/// ```typescript
/// goRuntimeRules(): Promise<RegistryV2Rule[]>
/// ```
pub fn go_runtime_rules() -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "goRuntimeRules")
}

/// ```typescript
/// callback_102_32(rule)
/// ```
pub fn go_runtime_rules_callback_102_32(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_102_32")
}

/// ```typescript
/// matchesRule(rule: RegistryV2Rule, version: string): boolean
/// ```
pub fn matches_rule(_rule_1: &serde_json::Value, _version_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matchesRule")
}

/// ```typescript
/// goDirectiveIssues(goDirectives: readonly LocatedDeclaration[], target: UpgradeTarget, targetVersion: GoVersion): UpgradeIssue[]
/// ```
pub fn go_directive_issues(
    _go_directives_1: &[serde_json::Value],
    _target_2: &serde_json::Value,
    _target_version_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "goDirectiveIssues")
}

/// ```typescript
/// vendorIssues(root: string, target: UpgradeTarget, targetVersion: GoVersion, direct: ReadonlySet<string>): Promise<UpgradeIssue[]>
/// ```
pub fn vendor_issues(
    _root_1: &str,
    _target_2: &serde_json::Value,
    _target_version_3: &serde_json::Value,
    _direct_4: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "vendorIssues")
}

/// ```typescript
/// callback_167_22(module)
/// ```
pub fn vendor_issues_callback_167_22(
    _module_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_167_22")
}

/// ```typescript
/// directModuleIds(declarations: ReturnType<typeof parseGoMod>): Set<string>
/// ```
pub fn direct_module_ids(
    _declarations_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "directModuleIds")
}

/// ```typescript
/// callback_184_39(entry)
/// ```
pub fn direct_module_ids_callback_184_39(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_184_39")
}

/// ```typescript
/// applies(root: string): Promise<boolean>
/// ```
pub fn go_modules_analyzer_applies(_root_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "applies")
}

/// ```typescript
/// analyze(root: string, target: UpgradeTarget): Promise<UpgradeIssue[]>
/// ```
pub fn go_modules_analyzer_analyze(
    _root_1: &str,
    _target_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "analyze")
}

/// ```typescript
/// callback_217_31(declaration)
/// ```
pub fn go_modules_analyzer_analyze_callback_217_31(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_217_31")
}

/// ```typescript
/// callback_218_63(declaration)
/// ```
pub fn go_modules_analyzer_analyze_callback_218_63(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_218_63")
}

/// ```typescript
/// callback_220_46(entry)
/// ```
pub fn go_modules_analyzer_analyze_callback_220_46(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_220_46")
}

/// ```typescript
/// callback_226_54(rule)
/// ```
pub fn go_modules_analyzer_analyze_callback_226_54(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_226_54")
}

/// ```typescript
/// callback_228_43(entry)
/// ```
pub fn go_modules_analyzer_analyze_callback_228_43(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_228_43")
}
