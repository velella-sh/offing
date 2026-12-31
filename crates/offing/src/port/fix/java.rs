//! Scaffold for `src/fix/java.ts`.

const SOURCE: &str = "src/fix/java.ts";

/// ```typescript
/// rewriteGradle(line: string, target: string): string | undefined
/// ```
pub fn rewrite_gradle(_line_1: &str, _target_2: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "rewriteGradle")
}

/// ```typescript
/// rewriteLine(name: string, line: string, target: string): string | undefined
/// ```
pub fn rewrite_line(
    _name_1: &str,
    _line_2: &str,
    _target_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "rewriteLine")
}

/// ```typescript
/// plan(result, refuse)
/// ```
pub fn plan(
    _result_1: &serde_json::Value,
    _refuse_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// callback_91_59(entry)
/// ```
pub fn plan_callback_91_59(_entry_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_91_59")
}

/// ```typescript
/// callback_95_52([left], [right])
/// ```
pub fn plan_callback_95_52(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_52")
}

/// ```typescript
/// javaTargets(findings: readonly Finding[], refuse: Refuse | undefined): Map<string, Targets>
/// ```
pub fn java_targets(
    _findings_1: &[crate::types::Finding],
    _refuse_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "javaTargets")
}

/// ```typescript
/// planFile(root: string, path: string, { lines, findings }: Targets, refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_file(
    _root_1: &str,
    _path_2: &str,
    _binding_3: &serde_json::Value,
    _refuse_4: Option<&serde_json::Value>,
) -> crate::StubResult<Option<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planFile")
}

/// ```typescript
/// decline(reason: string): undefined
/// ```
pub fn plan_file_decline(_reason_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "decline")
}

/// ```typescript
/// readBuildFile(root: string, path: string): Promise<{ text: string } | { failure: string }>
/// ```
pub fn read_build_file(_root_1: &str, _path_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readBuildFile")
}

/// ```typescript
/// callback_170_55()
/// ```
pub fn read_build_file_callback_170_55() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_170_55")
}

/// ```typescript
/// keepsDeclarations(declarations: readonly Declaration[], parse: (text: string) => Declaration[], text: string, rewritten: ReadonlySet<number>, lines: ReadonlyMap<number, string>): boolean
/// ```
pub fn keeps_declarations(
    _declarations_1: &[serde_json::Value],
    _parse_2: &serde_json::Value,
    _text_3: &str,
    _rewritten_4: &serde_json::Value,
    _lines_5: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "keepsDeclarations")
}

/// ```typescript
/// refuseUnraised(findings: readonly Finding[], context: {
///     name: string;
///     original: readonly string[];
///     rewritten: ReadonlySet<number>;
///     declared: ReadonlySet<number>;
///     lines: ReadonlyMap<number, string>;
///   }, refuse: Refuse | undefined): void
/// ```
pub fn refuse_unraised(
    _findings_1: &[crate::types::Finding],
    _context_2: &serde_json::Value,
    _refuse_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "refuseUnraised")
}

/// ```typescript
/// declaredJdkLines(declarations: readonly Declaration[]): Set<number>
/// ```
pub fn declared_jdk_lines(
    _declarations_1: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declaredJdkLines")
}

/// ```typescript
/// callback_209_25(declaration)
/// ```
pub fn declared_jdk_lines_callback_209_25(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_25")
}

/// ```typescript
/// callback_209_74(declaration)
/// ```
pub fn declared_jdk_lines_callback_209_74(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_209_74")
}

/// ```typescript
/// rewriteDeclaredLines(original: readonly string[], name: string, lines: ReadonlyMap<number, string>, declared: ReadonlySet<number>): { text: string; rewritten: Set<number> }
/// ```
pub fn rewrite_declared_lines(
    _original_1: &[String],
    _name_2: &str,
    _lines_3: &serde_json::Value,
    _declared_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteDeclaredLines")
}

/// ```typescript
/// callback_222_10(line, index)
/// ```
pub fn rewrite_declared_lines_callback_222_10(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_222_10")
}

/// ```typescript
/// expectedDeclarations(declarations: readonly Declaration[], rewritten: ReadonlySet<number>, lines: ReadonlyMap<number, string>): Declaration[]
/// ```
pub fn expected_declarations(
    _declarations_1: &[serde_json::Value],
    _rewritten_2: &serde_json::Value,
    _lines_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "expectedDeclarations")
}

/// ```typescript
/// callback_240_27(declaration)
/// ```
pub fn expected_declarations_callback_240_27(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_240_27")
}

/// ```typescript
/// refusalFor(finding: Finding, name: string, original: readonly string[], rewritten: ReadonlySet<number>, declared: ReadonlySet<number>, lines: ReadonlyMap<number, string>): string | undefined
/// ```
pub fn refusal_for(
    _finding_1: &crate::types::Finding,
    _name_2: &str,
    _original_3: &[String],
    _rewritten_4: &serde_json::Value,
    _declared_5: &serde_json::Value,
    _lines_6: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "refusalFor")
}

/// ```typescript
/// refusalReason(name: string, line: string, target: string): string | undefined
/// ```
pub fn refusal_reason(
    _name_1: &str,
    _line_2: &str,
    _target_3: &str,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "refusalReason")
}

/// ```typescript
/// pomLine(line: string): string | undefined
/// ```
pub fn pom_line(_line_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "pomLine")
}

/// ```typescript
/// gradleLine(line: string): string | undefined
/// ```
pub fn gradle_line(_line_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "gradleLine")
}
