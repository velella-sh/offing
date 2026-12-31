//! Scaffold for `src/monorepo.ts`.

const SOURCE: &str = "src/monorepo.ts";

/// ```typescript
/// isTable(value: unknown): value is Table
/// ```
pub fn is_table(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isTable")
}

/// ```typescript
/// table(value: unknown): Table
/// ```
pub fn table(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "table")
}

/// ```typescript
/// strings(value: unknown): string[]
/// ```
pub fn strings(_value_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "strings")
}

/// ```typescript
/// callback_38_39(item): item is string
/// ```
pub fn strings_callback_38_39(_item_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_38_39")
}

/// ```typescript
/// document(path: string, parse: (text: string) => unknown): Promise<Table>
/// ```
pub fn document(
    _path_1: &str,
    _parse_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "document")
}

/// ```typescript
/// json(path: string): Promise<Table>
/// ```
pub fn json(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "json")
}

/// ```typescript
/// callback_50_63(text)
/// ```
pub fn json_callback_50_63(_text_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_63")
}

/// ```typescript
/// toml(path: string): Promise<Table>
/// ```
pub fn toml(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "toml")
}

/// ```typescript
/// relativeDirectory(path: string): string | undefined
/// ```
pub fn relative_directory(_path_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "relativeDirectory")
}

/// ```typescript
/// javaScriptPackages(root: string): Promise<Declared[]>
/// ```
pub fn java_script_packages(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "javaScriptPackages")
}

/// ```typescript
/// callback_69_21(directory)
/// ```
pub fn java_script_packages_callback_69_21(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_21")
}

/// ```typescript
/// callback_79_42(key)
/// ```
pub fn java_script_packages_callback_69_21_callback_79_42(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_42")
}

/// ```typescript
/// cargoDependencies(manifest: Table, shared: Table): string[]
/// ```
pub fn cargo_dependencies(
    _manifest_1: &serde_json::Value,
    _shared_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "cargoDependencies")
}

/// ```typescript
/// callback_90_27(section)
/// ```
pub fn cargo_dependencies_callback_90_27(
    _section_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_27")
}

/// ```typescript
/// callback_91_72(key)
/// ```
pub fn cargo_dependencies_callback_90_27_callback_91_72(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_91_72")
}

/// ```typescript
/// callback_92_47([alias, value])
/// ```
pub fn cargo_dependencies_callback_90_27_callback_91_72_callback_92_47(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_47")
}

/// ```typescript
/// cargoPackages(root: string): Promise<Declared[]>
/// ```
pub fn cargo_packages(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "cargoPackages")
}

/// ```typescript
/// callback_107_26(directory): Promise<Declared[]>
/// ```
pub fn cargo_packages_callback_107_26(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "callback_107_26")
}

/// ```typescript
/// goPackages(root: string): Promise<Declared[]>
/// ```
pub fn go_packages(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "goPackages")
}

/// ```typescript
/// callback_119_72(directory)
/// ```
pub fn go_packages_callback_119_72(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_119_72")
}

/// ```typescript
/// callback_121_21(directory): Promise<Declared[]>
/// ```
pub fn go_packages_callback_121_21(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "callback_121_21")
}

/// ```typescript
/// callback_125_57(entry)
/// ```
pub fn go_packages_callback_121_21_callback_125_57(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_125_57")
}

/// ```typescript
/// pythonName(name: string): string
/// ```
pub fn python_name(_name_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "pythonName")
}

/// ```typescript
/// pythonPackages(root: string): Promise<Declared[]>
/// ```
pub fn python_packages(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pythonPackages")
}

/// ```typescript
/// callback_138_17(directory)
/// ```
pub fn python_packages_callback_138_17(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_138_17")
}

/// ```typescript
/// callback_146_57(line)
/// ```
pub fn python_packages_callback_138_17_callback_146_57(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_146_57")
}

/// ```typescript
/// resolvePackages(declared: readonly Declared[]): MonorepoPackage[]
/// ```
pub fn resolve_packages(
    _declared_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "resolvePackages")
}

/// ```typescript
/// callback_157_22(entry)
/// ```
pub fn resolve_packages_callback_157_22(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_22")
}

