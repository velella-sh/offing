//! Scaffold for `src/migration-packet.ts`.

const SOURCE: &str = "src/migration-packet.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn migration_packet_validation_error_new(
    _message_1: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// isNonEmptyString(value: unknown): value is string
/// ```
pub fn is_non_empty_string(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isNonEmptyString")
}

/// ```typescript
/// isLocation(value: unknown): value is SourceLocation
/// ```
pub fn is_location(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isLocation")
}

/// ```typescript
/// callback_83_5(item)
/// ```
pub fn is_location_callback_83_5(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_83_5")
}

/// ```typescript
/// isSource(value: unknown): value is EvidenceSource
/// ```
pub fn is_source(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isSource")
}

/// ```typescript
/// isUsage(value: unknown): value is SourceUsage
/// ```
pub fn is_usage(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isUsage")
}

/// ```typescript
/// isGuidance(value: unknown): value is MigrationGuidance
/// ```
pub fn is_guidance(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isGuidance")
}

/// ```typescript
/// callback_121_23(step)
/// ```
pub fn is_guidance_callback_121_23(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_121_23")
}

/// ```typescript
/// callback_133_7(command)
/// ```
pub fn is_guidance_callback_133_7(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_133_7")
}

/// ```typescript
/// isUpgradeLine(value: unknown): value is UpgradePathLine
/// ```
pub fn is_upgrade_line(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isUpgradeLine")
}

/// ```typescript
/// isUpgradePath(value: unknown): value is UpgradePath
/// ```
pub fn is_upgrade_path(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isUpgradePath")
}

/// ```typescript
/// isFinding(value: unknown): value is Finding
/// ```
pub fn is_finding(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isFinding")
}

/// ```typescript
/// isStepTargets(value: unknown): value is MigrationStep["targets"]
/// ```
pub fn is_step_targets(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isStepTargets")
}

/// ```typescript
/// isMigrationStep(value: unknown): value is MigrationStep
/// ```
pub fn is_migration_step(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isMigrationStep")
}

/// ```typescript
/// isVerification(value: unknown): value is VerificationCommand
/// ```
pub fn is_verification(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isVerification")
}

/// ```typescript
/// stepsMatchAffectedFiles(steps: readonly MigrationStep[], affectedFiles: readonly string[]): boolean
/// ```
pub fn steps_match_affected_files(
    _steps_1: &[serde_json::Value],
    _affected_files_2: &[String],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "stepsMatchAffectedFiles")
}

/// ```typescript
/// callback_198_51(path)
/// ```
pub fn steps_match_affected_files_callback_198_51(
    _path_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_198_51")
}

/// ```typescript
/// verificationCommandsUnique(verification: readonly VerificationCommand[]): boolean
/// ```
pub fn verification_commands_unique(
    _verification_1: &[serde_json::Value],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "verificationCommandsUnique")
}

/// ```typescript
/// hasPacketMetadata(value: Record<string, unknown>): value is Record<string, unknown> & { generatedAt: string; repositoryRoot: string; finding: Finding }
/// ```
pub fn has_packet_metadata(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasPacketMetadata")
}

/// ```typescript
/// hasPacketScope(value: Record<string, unknown>): value is Record<string, unknown> & {
///   affectedFiles: string[];
///   usages: SourceUsage[];
///   constraints: string[];
///   sources: EvidenceSource[];
/// }
/// ```
pub fn has_packet_scope(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasPacketScope")
}

/// ```typescript
/// evidenceMatchesFinding(value: {
///   finding: Finding;
///   usages: SourceUsage[];
///   sources: EvidenceSource[];
///   affectedFiles: string[];
/// }): boolean
/// ```
pub fn evidence_matches_finding(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "evidenceMatchesFinding")
}

/// ```typescript
/// callback_253_66(usage)
/// ```
pub fn evidence_matches_finding_callback_253_66(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_253_66")
}

/// ```typescript
/// callback_254_10(left, right)
/// ```
pub fn evidence_matches_finding_callback_254_10(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_254_10")
}

/// ```typescript
/// hasPacketPlan(value: Record<string, unknown>, affectedFiles: readonly string[]): value is Record<string, unknown> & { steps: MigrationStep[]; verification: VerificationCommand[] }
/// ```
pub fn has_packet_plan(
    _value_1: &serde_json::Value,
    _affected_files_2: &[String],
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasPacketPlan")
}

/// ```typescript
/// assertMigrationPacket(value: unknown): asserts value is MigrationPacket
/// ```
pub fn assert_migration_packet(_value_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "assertMigrationPacket")
}

/// ```typescript
/// validateMigrationPacket(value: unknown): MigrationPacket
/// ```
pub fn validate_migration_packet(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "validateMigrationPacket")
}

/// ```typescript
/// affectedFiles(finding: Finding): string[]
/// ```
pub fn affected_files(_finding_1: &crate::types::Finding) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "affectedFiles")
}

/// ```typescript
/// callback_311_76(usage)
/// ```
pub fn affected_files_callback_311_76(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_311_76")
}

