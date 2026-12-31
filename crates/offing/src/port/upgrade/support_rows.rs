//! Scaffold for `src/upgrade/support-rows.ts`.

const SOURCE: &str = "src/upgrade/support-rows.ts";

/// ```typescript
/// identityOf(purl: string): string
/// ```
pub fn identity_of(_purl_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "identityOf")
}

/// ```typescript
/// hashText(value: string): string
/// ```
pub fn hash_text(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "hashText")
}

/// ```typescript
/// rowContent(row: CompatibilityRow, subject: string, subjectRange: VersRange, requirements: readonly CompiledRequirement[]): string
/// ```
pub fn row_content(
    _row_1: &serde_json::Value,
    _subject_2: &str,
    _subject_range_3: &serde_json::Value,
    _requirements_4: &[serde_json::Value],
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rowContent")
}

/// ```typescript
/// callback_67_32({ purl, range })
/// ```
pub fn row_content_callback_67_32(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_67_32")
}

/// ```typescript
/// compileRow(row: CompatibilityRow, subject: string): ActiveRow
/// ```
pub fn compile_row(
    _row_1: &serde_json::Value,
    _subject_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compileRow")
}

/// ```typescript
/// callback_87_41(requirement)
/// ```
pub fn compile_row_callback_87_41(
    _requirement_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_87_41")
}

/// ```typescript
/// supersession(rows: readonly ActiveRow[]): { superseded: Set<ActiveRow>; rejected: Set<ActiveRow> }
/// ```
pub fn supersession(_rows_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "supersession")
}

/// ```typescript
/// callback_107_7(target)
/// ```
pub fn supersession_callback_107_7(
    _target_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_7")
}

/// ```typescript
/// callback_111_43(target)
/// ```
pub fn supersession_callback_111_43(
    _target_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_43")
}

/// ```typescript
/// inEffect(row: CompatibilityRow, asOf: string): boolean
/// ```
pub fn in_effect(_row_1: &serde_json::Value, _as_of_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "inEffect")
}

/// ```typescript
/// admitted(entry: ActiveRow, filter: RowFilter): boolean
/// ```
pub fn admitted(
    _entry_1: &serde_json::Value,
    _filter_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "admitted")
}

/// ```typescript
/// groupBySubject(tables: readonly CompatibilityTable[], scope: string): { grouped: Map<string, ActiveRow[]>; tableSubjects: Set<string> }
/// ```
pub fn group_by_subject(
    _tables_1: &[serde_json::Value],
    _scope_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "groupBySubject")
}

/// ```typescript
/// callback_138_36(table)
/// ```
pub fn group_by_subject_callback_138_36(
    _table_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_138_36")
}

/// ```typescript
/// compileRows(tables: readonly CompatibilityTable[], filter: RowFilter): CompiledRows
/// ```
pub fn compile_rows(
    _tables_1: &[serde_json::Value],
    _filter_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "compileRows")
}

/// ```typescript
/// callback_154_32(entry)
/// ```
pub fn compile_rows_callback_154_32(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_154_32")
}

/// ```typescript
/// callback_155_17(left, right)
/// ```
pub fn compile_rows_callback_155_17(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_155_17")
}

/// ```typescript
/// applicableRows(rowsBySubject: ReadonlyMap<string, ActiveRow[]>, subject: string, version: string): ActiveRow[]
/// ```
pub fn applicable_rows(
    _rows_by_subject_1: &serde_json::Value,
    _subject_2: &str,
    _version_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "applicableRows")
}

/// ```typescript
/// callback_167_62(row)
/// ```
pub fn applicable_rows_callback_167_62(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_167_62")
}

/// ```typescript
/// callback_168_38(row)
/// ```
pub fn applicable_rows_callback_168_38(
    _row_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_168_38")
}
