//! Scaffold for `src/setup.ts`.

const SOURCE: &str = "src/setup.ts";

/// ```typescript
/// file()
/// ```
pub fn file() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "file")
}

/// ```typescript
/// file()
/// ```
pub fn file_2() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "file")
}

/// ```typescript
/// file()
/// ```
pub fn file_3() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "file")
}

/// ```typescript
/// file()
/// ```
pub fn file_4() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "file")
}

/// ```typescript
/// file()
/// ```
pub fn file_5() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "file")
}

/// ```typescript
/// file(found)
/// ```
pub fn file_6(_found_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "file")
}

/// ```typescript
/// file()
/// ```
pub fn file_7() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "file")
}

/// ```typescript
/// file(found)
/// ```
pub fn file_8(_found_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "file")
}

/// ```typescript
/// file()
/// ```
pub fn file_9() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "file")
}

/// ```typescript
/// exists(path: string): Promise<boolean>
/// ```
pub fn exists(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "exists")
}

/// ```typescript
/// callback_132_35()
/// ```
pub fn exists_callback_132_35() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_132_35")
}

/// ```typescript
/// skillInstallArgs(agent: string): string[]
/// ```
pub fn skill_install_args(_agent_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "skillInstallArgs")
}

/// ```typescript
/// skillInstallCommand(agent: string): string
/// ```
pub fn skill_install_command(_agent_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "skillInstallCommand")
}

/// ```typescript
/// defaultSkillInstallRunner(args: string[], options: { cwd: string }): { status: number | null; stdout: string; stderr: string }
/// ```
pub fn default_skill_install_runner(
    _args_1: &[String],
    _options_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "defaultSkillInstallRunner")
}

/// ```typescript
/// planSetup(rootInput: string): Promise<SetupPlan>
/// ```
pub fn plan_setup(_root_input_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "planSetup")
}

/// ```typescript
/// callback_169_33()
/// ```
pub fn plan_setup_callback_169_33() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_169_33")
}

/// ```typescript
/// applySetup(rootInput: string, plan: SetupPlan): Promise<string[]>
/// ```
pub fn apply_setup(
    _root_input_1: &str,
    _plan_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "applySetup")
}

/// ```typescript
/// installSetupSkills(plan: SetupPlan, options: { cwd?: string; run?: SkillInstallRunner } = {}): SetupSkillInstallResult
/// ```
pub fn install_setup_skills(
    _plan_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "installSetupSkills")
}
