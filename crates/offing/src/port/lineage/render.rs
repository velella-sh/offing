//! Scaffold for `src/lineage/render.ts`.

const SOURCE: &str = "src/lineage/render.ts";

/// ```typescript
/// inline(value: string): string
/// ```
pub fn inline(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "inline")
}

/// ```typescript
/// location(link: { path: string; line: number; repository?: string }): string
/// ```
pub fn location(_link_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "location")
}

/// ```typescript
/// linkLabel(link: LineageLink): string
/// ```
pub fn link_label(_link_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "linkLabel")
}

/// ```typescript
/// details(link: LineageLink): string
/// ```
pub fn details(_link_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "details")
}

/// ```typescript
/// chainEvidence(chain: ImageChain, target: number): string
/// ```
pub fn chain_evidence(_chain_1: &serde_json::Value, _target_2: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "chainEvidence")
}

/// ```typescript
/// visit(index: number): void
/// ```
pub fn chain_evidence_visit(_index_1: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "visit")
}

/// ```typescript
/// childrenOf(chain: ImageChain): Map<number, number[]>
/// ```
pub fn children_of(_chain_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "childrenOf")
}

/// ```typescript
/// renderChain(chain: ImageChain): string[]
/// ```
pub fn render_chain(_chain_1: &serde_json::Value) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "renderChain")
}

/// ```typescript
/// tree(index: number, indentation: string): void
/// ```
pub fn render_chain_tree(_index_1: f64, _indentation_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "tree")
}

/// ```typescript
/// renderLineageText(result: ImageLineage): string
/// ```
pub fn render_lineage_text(_result_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderLineageText")
}

/// ```typescript
/// callback_86_28(chain)
/// ```
pub fn render_lineage_text_callback_86_28(
    _chain_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_28")
}

/// ```typescript
/// renderLineageMermaid(result: ImageLineage): string
/// ```
pub fn render_lineage_mermaid(_result_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderLineageMermaid")
}
