//! Scaffold for `src/fix/codemods/packages/coordinates.ts`.

const SOURCE: &str = "src/fix/codemods/packages/coordinates.ts";

/// ```typescript
/// coordinates(purl: string): string
/// ```
pub fn coordinates(_purl_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "coordinates")
}

/// ```typescript
/// swapFor(rule: RegistryV2Rule | undefined, to: string): Swap | undefined
/// ```
pub fn swap_for(
    _rule_1: Option<&serde_json::Value>,
    _to_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "swapFor")
}

/// ```typescript
/// escape(value: string): string
/// ```
pub fn escape(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escape")
}

/// ```typescript
/// blank(value: string): string
/// ```
pub fn blank(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "blank")
}

/// ```typescript
/// lineAt(source: string, line: number): { text: string; start: number }
/// ```
pub fn line_at(_source_1: &str, _line_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lineAt")
}

/// ```typescript
/// callback_75_31(total, value)
/// ```
pub fn line_at_callback_75_31(
    _total_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_31")
}

/// ```typescript
/// renameOnLine(source: string, line: number, pattern: RegExp, to: string): Edit[]
/// ```
pub fn rename_on_line(
    _source_1: &str,
    _line_2: f64,
    _pattern_3: &serde_json::Value,
    _to_4: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "renameOnLine")
}

/// ```typescript
/// callback_83_42(match)
/// ```
pub fn rename_on_line_callback_83_42(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_83_42")
}

/// ```typescript
/// pomEdits(source: string, { from, to }: Swap): Edit[] | string
/// ```
pub fn pom_edits(
    _source_1: &str,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pomEdits")
}

/// ```typescript
/// tag(name: string, value: string)
/// ```
pub fn pom_edits_tag(_name_1: &str, _value_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "tag")
}

/// ```typescript
/// gradleEdits(source: string, line: number, { from, to }: Swap): Edit[] | string
/// ```
pub fn gradle_edits(
    _source_1: &str,
    _line_2: f64,
    _binding_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gradleEdits")
}

/// ```typescript
/// nugetEdits(source: string, line: number, { from, to }: Swap): Edit[] | string
/// ```
pub fn nuget_edits(
    _source_1: &str,
    _line_2: f64,
    _binding_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "nugetEdits")
}

/// ```typescript
/// attribute(name: string)
/// ```
pub fn nuget_edits_attribute(_name_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "attribute")
}

/// ```typescript
/// gemEdits(source: string, line: number, { from, to, vers }: Swap): Edit[] | string
/// ```
pub fn gem_edits(
    _source_1: &str,
    _line_2: f64,
    _binding_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "gemEdits")
}

/// ```typescript
/// goImports(root: string, directory: string, { from, to }: Swap): Promise<Change[] | string>
/// ```
pub fn go_imports(
    _root_1: &str,
    _directory_2: &str,
    _binding_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "goImports")
}

/// ```typescript
/// include(language)
/// ```
pub fn go_imports_include(_language_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}

/// ```typescript
/// callback_158_21(prefix)
/// ```
pub fn go_imports_callback_158_21(
    _prefix_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_158_21")
}

/// ```typescript
/// callback_162_59(match)
/// ```
pub fn go_imports_callback_162_59(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_59")
}

/// ```typescript
/// goChanges(root: string, path: string, source: string, line: number, swap: Swap)
/// ```
pub fn go_changes(
    _root_1: &str,
    _path_2: &str,
    _source_3: &str,
    _line_4: f64,
    _swap_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "goChanges")
}

/// ```typescript
/// callback_192_56(entry)
/// ```
pub fn go_changes_callback_192_56(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_192_56")
}

/// ```typescript
/// lockRefusal(root: string, path: string): Promise<string | undefined>
/// ```
pub fn lock_refusal(_root_1: &str, _path_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "lockRefusal")
}

/// ```typescript
/// callback_219_29(entry)
/// ```
pub fn lock_refusal_callback_219_29(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_219_29")
}

/// ```typescript
/// changesFor(root: string, finding: Finding, swap: Swap): Promise<Change[] | string>
/// ```
pub fn changes_for(
    _root_1: &str,
    _finding_2: &crate::types::Finding,
    _swap_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "changesFor")
}

/// ```typescript
/// planCoordinateReplacements(result: ScanResult, refuse: Refuse | undefined): Promise<FilePatch[]>
/// ```
pub fn plan_coordinate_replacements(
    _result_1: &crate::types::ScanResult,
    _refuse_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planCoordinateReplacements")
}

/// ```typescript
/// callback_255_19({ id })
/// ```
pub fn plan_coordinate_replacements_callback_255_19(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_255_19")
}

/// ```typescript
/// callback_272_29([path, group])
/// ```
pub fn plan_coordinate_replacements_callback_272_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_272_29")
}