/// ```typescript
/// callback_157_49(name)
/// ```
pub fn resolve_packages_callback_157_22_callback_157_49(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_49")
}

/// ```typescript
/// callback_162_42(name)
/// ```
pub fn resolve_packages_callback_162_42(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_42")
}

/// ```typescript
/// callback_163_79(target)
/// ```
pub fn resolve_packages_callback_163_79(
    _target_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_163_79")
}

/// ```typescript
/// callback_166_43(left, right)
/// ```
pub fn resolve_packages_callback_166_43(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_43")
}

/// ```typescript
/// callback_167_25(entry)
/// ```
pub fn resolve_packages_callback_167_25(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_167_25")
}

/// ```typescript
/// callback_168_18(entry)
/// ```
pub fn resolve_packages_callback_168_18(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_168_18")
}

/// ```typescript
/// discoverPackages(root: string): Promise<MonorepoPackage[]>
/// ```
pub fn discover_packages(_root_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "discoverPackages")
}

/// ```typescript
/// ownerOf(packages: readonly MonorepoPackage[], path: string): MonorepoPackage | undefined
/// ```
pub fn owner_of(
    _packages_1: &[serde_json::Value],
    _path_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "ownerOf")
}

/// ```typescript
/// affectedDirectories(packages: readonly MonorepoPackage[], owners: readonly string[]): Set<string>
/// ```
pub fn affected_directories(
    _packages_1: &[serde_json::Value],
    _owners_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "affectedDirectories")
}

/// ```typescript
/// annotatePackages(result: ScanResult, packages: readonly MonorepoPackage[]): ScanResult
/// ```
pub fn annotate_packages(
    _result_1: &crate::types::ScanResult,
    _packages_2: &[serde_json::Value],
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "annotatePackages")
}

/// ```typescript
/// callback_207_40(finding)
/// ```
pub fn annotate_packages_callback_207_40(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_207_40")
}

/// ```typescript
/// callback_208_68(usage)
/// ```
pub fn annotate_packages_callback_207_40_callback_208_68(
    _usage_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_208_68")
}

/// ```typescript
/// callback_209_46({ path })
/// ```
pub fn annotate_packages_callback_207_40_callback_209_46(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_46")
}

/// ```typescript
/// callback_212_54(owner)
/// ```
pub fn annotate_packages_callback_207_40_callback_212_54(
    _owner_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_212_54")
}

/// ```typescript
/// callback_215_20(owner)
/// ```
pub fn annotate_packages_callback_207_40_callback_215_20(
    _owner_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_215_20")
}

/// ```typescript
/// withPackages(result: ScanResult): Promise<ScanResult>
/// ```
pub fn with_packages(
    _result_1: &crate::types::ScanResult,
) -> crate::StubResult<crate::types::ScanResult> {
    crate::stub(SOURCE, "withPackages")
}

/// ```typescript
/// selectPackage(result: ScanResult, wanted: string): Promise<ScanResult | string>
/// ```
pub fn select_package(
    _result_1: &crate::types::ScanResult,
    _wanted_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectPackage")
}

/// ```typescript
/// callback_231_19(entry)
/// ```
pub fn select_package_callback_231_19(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_231_19")
}

/// ```typescript
/// callback_231_70(entry)
/// ```
pub fn select_package_callback_231_70(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_231_70")
}

/// ```typescript
/// callback_233_32(entry)
/// ```
pub fn select_package_callback_233_32(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_233_32")
}

/// ```typescript
/// callback_238_71(finding)
/// ```
pub fn select_package_callback_238_71(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_238_71")
}

/// ```typescript
/// packageGroups(findings: readonly Finding[]): { name: string; findings: Finding[] }[]
/// ```
pub fn package_groups(
    _findings_1: &[crate::types::Finding],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "packageGroups")
}

/// ```typescript
/// callback_251_10([name, grouped])
/// ```
pub fn package_groups_callback_251_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_251_10")
}

/// ```typescript
/// callback_252_11(left, right)
/// ```
pub fn package_groups_callback_252_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_252_11")
}
