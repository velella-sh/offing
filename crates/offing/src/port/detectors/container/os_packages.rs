//! Scaffold for `src/detectors/container/os-packages.ts`.

const SOURCE: &str = "src/detectors/container/os-packages.ts";

/// ```typescript
/// commands(script: string, base: number): Word[][]
/// ```
pub fn commands(_script_1: &str, _base_2: f64) -> crate::StubResult<Vec<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "commands")
}

/// ```typescript
/// packageOf(manager: Manager, word: string): { name: string; version?: string } | undefined
/// ```
pub fn package_of(
    _manager_1: &serde_json::Value,
    _word_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "packageOf")
}

/// ```typescript
/// commandInstalls(words: readonly Word[], logical: LogicalLine): InstallLine[]
/// ```
pub fn command_installs(
    _words_1: &[serde_json::Value],
    _logical_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "commandInstalls")
}

/// ```typescript
/// callback_85_33({ text })
/// ```
pub fn command_installs_callback_85_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_85_33")
}

/// ```typescript
/// runInstalls(logical: LogicalLine): InstallLine[]
/// ```
pub fn run_installs(_logical_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "runInstalls")
}

/// ```typescript
/// callback_111_72(words)
/// ```
pub fn run_installs_callback_111_72(
    _words_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_72")
}

/// ```typescript
/// imageDistribution(image: ImageReference): Distribution | undefined
/// ```
pub fn image_distribution(
    _image_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "imageDistribution")
}

/// ```typescript
/// stageImage(stages: readonly DockerfileStage[], line: number): ImageReference | undefined
/// ```
pub fn stage_image(
    _stages_1: &[serde_json::Value],
    _line_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "stageImage")
}

/// ```typescript
/// callback_130_42(candidate)
/// ```
pub fn stage_image_callback_130_42(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_130_42")
}

/// ```typescript
/// claimRelease(distribution: Distribution, value: string): string | undefined
/// ```
pub fn claim_release(
    _distribution_1: &serde_json::Value,
    _value_2: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "claimRelease")
}

/// ```typescript
/// callback_139_78(row)
/// ```
pub fn claim_release_callback_139_78(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_139_78")
}

/// ```typescript
/// imageRelease(image: ImageReference, distribution: Distribution): string | undefined
/// ```
pub fn image_release(
    _image_1: &serde_json::Value,
    _distribution_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "imageRelease")
}

/// ```typescript
/// packagePurl(distribution: Distribution, name: string): string
/// ```
pub fn package_purl(
    _distribution_1: &serde_json::Value,
    _name_2: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "packagePurl")
}

/// ```typescript
/// groupBy<T>(items: readonly T[], key: (item: T) => string): Map<string, T[]>
/// ```
pub fn group_by(
    _items_1: &[serde_json::Value],
    _key_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "groupBy")
}

/// ```typescript
/// loadDistributionData(): Promise<DistributionData>
/// ```
pub fn load_distribution_data() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadDistributionData")
}

/// ```typescript
/// callback_178_66(rule)
/// ```
pub fn load_distribution_data_callback_178_66(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_178_66")
}

/// ```typescript
/// callback_179_60(claim)
/// ```
pub fn load_distribution_data_callback_179_60(
    _claim_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_179_60")
}

/// ```typescript
/// claimVerdict(data: DistributionData, distribution: Distribution, facts: Omit<PackageFacts, "purl" | "distribution">, name: string)
/// ```
pub fn claim_verdict(
    _data_1: &serde_json::Value,
    _distribution_2: &serde_json::Value,
    _facts_3: &serde_json::Value,
    _name_4: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "claimVerdict")
}

/// ```typescript
/// distributionRule(rules: DistributionRules, distribution: Distribution, name: string, version: string): RegistryV2Rule | undefined
/// ```
pub fn distribution_rule(
    _rules_1: &serde_json::Value,
    _distribution_2: &serde_json::Value,
    _name_3: &str,
    _version_4: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "distributionRule")
}

/// ```typescript
/// callback_200_59(rule)
/// ```
pub fn distribution_rule_callback_200_59(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_200_59")
}

/// ```typescript
/// judgeInstall(install: InstallLine, image: ImageReference | undefined, path: string, data: DistributionData, results: PackageResults): void
/// ```
pub fn judge_install(
    _install_1: &serde_json::Value,
    _image_2: Option<&serde_json::Value>,
    _path_3: &str,
    _data_4: &serde_json::Value,
    _results_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "judgeInstall")
}

/// ```typescript
/// judgeDockerfilePackages(contents: string, path: string, data: DistributionData): PackageResults
/// ```
pub fn judge_dockerfile_packages(
    _contents_1: &str,
    _path_2: &str,
    _data_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "judgeDockerfilePackages")
}

/// ```typescript
/// unknownInstalled(path: string, names: readonly string[], total: number): DetectorUnclassifiedReference
/// ```
pub fn unknown_installed(
    _path_1: &str,
    _names_2: &[String],
    _total_3: f64,
) -> crate::StubResult<crate::types::DetectorUnclassifiedReference> {
    crate::stub(SOURCE, "unknownInstalled")
}

/// ```typescript
/// installedFinding(rule: RegistryV2Rule, item: InstalledPackage): DetectorFinding
/// ```
pub fn installed_finding(
    _rule_1: &serde_json::Value,
    _item_2: &serde_json::Value,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "installedFinding")
}

/// ```typescript
/// installedClaim(claimed: Omit<DetectorFinding, "id" | "location">, item: InstalledPackage): DetectorFinding
/// ```
pub fn installed_claim(
    _claimed_1: &serde_json::Value,
    _item_2: &serde_json::Value,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "installedClaim")
}

/// ```typescript
/// installedSystem(osRelease: RootfsOsRelease | undefined): InstalledSystem | undefined
/// ```
pub fn installed_system(
    _os_release_1: Option<&serde_json::Value>,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "installedSystem")
}

/// ```typescript
/// judgeInstalled(item: InstalledPackage, system: InstalledSystem | undefined, data: DistributionData): DetectorFinding | null | undefined
/// ```
pub fn judge_installed(
    _item_1: &serde_json::Value,
    _system_2: Option<&serde_json::Value>,
    _data_3: &serde_json::Value,
) -> crate::StubResult<Option<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "judgeInstalled")
}

/// ```typescript
/// judgeInstalledPackages(database: RootfsPackageDatabase, osRelease: RootfsOsRelease | undefined, data: DistributionData): PackageResults
/// ```
pub fn judge_installed_packages(
    _database_1: &serde_json::Value,
    _os_release_2: Option<&serde_json::Value>,
    _data_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "judgeInstalledPackages")
}

/// ```typescript
/// callback_336_59(item)
/// ```
pub fn judge_installed_packages_callback_336_59(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_336_59")
}
