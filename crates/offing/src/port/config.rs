//! Scaffold for `src/config.ts`.

const SOURCE: &str = "src/config.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn config_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// validateConfig(raw: unknown, filePath = CONFIG_FILE_NAME): OffingConfig
/// ```
pub fn validate_config(
    _raw_1: &serde_json::Value,
    _file_path_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "validateConfig")
}

/// ```typescript
/// callback_87_50(key)
/// ```
pub fn validate_config_callback_87_50(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_50")
}

/// ```typescript
/// callback_101_62(value)
/// ```
pub fn validate_config_callback_101_62(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_62")
}

/// ```typescript
/// callback_102_77(value)
/// ```
pub fn validate_config_callback_102_77(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_102_77")
}

/// ```typescript
/// callback_105_82(value)
/// ```
pub fn validate_config_callback_105_82(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_105_82")
}

/// ```typescript
/// callback_108_103(value)
/// ```
pub fn validate_config_callback_108_103(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_108_103")
}

/// ```typescript
/// parseAction(value: unknown, filePath: string): Pick<OffingConfig, "action">
/// ```
pub fn parse_action(
    _value_1: &serde_json::Value,
    _file_path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseAction")
}

/// ```typescript
/// callback_133_32(message)
/// ```
pub fn parse_action_callback_133_32(
    _message_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_133_32")
}

/// ```typescript
/// parseCooldown(value: unknown, filePath: string): Pick<OffingConfig, "cooldown">
/// ```
pub fn parse_cooldown(
    _value_1: &serde_json::Value,
    _file_path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseCooldown")
}

/// ```typescript
/// parseAutopilot(value: unknown, filePath: string): Pick<OffingConfig, "autopilot">
/// ```
pub fn parse_autopilot(
    _value_1: &serde_json::Value,
    _file_path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseAutopilot")
}

/// ```typescript
/// parseKubeSetting(value: unknown, filePath: string): Pick<OffingConfig, "kubeVersion">
/// ```
pub fn parse_kube_setting(
    _value_1: &serde_json::Value,
    _file_path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseKubeSetting")
}

/// ```typescript
/// supportDeclaration(item: unknown, invalid: (reason: string) => ConfigError): SupportDeclaration
/// ```
pub fn support_declaration(
    _item_1: &serde_json::Value,
    _invalid_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "supportDeclaration")
}

/// ```typescript
/// callback_179_81(key)
/// ```
pub fn support_declaration_callback_179_81(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_179_81")
}

/// ```typescript
/// parseSupport(value: unknown, filePath: string): Pick<OffingConfig, "support">
/// ```
pub fn parse_support(
    _value_1: &serde_json::Value,
    _file_path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseSupport")
}

/// ```typescript
/// invalid(reason: string)
/// ```
pub fn parse_support_invalid(_reason_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "invalid")
}

/// ```typescript
/// callback_193_31(item: unknown)
/// ```
pub fn parse_support_callback_193_31(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_193_31")
}

/// ```typescript
/// parseSelfHostedLabels(value: unknown, filePath: string): Pick<OffingConfig, "selfHostedLabels">
/// ```
pub fn parse_self_hosted_labels(
    _value_1: &serde_json::Value,
    _file_path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseSelfHostedLabels")
}

/// ```typescript
/// callback_201_40(label)
/// ```
pub fn parse_self_hosted_labels_callback_201_40(
    _label_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_201_40")
}

/// ```typescript
/// parsePullRequests(value: unknown, filePath: string): Pick<OffingConfig, "pullRequests">
/// ```
pub fn parse_pull_requests(
    _value_1: &serde_json::Value,
    _file_path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parsePullRequests")
}

/// ```typescript
/// callback_206_54(key, expected)
/// ```
pub fn parse_pull_requests_callback_206_54(
    _key_1: &serde_json::Value,
    _expected_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_206_54")
}

