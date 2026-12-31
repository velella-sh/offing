//! Scaffold for `src/usage/parsers.ts`.

const SOURCE: &str = "src/usage/parsers.ts";

/// ```typescript
/// parsedUsages(file: SourceFile, contents: string, contracts: readonly SourceUsageContract[]): Promise<(Map<string, SourceUsage[]> & { analysisCapped?: boolean }) | undefined>
/// ```
pub fn parsed_usages(
    _file_1: &serde_json::Value,
    _contents_2: &str,
    _contracts_3: &[crate::types::SourceUsageContract],
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parsedUsages")
}

/// ```typescript
/// analyzeGuardSymbols(path: string, source: string): Promise<GuardSymbols | undefined>
/// ```
pub fn analyze_guard_symbols(
    _path_1: &str,
    _source_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "analyzeGuardSymbols")
}
