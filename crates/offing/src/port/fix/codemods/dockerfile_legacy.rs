//! Scaffold for `src/fix/codemods/dockerfile-legacy.ts`.

const SOURCE: &str = "src/fix/codemods/dockerfile-legacy.ts";

/// ```typescript
/// lineEnding(line: string): string
/// ```
pub fn line_ending(_line_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "lineEnding")
}

/// ```typescript
/// parseMaintainer(line: string): { indent: string; value: string } | { reason: string }
/// ```
pub fn parse_maintainer(_line_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseMaintainer")
}

/// ```typescript
/// parseLegacyEnv(line: string): { indent: string; key: string; value: string } | { reason: string }
/// ```
pub fn parse_legacy_env(_line_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseLegacyEnv")
}

/// ```typescript
/// rewrite(line: string, ruleId: string): Rewrite
/// ```
pub fn rewrite(_line_1: &str, _rule_id_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewrite")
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
/// callback_90_51([left], [right])
/// ```
pub fn plan_callback_90_51(
    _binding_1: &serde_json::Value,
    _binding_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_51")
}

/// ```typescript
/// legacyTargets(findings: readonly Finding[], refuse: Refuse | undefined): Map<string, Map<number, Target>>
/// ```
pub fn legacy_targets(
    _findings_1: &[crate::types::Finding],
    _refuse_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "legacyTargets")
}

/// ```typescript
/// planFile(root: string, path: string, lines: ReadonlyMap<number, Target>, refuse: Refuse | undefined): Promise<FilePatch | undefined>
/// ```
pub fn plan_file(
    _root_1: &str,
    _path_2: &str,
    _lines_3: &serde_json::Value,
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
/// rewriteInstructions(original: readonly string[], lines: ReadonlyMap<number, Target>): { text: string; refusals: Map<number, string> }
/// ```
pub fn rewrite_instructions(
    _original_1: &[String],
    _lines_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewriteInstructions")
}

/// ```typescript
/// callback_152_10(line, index)
/// ```
pub fn rewrite_instructions_callback_152_10(
    _line_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_152_10")
}