/// ```typescript
/// parseFleetParent(value: unknown, filePath: string): Pick<OffingConfig, "extends">
/// ```
pub fn parse_fleet_parent(
    _value_1: &serde_json::Value,
    _file_path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseFleetParent")
}

/// ```typescript
/// policyObject<T extends object>(raw: unknown, keys: readonly string[], location: string): Partial<T>
/// ```
pub fn policy_object(
    _raw_1: &serde_json::Value,
    _keys_2: &[String],
    _location_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "policyObject")
}

/// ```typescript
/// callback_224_41(key)
/// ```
pub fn policy_object_callback_224_41(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_224_41")
}

/// ```typescript
/// nonblank(value: unknown): value is string
/// ```
pub fn nonblank(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "nonblank")
}

/// ```typescript
/// validPolicyScope(value: { path?: string; ecosystem?: string }): boolean
/// ```
pub fn valid_policy_scope(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "validPolicyScope")
}

/// ```typescript
/// parsePolicyRule(value: unknown, location: string): PolicyRule
/// ```
pub fn parse_policy_rule(
    _value_1: &serde_json::Value,
    _location_2: &str,
) -> crate::StubResult<crate::types::PolicyRule> {
    crate::stub(SOURCE, "parsePolicyRule")
}

/// ```typescript
/// parsePolicyException(value: unknown, location: string): PolicyException
/// ```
pub fn parse_policy_exception(
    _value_1: &serde_json::Value,
    _location_2: &str,
) -> crate::StubResult<crate::types::PolicyException> {
    crate::stub(SOURCE, "parsePolicyException")
}

/// ```typescript
/// parsePolicy(value: unknown, filePath: string): Pick<OffingConfig, "policy">
/// ```
pub fn parse_policy(
    _value_1: &serde_json::Value,
    _file_path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parsePolicy")
}

/// ```typescript
/// callback_293_34(rule, index)
/// ```
pub fn parse_policy_callback_293_34(
    _rule_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_293_34")
}

/// ```typescript
/// callback_294_45(entry, index)
/// ```
pub fn parse_policy_callback_294_45(
    _entry_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_294_45")
}

/// ```typescript
/// parseAliases<T>(record: Record<string, unknown>, keys: readonly string[], parse: (value: unknown) => T | undefined): T | undefined
/// ```
pub fn parse_aliases(
    _record_1: &serde_json::Value,
    _keys_2: &[String],
    _parse_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseAliases")
}

/// ```typescript
/// callback_306_19(key)
/// ```
pub fn parse_aliases_callback_306_19(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_306_19")
}

/// ```typescript
/// callback_306_66(value)
/// ```
pub fn parse_aliases_callback_306_66(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_306_66")
}

/// ```typescript
/// parseFailOn(raw: unknown, filePath: string): (Severity | "none") | undefined
/// ```
pub fn parse_fail_on(
    _raw_1: &serde_json::Value,
    _file_path_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseFailOn")
}

/// ```typescript
/// parseDataVersion(raw: unknown, filePath: string): string | undefined
/// ```
pub fn parse_data_version(
    _raw_1: &serde_json::Value,
    _file_path_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "parseDataVersion")
}

/// ```typescript
/// emptyPath(filePath)
/// ```
pub fn empty_path(_file_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "emptyPath")
}

/// ```typescript
/// badItem(filePath)
/// ```
pub fn bad_item(_file_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "badItem")
}

/// ```typescript
/// badShape(filePath)
/// ```
pub fn bad_shape(_file_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "badShape")
}

/// ```typescript
/// emptyPath(filePath)
/// ```
pub fn empty_path_2(_file_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "emptyPath")
}

/// ```typescript
/// badItem(filePath)
/// ```
pub fn bad_item_2(_file_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "badItem")
}

/// ```typescript
/// badShape(filePath)
/// ```
pub fn bad_shape_2(_file_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "badShape")
}

