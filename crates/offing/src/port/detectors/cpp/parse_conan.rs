//! Scaffold for `src/detectors/cpp/parse-conan.ts`.

const SOURCE: &str = "src/detectors/cpp/parse-conan.ts";

/// ```typescript
/// requirement(raw: string): { name: string; value: string } | undefined
/// ```
pub fn requirement(_raw_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "requirement")
}

/// ```typescript
/// declarationAt(reference: { name: string; value: string }, line: number): ConanRequirementDeclaration
/// ```
pub fn declaration_at(
    _reference_1: &serde_json::Value,
    _line_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declarationAt")
}

/// ```typescript
/// parseConanfileTxt(contents: string): ConanDeclaration[]
/// ```
pub fn parse_conanfile_txt(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseConanfileTxt")
}

/// ```typescript
/// resumeTripleString(line: string, state: PythonState, index: number): number | undefined
/// ```
pub fn resume_triple_string(
    _line_1: &str,
    _state_2: &serde_json::Value,
    _index_3: f64,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "resumeTripleString")
}

/// ```typescript
/// stripStringPrefix(code: string): { code: string; prefix: string }
/// ```
pub fn strip_string_prefix(_code_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "stripStringPrefix")
}

/// ```typescript
/// readQuotedLiteral(line: string, start: number, quote: string, raw: boolean): { value: string; next: number } | undefined
/// ```
pub fn read_quoted_literal(
    _line_1: &str,
    _start_2: f64,
    _quote_3: &str,
    _raw_4: bool,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readQuotedLiteral")
}

/// ```typescript
/// scanPythonLine(line: string, state: PythonState): ScannedLine | undefined
/// ```
pub fn scan_python_line(
    _line_1: &str,
    _state_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "scanPythonLine")
}

/// ```typescript
/// literalsIn(expression: string): number[] | undefined
/// ```
pub fn literals_in(_expression_1: &str) -> crate::StubResult<Option<Vec<f64>>> {
    crate::stub(SOURCE, "literalsIn")
}

/// ```typescript
/// firstArgument(args: string): string | undefined
/// ```
pub fn first_argument(_args_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "firstArgument")
}

/// ```typescript
/// closingParenthesis(code: string, open: number): number | undefined
/// ```
pub fn closing_parenthesis(_code_1: &str, _open_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "closingParenthesis")
}

/// ```typescript
/// pushRequirements(declarations: ConanDeclaration[], scanned: ScannedLine, indices: readonly number[], line: number): void
/// ```
pub fn push_requirements(
    _declarations_1: &[serde_json::Value],
    _scanned_2: &serde_json::Value,
    _indices_3: &[f64],
    _line_4: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "pushRequirements")
}

/// ```typescript
/// readAssignmentRequirements(declarations: ConanDeclaration[], scanned: ScannedLine, line: number): void
/// ```
pub fn read_assignment_requirements(
    _declarations_1: &[serde_json::Value],
    _scanned_2: &serde_json::Value,
    _line_3: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readAssignmentRequirements")
}

/// ```typescript
/// readCallRequirements(declarations: ConanDeclaration[], scanned: ScannedLine, line: number): void
/// ```
pub fn read_call_requirements(
    _declarations_1: &[serde_json::Value],
    _scanned_2: &serde_json::Value,
    _line_3: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readCallRequirements")
}

/// ```typescript
/// parseConanfilePy(contents: string): ConanDeclaration[]
/// ```
pub fn parse_conanfile_py(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseConanfilePy")
}
