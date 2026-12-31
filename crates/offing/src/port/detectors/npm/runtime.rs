//! Scaffold for `src/detectors/npm/runtime.ts`.

const SOURCE: &str = "src/detectors/npm/runtime.ts";

/// ```typescript
/// callback_32_5({ value, line }: { value: string; line: number })
/// ```
pub fn callback_32_5(_binding_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_5")
}

/// ```typescript
/// manifestRuntimeDeclarations(path: string, contents: string, manifest: PackageManifest): RuntimeDeclaration[]
/// ```
pub fn manifest_runtime_declarations(
    _path_1: &str,
    _contents_2: &str,
    _manifest_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "manifestRuntimeDeclarations")
}

/// ```typescript
/// declarationFinding(root: string, declaration: RuntimeDeclaration, rule: NodeRule, detectedMajor: number): DetectorFinding
/// ```
pub fn declaration_finding(
    _root_1: &str,
    _declaration_2: &serde_json::Value,
    _rule_3: &serde_json::Value,
    _detected_major_4: f64,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "declarationFinding")
}

/// ```typescript
/// runtimeDeclarations(root: string, project: NpmProject | undefined, unclassified: DetectorUnclassifiedReference[]): Promise<RuntimeDeclaration[]>
/// ```
pub fn runtime_declarations(
    _root_1: &str,
    _project_2: Option<&serde_json::Value>,
    _unclassified_3: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "runtimeDeclarations")
}

/// ```typescript
/// toolRuntimeDeclarations(root: string, directory: string, unclassified: DetectorUnclassifiedReference[]): Promise<RuntimeDeclaration[]>
/// ```
pub fn tool_runtime_declarations(
    _root_1: &str,
    _directory_2: &str,
    _unclassified_3: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "toolRuntimeDeclarations")
}

/// ```typescript
/// runtimeFindings(root: string, project: NpmProject | undefined, nodeRules: readonly NodeRule[], context: RuntimeRuleContext<NodeRule>, seen: Set<string>, unclassified: DetectorUnclassifiedReference[]): Promise<DetectorFinding[]>
/// ```
pub fn runtime_findings(
    _root_1: &str,
    _project_2: Option<&serde_json::Value>,
    _node_rules_3: &[serde_json::Value],
    _context_4: &serde_json::Value,
    _seen_5: &serde_json::Value,
    _unclassified_6: &[crate::types::DetectorUnclassifiedReference],
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "runtimeFindings")
}

/// ```typescript
/// judgeRuntimeDeclarations(root: string, declarations: readonly RuntimeDeclaration[], nodeRules: readonly NodeRule[], context: RuntimeRuleContext<NodeRule>, seen: Set<string>): DetectorFinding[]
/// ```
pub fn judge_runtime_declarations(
    _root_1: &str,
    _declarations_2: &[serde_json::Value],
    _node_rules_3: &[serde_json::Value],
    _context_4: &serde_json::Value,
    _seen_5: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "judgeRuntimeDeclarations")
}
