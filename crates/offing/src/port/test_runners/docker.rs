//! Scaffold for `src/test-runners/docker.ts`.

const SOURCE: &str = "src/test-runners/docker.ts";

/// ```typescript
/// connectDocker(config: string, maxBuffer = captureLimit)
/// ```
pub fn connect_docker(
    _config_1: &str,
    _max_buffer_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "connectDocker")
}

/// ```typescript
/// callback_33_36()
/// ```
pub fn connect_docker_callback_33_36() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_33_36")
}

/// ```typescript
/// callback_34_12(args: string[], signal?: AbortSignal)
/// ```
pub fn connect_docker_callback_34_12(
    _args_1: &[String],
    _signal_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_12")
}

/// ```typescript
/// prepareImage(docker: Docker, profile: Profile, dockerfile: string, image: string = profiles[profile].image): Promise<string>
/// ```
pub fn prepare_image(
    _docker_1: &serde_json::Value,
    _profile_2: &serde_json::Value,
    _dockerfile_3: &str,
    _image_4: Option<&str>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "prepareImage")
}

/// ```typescript
/// callback_53_7()
/// ```
pub fn prepare_image_callback_53_7() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_7")
}

/// ```typescript
/// callback_59_34()
/// ```
pub fn prepare_image_callback_59_34() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_34")
}

/// ```typescript
/// archiveTree(root: string): Promise<Buffer>
/// ```
pub fn archive_tree(_root_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "archiveTree")
}

/// ```typescript
/// dockerArgs(name: string, image: string): string[]
/// ```
pub fn docker_args(_name_1: &str, _image_2: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "dockerArgs")
}

/// ```typescript
/// dockerExecArgs(name: string, command: Command, attempt?: 1 | 2): string[]
/// ```
pub fn docker_exec_args(
    _name_1: &str,
    _command_2: &serde_json::Value,
    _attempt_3: Option<f64>,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "dockerExecArgs")
}

/// ```typescript
/// commandFailure(error: unknown): { exitCode: number; stdout: Buffer; stderr: Buffer } | null
/// ```
pub fn command_failure(
    _error_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "commandFailure")
}

/// ```typescript
/// captureReports(docker: Docker, name: string, signal: AbortSignal): Promise<string[] | undefined>
/// ```
pub fn capture_reports(
    _docker_1: &serde_json::Value,
    _name_2: &str,
    _signal_3: &serde_json::Value,
) -> crate::StubResult<Option<Vec<String>>> {
    crate::stub(SOURCE, "captureReports")
}

/// ```typescript
/// callback_177_51()
/// ```
pub fn capture_reports_callback_177_51() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_177_51")
}

/// ```typescript
/// callback_183_20(report)
/// ```
pub fn capture_reports_callback_183_20(
    _report_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_183_20")
}

/// ```typescript
/// executeCommand(docker: Docker, name: string, command: Command, output: CommandOutput, attempt?: 1 | 2)
/// ```
pub fn execute_command(
    _docker_1: &serde_json::Value,
    _name_2: &str,
    _command_3: &serde_json::Value,
    _output_4: &serde_json::Value,
    _attempt_5: Option<f64>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "executeCommand")
}

/// ```typescript
/// callback_189_5({ stdout, stderr })
/// ```
pub fn execute_command_callback_189_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_189_5")
}

/// ```typescript
/// callback_190_5(error: unknown)
/// ```
pub fn execute_command_callback_190_5(
    _error_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_190_5")
}

/// ```typescript
/// sandbox(docker: Docker, image: string, source: Buffer, setup: readonly Command[] = []): ContainerExecutor
/// ```
pub fn sandbox(
    _docker_1: &serde_json::Value,
    _image_2: &str,
    _source_3: &serde_json::Value,
    _setup_4: Option<&[serde_json::Value]>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "sandbox")
}

/// ```typescript
/// callback_212_10(command, output, collectReports, attempt)
/// ```
pub fn sandbox_callback_212_10(
    _command_1: &serde_json::Value,
    _output_2: &serde_json::Value,
    _collect_reports_3: &serde_json::Value,
    _attempt_4: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_212_10")
}

/// ```typescript
/// callback_220_39()
/// ```
pub fn sandbox_callback_212_10_callback_220_39() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_220_39")
}

/// ```typescript
/// callback_232_51(report)
/// ```
pub fn sandbox_callback_212_10_callback_232_51(
    _report_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_232_51")
}

/// ```typescript
/// callback_234_80()
/// ```
pub fn sandbox_callback_212_10_callback_234_80() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_234_80")
}

/// ```typescript
/// pinnedDockerRunner(docker: Docker, kubernetesRecipe?: () => Promise<string>)
/// ```
pub fn pinned_docker_runner(
    _docker_1: &serde_json::Value,
    _kubernetes_recipe_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pinnedDockerRunner")
}

/// ```typescript
/// images(): ReadonlyMap<string, string>
/// ```
pub fn pinned_docker_runner_images() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "images")
}

/// ```typescript
/// prepare(profile: Profile, root: string, { image: pinnedImage, setup }: { image?: string; setup?: readonly Command[] } = {}): Promise<ContainerExecutor>
/// ```
pub fn pinned_docker_runner_prepare(
    _profile_1: &serde_json::Value,
    _root_2: &str,
    _binding_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "prepare")
}
