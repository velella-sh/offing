//! Scaffold for `src/merge-confidence.ts`.

const SOURCE: &str = "src/merge-confidence.ts";

/// ```typescript
/// declared(path: string, line: string): Declared | undefined
/// ```
pub fn declared(_path_1: &str, _line_2: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "declared")
}

/// ```typescript
/// addedDeclarations({ path, diff }: FilePatch): Declared[]
/// ```
pub fn added_declarations(
    _binding_1: &crate::types::FilePatch,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "addedDeclarations")
}

/// ```typescript
/// callback_77_41(line)
/// ```
pub fn added_declarations_callback_77_41(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_41")
}

/// ```typescript
/// read(sign: string)
/// ```
pub fn added_declarations_read(_sign_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "read")
}

/// ```typescript
/// callback_79_18(line)
/// ```
pub fn added_declarations_read_callback_79_18(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_18")
}

/// ```typescript
/// callback_79_59(line)
/// ```
pub fn added_declarations_read_callback_79_59(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_79_59")
}

/// ```typescript
/// key(entry: Declared)
/// ```
pub fn added_declarations_key(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "key")
}

/// ```typescript
/// callback_82_27(entry)
/// ```
pub fn added_declarations_callback_82_27(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_27")
}

/// ```typescript
/// npmDependencies(root: string, path: string): Promise<Set<string>>
/// ```
pub fn npm_dependencies(_root_1: &str, _path_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "npmDependencies")
}

/// ```typescript
/// callback_88_46(section)
/// ```
pub fn npm_dependencies_callback_88_46(
    _section_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_46")
}

/// ```typescript
/// targetVersions(root: string, patches: readonly FilePatch[]): Promise<TargetVersion[]>
/// ```
pub fn target_versions(
    _root_1: &str,
    _patches_2: &[crate::types::FilePatch],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "targetVersions")
}

/// ```typescript
/// callback_96_22({ type })
/// ```
pub fn target_versions_callback_96_22(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_22")
}

/// ```typescript
/// callback_98_32({ name })
/// ```
pub fn target_versions_callback_98_32(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_32")
}

/// ```typescript
/// callback_105_43(key)
/// ```
pub fn target_versions_callback_105_43(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_105_43")
}

/// ```typescript
/// purlOf({ type, name }: TargetVersion): string
/// ```
pub fn purl_of(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "purlOf")
}

/// ```typescript
/// versionSignal(target: TargetVersion, asOf: string): VersionSignal
/// ```
pub fn version_signal(
    _target_1: &serde_json::Value,
    _as_of_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "versionSignal")
}

/// ```typescript
/// countable({ url, result }: PublicReceipt): boolean
/// ```
pub fn countable(_binding_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "countable")
}

/// ```typescript
/// callback_137_62(key)
/// ```
pub fn countable_callback_137_62(
    _key_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_137_62")
}

/// ```typescript
/// migrationSignal(rule: string, receipts: readonly PublicReceipt[]): MigrationSignal
/// ```
pub fn migration_signal(
    _rule_1: &str,
    _receipts_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "migrationSignal")
}

/// ```typescript
/// callback_145_42(finding)
/// ```
pub fn migration_signal_callback_145_42(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_145_42")
}

/// ```typescript
/// callback_151_5({ result })
/// ```
pub fn migration_signal_callback_151_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_151_5")
}

/// ```typescript
/// callback_151_44(finding)
/// ```
pub fn migration_signal_callback_151_5_callback_151_44(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_151_44")
}

/// ```typescript
/// callback_161_23({ url })
/// ```
pub fn migration_signal_callback_161_23(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_161_23")
}

/// ```typescript
/// buildMergeConfidence(input: {
///   asOf: string;
///   targets: readonly TargetVersion[];
///   receipt: Receipt;
///   receipts?: readonly PublicReceipt[];
/// }): MergeConfidence
/// ```
pub fn build_merge_confidence(
    _input_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildMergeConfidence")
}

/// ```typescript
/// callback_171_56({ rule })
/// ```
pub fn build_merge_confidence_callback_171_56(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_171_56")
}

/// ```typescript
/// callback_175_33(target)
/// ```
pub fn build_merge_confidence_callback_175_33(
    _target_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_175_33")
}

/// ```typescript
/// callback_176_27(rule)
/// ```
pub fn build_merge_confidence_callback_176_27(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_176_27")
}

/// ```typescript
/// escape(value: string)
/// ```
pub fn escape(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "escape")
}

/// ```typescript
/// versionRow(signal: VersionSignal): string
/// ```
pub fn version_row(_signal_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "versionRow")
}

/// ```typescript
/// migrationRow(signal: MigrationSignal, index: string): string
/// ```
pub fn migration_row(_signal_1: &serde_json::Value, _index_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "migrationRow")
}

/// ```typescript
/// callback_195_52(url, i)
/// ```
pub fn migration_row_callback_195_52(
    _url_1: &serde_json::Value,
    _i_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_195_52")
}

/// ```typescript
/// table(header: string[], rows: string[]): string
/// ```
pub fn table(_header_1: &[String], _rows_2: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "table")
}

/// ```typescript
/// callback_206_62()
/// ```
pub fn table_callback_206_62() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_206_62")
}

/// ```typescript
/// renderMergeConfidence(signals: MergeConfidence): string
/// ```
pub fn render_merge_confidence(_signals_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderMergeConfidence")
}

/// ```typescript
/// callback_221_34(signal)
/// ```
pub fn render_merge_confidence_callback_221_34(
    _signal_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_221_34")
}
