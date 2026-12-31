//! Scaffold for `src/why-red.ts`.

const SOURCE: &str = "src/why-red.ts";

/// ```typescript
/// slug(value: string): string
/// ```
pub fn slug(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "slug")
}

/// ```typescript
/// subject([, name, version])
/// ```
pub fn subject(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "subject")
}

/// ```typescript
/// rule([, name])
/// ```
pub fn rule(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rule")
}

/// ```typescript
/// subject([, command])
/// ```
pub fn subject_2(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "subject")
}

/// ```typescript
/// rule([, command])
/// ```
pub fn rule_2(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rule")
}

/// ```typescript
/// subject([, system, version])
/// ```
pub fn subject_3(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "subject")
}

/// ```typescript
/// rule([, system = "", version = ""])
/// ```
pub fn rule_3(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rule")
}

/// ```typescript
/// subject([, label])
/// ```
pub fn subject_4(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "subject")
}

/// ```typescript
/// rule([, label = ""])
/// ```
pub fn rule_4(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rule")
}

/// ```typescript
/// annotationMessages(contents: string): Message[] | undefined
/// ```
pub fn annotation_messages(_contents_1: &str) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "annotationMessages")
}

/// ```typescript
/// callback_68_23(item: unknown, index)
/// ```
pub fn annotation_messages_callback_68_23(
    _item_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_23")
}

/// ```typescript
/// errorLines(contents: string): Message[]
/// ```
pub fn error_lines(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "errorLines")
}

/// ```typescript
/// callback_78_42(text, index)
/// ```
pub fn error_lines_callback_78_42(
    _text_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_78_42")
}

/// ```typescript
/// quoted(text: string): string
/// ```
pub fn quoted(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "quoted")
}

/// ```typescript
/// redCauses(files: readonly { file: string; contents: string }[], findings: readonly Finding[]): RedCause[]
/// ```
pub fn red_causes(
    _files_1: &[serde_json::Value],
    _findings_2: &[crate::types::Finding],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "redCauses")
}

/// ```typescript
/// callback_111_19({ ruleId })
/// ```
pub fn red_causes_callback_111_19(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_111_19")
}

/// ```typescript
/// callback_112_16({ location })
/// ```
pub fn red_causes_callback_112_16(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_112_16")
}

/// ```typescript
/// readRunEvidence(paths: readonly string[]): Promise<{ file: string; contents: string }[]>
/// ```
pub fn read_run_evidence(_paths_1: &[String]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readRunEvidence")
}

/// ```typescript
/// callback_126_15(file)
/// ```
pub fn read_run_evidence_callback_126_15(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_126_15")
}

/// ```typescript
/// callback_127_43()
/// ```
pub fn read_run_evidence_callback_126_15_callback_127_43() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_127_43")
}

/// ```typescript
/// whyRedText(causes: readonly RedCause[]): string
/// ```
pub fn why_red_text(_causes_1: &[serde_json::Value]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "whyRedText")
}

/// ```typescript
/// callback_142_10({ subject, evidence, declaredAt })
/// ```
pub fn why_red_text_callback_142_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_142_10")
}