/// ```typescript
/// callback_312_5(left, right)
/// ```
pub fn affected_files_callback_312_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_312_5")
}

/// ```typescript
/// constraintsFor(finding: Finding, pinned: PinnedRuntimes): string[]
/// ```
pub fn constraints_for(
    _finding_1: &crate::types::Finding,
    _pinned_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "constraintsFor")
}

/// ```typescript
/// callback_330_16(value): value is string
/// ```
pub fn constraints_for_callback_330_16(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_330_16")
}

/// ```typescript
/// migrationSteps(finding: Finding, paths: string[], usagePaths: string[]): MigrationStep[]
/// ```
pub fn migration_steps(
    _finding_1: &crate::types::Finding,
    _paths_2: &[String],
    _usage_paths_3: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "migrationSteps")
}

/// ```typescript
/// callback_340_7(step): MigrationStep
/// ```
pub fn migration_steps_callback_340_7(
    _step_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_340_7")
}

/// ```typescript
/// stepsFor(finding: Finding, paths: string[]): MigrationStep[]
/// ```
pub fn steps_for(
    _finding_1: &crate::types::Finding,
    _paths_2: &[String],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "stepsFor")
}

/// ```typescript
/// callback_378_61(usage)
/// ```
pub fn steps_for_callback_378_61(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_378_61")
}

/// ```typescript
/// callback_378_100(left, right)
/// ```
pub fn steps_for_callback_378_100(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_378_100")
}

/// ```typescript
/// verificationFor(finding: Finding): VerificationCommand[]
/// ```
pub fn verification_for(
    _finding_1: &crate::types::Finding,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "verificationFor")
}

/// ```typescript
/// callback_417_35(command)
/// ```
pub fn verification_for_callback_417_35(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_417_35")
}

/// ```typescript
/// lowerBound(rule: RegistryV2Rule): { scheme: string; version: string | undefined } | undefined
/// ```
pub fn lower_bound(_rule_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "lowerBound")
}

/// ```typescript
/// callback_423_40(constraint)
/// ```
pub fn lower_bound_callback_423_40(
    _constraint_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_423_40")
}

/// ```typescript
/// lineFor(rule: RegistryV2Rule, today: string): UpgradePathLine | undefined
/// ```
pub fn line_for(
    _rule_1: &serde_json::Value,
    _today_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "lineFor")
}

/// ```typescript
/// safeLowerBound(rule: RegistryV2Rule): ReturnType<typeof lowerBound>
/// ```
pub fn safe_lower_bound(_rule_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "safeLowerBound")
}

/// ```typescript
/// laterRules(rule: RegistryV2Rule, rules: readonly RegistryV2Rule[], start: { scheme: string; version: string }): LaterRule[]
/// ```
pub fn later_rules(
    _rule_1: &serde_json::Value,
    _rules_2: &[serde_json::Value],
    _start_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "laterRules")
}

/// ```typescript
/// callback_474_5(left, right)
/// ```
pub fn later_rules_callback_474_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_474_5")
}

/// ```typescript
/// startingLine(rule: RegistryV2Rule, today: string): UpgradePathLine
/// ```
pub fn starting_line(
    _rule_1: &serde_json::Value,
    _today_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "startingLine")
}

/// ```typescript
/// walkLaterLines(later: readonly LaterRule[], today: string): { skipped: UpgradePathLine[]; target?: UpgradePath["target"] }
/// ```
pub fn walk_later_lines(
    _later_1: &[serde_json::Value],
    _today_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "walkLaterLines")
}

/// ```typescript
/// planUpgradePath(finding: Finding, rules: readonly RegistryV2Rule[], today: string): UpgradePath | undefined
/// ```
pub fn plan_upgrade_path(
    _finding_1: &crate::types::Finding,
    _rules_2: &[serde_json::Value],
    _today_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "planUpgradePath")
}

/// ```typescript
/// planUpgradePathForRule(ruleId: string, rules: readonly RegistryV2Rule[], today: string): UpgradePath | undefined
/// ```
pub fn plan_upgrade_path_for_rule(
    _rule_id_1: &str,
    _rules_2: &[serde_json::Value],
    _today_3: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "planUpgradePathForRule")
}

/// ```typescript
/// callback_531_27(candidate)
/// ```
pub fn plan_upgrade_path_for_rule_callback_531_27(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_531_27")
}

/// ```typescript
/// createMigrationPacket(result: ScanResult, findingId: string, rules: readonly RegistryV2Rule[] = [], pinned: PinnedRuntimes = {}): MigrationPacket
/// ```
pub fn create_migration_packet(
    _result_1: &crate::types::ScanResult,
    _finding_id_2: &str,
    _rules_3: Option<&[serde_json::Value]>,
    _pinned_4: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createMigrationPacket")
}

/// ```typescript
/// callback_553_40(candidate)
/// ```
pub fn create_migration_packet_callback_553_40(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_553_40")
}
