//! Scaffold for `src/test-runners/detect.ts`.

const SOURCE: &str = "src/test-runners/detect.ts";

/// ```typescript
/// isObject(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_object(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isObject")
}

/// ```typescript
/// parseManifest(text: string | undefined): Record<string, unknown> | undefined
/// ```
pub fn parse_manifest(_text_1: Option<&str>) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseManifest")
}

/// ```typescript
/// selectNodeTool(manifest: Record<string, unknown>, files: Set<string>): NodeTool | undefined
/// ```
pub fn select_node_tool(
    _manifest_1: &serde_json::Value,
    _files_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "selectNodeTool")
}

/// ```typescript
/// callback_48_53(tool)
/// ```
pub fn select_node_tool_callback_48_53(
    _tool_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_53")
}

/// ```typescript
/// callback_49_39(tool)
/// ```
pub fn select_node_tool_callback_49_39(
    _tool_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_39")
}

/// ```typescript
/// hasNodeLock(tool: NodeTool, files: Set<string>): boolean
/// ```
pub fn has_node_lock(
    _tool_1: &serde_json::Value,
    _files_2: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hasNodeLock")
}

/// ```typescript
/// lockedInstallArgs(tool: NodeTool, packageManager: unknown): string[]
/// ```
pub fn locked_install_args(
    _tool_1: &serde_json::Value,
    _package_manager_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "lockedInstallArgs")
}

/// ```typescript
/// addNode(plan: TestPlan, files: Set<string>, manifest: Record<string, unknown> | undefined): void
/// ```
pub fn add_node(
    _plan_1: &serde_json::Value,
    _files_2: &serde_json::Value,
    _manifest_3: Option<&serde_json::Value>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addNode")
}

/// ```typescript
/// callback_76_5(kind)
/// ```
pub fn add_node_callback_76_5(_kind_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_76_5")
}

/// ```typescript
/// pinnedRequirements(text: string | undefined): boolean
/// ```
pub fn pinned_requirements(_text_1: Option<&str>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "pinnedRequirements")
}

/// ```typescript
/// callback_94_10(line)
/// ```
pub fn pinned_requirements_callback_94_10(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_10")
}

/// ```typescript
/// callback_96_47(line)
/// ```
pub fn pinned_requirements_callback_96_47(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_47")
}

/// ```typescript
/// pythonTool(root: string, files: Set<string>): Promise<"tox" | "pytest" | undefined>
/// ```
pub fn python_tool(
    _root_1: &str,
    _files_2: &serde_json::Value,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "pythonTool")
}

/// ```typescript
/// addPython(plan: TestPlan, root: string, files: Set<string>, platform: NodeJS.Platform): Promise<void>
/// ```
pub fn add_python(
    _plan_1: &serde_json::Value,
    _root_2: &str,
    _files_3: &serde_json::Value,
    _platform_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addPython")
}

/// ```typescript
/// addCompiled(plan: TestPlan, files: Set<string>, platform: NodeJS.Platform): void
/// ```
pub fn add_compiled(
    _plan_1: &serde_json::Value,
    _files_2: &serde_json::Value,
    _platform_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addCompiled")
}

/// ```typescript
/// addDotnet(plan: TestPlan, files: Set<string>): void
/// ```
pub fn add_dotnet(
    _plan_1: &serde_json::Value,
    _files_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addDotnet")
}

/// ```typescript
/// callback_149_39(file)
/// ```
pub fn add_dotnet_callback_149_39(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_149_39")
}

/// ```typescript
/// callback_150_68(file)
/// ```
pub fn add_dotnet_callback_150_68(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_150_68")
}

/// ```typescript
/// detectTestPlan(root: string, platform = process.platform): Promise<TestPlan>
/// ```
pub fn detect_test_plan(
    _root_1: &str,
    _platform_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "detectTestPlan")
}

/// ```typescript
/// callback_162_70()
/// ```
pub fn detect_test_plan_callback_162_70() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_70")
}

/// ```typescript
/// callback_164_40(entry)
/// ```
pub fn detect_test_plan_callback_164_40(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_164_40")
}

/// ```typescript
/// callback_164_71(entry)
/// ```
pub fn detect_test_plan_callback_164_71(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_164_71")
}

/// ```typescript
/// selectTestPlan(root: string, configured: readonly Readonly<Command>[] = [], platform = process.platform): Promise<TestPlan>
/// ```
pub fn select_test_plan(
    _root_1: &str,
    _configured_2: Option<&[serde_json::Value]>,
    _platform_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "selectTestPlan")
}

/// ```typescript
/// callback_182_27([executable, ...args])
/// ```
pub fn select_test_plan_callback_182_27(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_182_27")
}
