//! Scaffold for `src/usage/binding-budget.ts`.

const SOURCE: &str = "src/usage/binding-budget.ts";

/// ```typescript
/// addBinding(binding: ImportBinding): boolean
/// ```
pub fn binding_budget_add_binding(_binding_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "addBinding")
}

/// ```typescript
/// addAlias(alias: AliasCapture<Node>): void
/// ```
pub fn binding_budget_add_alias(_alias_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addAlias")
}

/// ```typescript
/// addCallee(node: Node): void
/// ```
pub fn binding_budget_add_callee(_node_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addCallee")
}

/// ```typescript
/// usageAnalysisSkip(path: string): string
/// ```
pub fn usage_analysis_skip(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "usageAnalysisSkip")
}

/// ```typescript
/// noteCappedUsage(skips: string[] | undefined, path: string, capped: boolean | undefined): void
/// ```
pub fn note_capped_usage(
    _skips_1: Option<&[String]>,
    _path_2: &str,
    _capped_3: Option<bool>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "noteCappedUsage")
}
