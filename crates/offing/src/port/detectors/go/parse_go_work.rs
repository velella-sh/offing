//! Scaffold for `src/detectors/go/parse-go-work.ts`.

const SOURCE: &str = "src/detectors/go/parse-go-work.ts";

/// ```typescript
/// blockName(code: string): "use" | "replace" | undefined
/// ```
pub fn block_name(_code_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "blockName")
}

/// ```typescript
/// workLine(code: string, line: number, state: WorkState): GoWorkDeclaration | undefined
/// ```
pub fn work_line(
    _code_1: &str,
    _line_2: f64,
    _state_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "workLine")
}

/// ```typescript
/// goWorkUses(contents: string): string[]
/// ```
pub fn go_work_uses(_contents_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "goWorkUses")
}

/// ```typescript
/// callback_62_78(match)
/// ```
pub fn go_work_uses_callback_62_78(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_62_78")
}

/// ```typescript
/// callback_63_73(match)
/// ```
pub fn go_work_uses_callback_63_73(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_63_73")
}

/// ```typescript
/// callback_64_36(line)
/// ```
pub fn go_work_uses_callback_64_36(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_36")
}

/// ```typescript
/// parseGoWork(contents: string): GoWorkDeclaration[]
/// ```
pub fn parse_go_work(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseGoWork")
}
