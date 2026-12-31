//! Scaffold for `src/test-runners/consumer.ts`.

const SOURCE: &str = "src/test-runners/consumer.ts";

/// ```typescript
/// refused(message: string): never
/// ```
pub fn refused(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "refused")
}

/// ```typescript
/// checkTree(root: string): Promise<void>
/// ```
pub fn check_tree(_root_1: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "checkTree")
}

/// ```typescript
/// callback_39_48(entry)
/// ```
pub fn check_tree_callback_39_48(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_48")
}

/// ```typescript
/// checkedProfile(tests: readonly Step[]): Profile
/// ```
pub fn checked_profile(_tests_1: &[serde_json::Value]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "checkedProfile")
}

/// ```typescript
/// callback_45_40({ tool })
/// ```
pub fn checked_profile_callback_45_40(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_40")
}

/// ```typescript
/// offlineSetup(step: Step): Command
/// ```
pub fn offline_setup(_step_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "offlineSetup")
}

/// ```typescript
/// pinnedTest(step: Step): Command
/// ```
pub fn pinned_test(_step_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pinnedTest")
}

/// ```typescript
/// nodeManager(steps: readonly Step[]): "pnpm" | "yarn" | undefined
/// ```
pub fn node_manager(_steps_1: &[serde_json::Value]) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "nodeManager")
}

/// ```typescript
/// callback_69_18({ tool })
/// ```
pub fn node_manager_callback_69_18(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_18")
}

/// ```typescript
/// callback_70_18({ tool, command })
/// ```
pub fn node_manager_callback_70_18(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_70_18")
}

/// ```typescript
/// corepackCommands(commands: readonly Command[], manager: ReturnType<typeof nodeManager>): Command[]
/// ```
pub fn corepack_commands(
    _commands_1: &[serde_json::Value],
    _manager_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "corepackCommands")
}

/// ```typescript
/// callback_75_23(command)
/// ```
pub fn corepack_commands_callback_75_23(
    _command_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_23")
}

/// ```typescript
/// plannedCommands(tree: string, configured: readonly Command[], steps: readonly Step[], tests: readonly Step[])
/// ```
pub fn planned_commands(
    _tree_1: &str,
    _configured_2: &[serde_json::Value],
    _steps_3: &[serde_json::Value],
    _tests_4: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plannedCommands")
}

/// ```typescript
/// callback_88_39({ kind })
/// ```
pub fn planned_commands_callback_88_39(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_39")
}

/// ```typescript
/// callback_89_84()
/// ```
pub fn planned_commands_callback_89_84() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_84")
}

/// ```typescript
/// executePlan(tree: string, profile: Profile, commands: readonly Command[], setup: readonly Command[], deadline: number, filter?: TestLogFilter): Promise<Run[]>
/// ```
pub fn execute_plan(
    _tree_1: &str,
    _profile_2: &serde_json::Value,
    _commands_3: &[serde_json::Value],
    _setup_4: &[serde_json::Value],
    _deadline_5: f64,
    _filter_6: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "executePlan")
}

/// ```typescript
/// callback_115_11(argv, output)
/// ```
pub fn execute_plan_callback_115_11(
    _argv_1: &serde_json::Value,
    _output_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_115_11")
}

/// ```typescript
/// prepareContainerTestRun(tree: string, filter?: TestLogFilter): Promise<{ config: ReturnType<typeof parseAutopilotConfig>; run(deadline: number): Promise<ContainerTestResult[]> }>
/// ```
pub fn prepare_container_test_run(
    _tree_1: &str,
    _filter_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "prepareContainerTestRun")
}

/// ```typescript
/// callback_143_30({ kind })
/// ```
pub fn prepare_container_test_run_callback_143_30(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_143_30")
}

/// ```typescript
/// run(deadline: number)
/// ```
pub fn prepare_container_test_run_run(_deadline_1: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// runInCheckout(tree: string)
/// ```
pub fn run_in_checkout(_tree_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runInCheckout")
}

/// ```typescript
/// callback_160_30({ command, attempts, flaky })
/// ```
pub fn run_in_checkout_callback_160_30(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_160_30")
}

/// ```typescript
/// callback_162_18({ name })
/// ```
pub fn run_in_checkout_callback_160_30_callback_162_18(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_162_18")
}

/// ```typescript
/// callback_166_24({ attempts })
/// ```
pub fn run_in_checkout_callback_166_24(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_166_24")
}

/// ```typescript
/// runContainerTests(root: string)
/// ```
pub fn run_container_tests(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runContainerTests")
}

/// ```typescript
/// callback_173_75(tree)
/// ```
pub fn run_container_tests_callback_173_75(
    _tree_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_173_75")
}