/// ```typescript
/// emptyPath(filePath)
/// ```
pub fn empty_path_3(_file_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "emptyPath")
}

/// ```typescript
/// badItem(filePath)
/// ```
pub fn bad_item_3(_file_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "badItem")
}

/// ```typescript
/// badShape(filePath)
/// ```
pub fn bad_shape_3(_file_path_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "badShape")
}

/// ```typescript
/// parseAutoMerge(value: unknown, filePath: string): Pick<OffingConfig, "autoMerge">
/// ```
pub fn parse_auto_merge(
    _value_1: &serde_json::Value,
    _file_path_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseAutoMerge")
}

/// ```typescript
/// parsePathList(raw: unknown, filePath: string, problems: PathListProblems): string[] | undefined
/// ```
pub fn parse_path_list(
    _raw_1: &serde_json::Value,
    _file_path_2: &str,
    _problems_3: &serde_json::Value,
) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "parsePathList")
}

/// ```typescript
/// callback_365_16(item)
/// ```
pub fn parse_path_list_callback_365_16(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_365_16")
}

/// ```typescript
/// callback_368_18(item)
/// ```
pub fn parse_path_list_callback_368_18(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_368_18")
}

/// ```typescript
/// findConfigFile(startDir: string): Promise<string | undefined>
/// ```
pub fn find_config_file(_start_dir_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "findConfigFile")
}

/// ```typescript
/// loadConfig(targetPath?: string): Promise<OffingConfig | undefined>
/// ```
pub fn load_config(_target_path_1: Option<&str>) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "loadConfig")
}

/// ```typescript
/// callback_446_53(path)
/// ```
pub fn load_config_callback_446_53(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_446_53")
}

/// ```typescript
/// escapeRegExp(text: string): string
/// ```
pub fn escape_reg_exp(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escapeRegExp")
}

/// ```typescript
/// patternToRegExp(pattern: string): RegExp
/// ```
pub fn pattern_to_reg_exp(_pattern_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "patternToRegExp")
}

/// ```typescript
/// callback_468_20(segment, index)
/// ```
pub fn pattern_to_reg_exp_callback_468_20(
    _segment_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_468_20")
}

/// ```typescript
/// callback_475_12(character)
/// ```
pub fn pattern_to_reg_exp_callback_468_20_callback_475_12(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_475_12")
}

/// ```typescript
/// matchesIgnorePattern(patterns: readonly string[], filePath: string): boolean
/// ```
pub fn matches_ignore_pattern(
    _patterns_1: &[String],
    _file_path_2: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matchesIgnorePattern")
}

/// ```typescript
/// callback_487_41(pattern)
/// ```
pub fn matches_ignore_pattern_callback_487_41(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_487_41")
}

/// ```typescript
/// callback_490_29(pattern)
/// ```
pub fn matches_ignore_pattern_callback_490_29(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_490_29")
}

/// ```typescript
/// applyIgnore(result: ScanResult, patterns: readonly string[]): ScanResult
/// ```
pub fn apply_ignore(
    _result_1: &crate::types::ScanResult,
    _patterns_2: &[String],
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "applyIgnore")
}

/// ```typescript
/// callback_497_41(pattern)
/// ```
pub fn apply_ignore_callback_497_41(
    _pattern_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_497_41")
}

/// ```typescript
/// isIgnored(path: string)
/// ```
pub fn apply_ignore_is_ignored(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "isIgnored")
}

/// ```typescript
/// callback_501_43(finding)
/// ```
pub fn apply_ignore_callback_501_43(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_501_43")
}

/// ```typescript
/// callback_507_44(path)
/// ```
pub fn apply_ignore_callback_507_44(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_507_44")
}

/// ```typescript
/// callback_508_58(path)
/// ```
pub fn apply_ignore_callback_508_58(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_508_58")
}

/// ```typescript
/// callback_513_5({ subject, requires })
/// ```
pub fn apply_ignore_callback_513_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_513_5")
}
