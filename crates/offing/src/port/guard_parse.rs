//! Scaffold for `src/guard-parse.ts`.

const SOURCE: &str = "src/guard-parse.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn guard_usage_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// checkableVersion(version: string | undefined): string | undefined
/// ```
pub fn checkable_version(_version_1: Option<&str>) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "checkableVersion")
}

/// ```typescript
/// isRegistrySpec(spec: string): boolean
/// ```
pub fn is_registry_spec(_spec_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRegistrySpec")
}

/// ```typescript
/// splitScopedSpec(spec: string): NpmSpec | undefined
/// ```
pub fn split_scoped_spec(_spec_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "splitScopedSpec")
}

/// ```typescript
/// splitUnscopedSpec(spec: string): NpmSpec
/// ```
pub fn split_unscoped_spec(_spec_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "splitUnscopedSpec")
}

/// ```typescript
/// isNpmVersion(version: string | undefined): boolean
/// ```
pub fn is_npm_version(_version_1: Option<&str>) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isNpmVersion")
}

/// ```typescript
/// splitNpmSpec(spec: string): NpmSpec | undefined
/// ```
pub fn split_npm_spec(_spec_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "splitNpmSpec")
}

/// ```typescript
/// parseNpmPackage(spec: string): GuardPackage | undefined
/// ```
pub fn parse_npm_package(_spec_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseNpmPackage")
}

/// ```typescript
/// acceptsVerb(command: string, expected: string, value: string): boolean
/// ```
pub fn accepts_verb(
    _command_1: &str,
    _expected_2: &str,
    _value_3: &str,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "acceptsVerb")
}

/// ```typescript
/// managerValueFlags(command: string): ReadonlySet<string>
/// ```
pub fn manager_value_flags(_command_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "managerValueFlags")
}

/// ```typescript
/// callback_240_68(flag)
/// ```
pub fn manager_value_flags_callback_240_68(
    _flag_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_240_68")
}

/// ```typescript
/// parsePythonPackage(spec: string): GuardPackage | undefined
/// ```
pub fn parse_python_package(_spec_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parsePythonPackage")
}

/// ```typescript
/// requirementOperand(argument: string): string | undefined
/// ```
pub fn requirement_operand(_argument_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "requirementOperand")
}

/// ```typescript
/// requirementFile(operand: string, base: string): string
/// ```
pub fn requirement_file(_operand_1: &str, _base_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "requirementFile")
}

/// ```typescript
/// requirementLines(path: string): string[]
/// ```
pub fn requirement_lines(_path_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "requirementLines")
}

/// ```typescript
/// callback_273_12(line)
/// ```
pub fn requirement_lines_callback_273_12(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_273_12")
}

/// ```typescript
/// readRequirements(path: string, seen: Set<string>): GuardPackage[]
/// ```
pub fn read_requirements(
    _path_1: &str,
    _seen_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readRequirements")
}

/// ```typescript
/// flagArgs(flag: string, following: string | undefined, python: boolean, flags: ReadonlySet<string>, base: string): GuardArgument[]
/// ```
pub fn flag_args(
    _flag_1: &str,
    _following_2: Option<&str>,
    _python_3: bool,
    _flags_4: &serde_json::Value,
    _base_5: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "flagArgs")
}

/// ```typescript
/// uvDirectory(args: readonly string[]): string
/// ```
pub fn uv_directory(_args_1: &[String]) -> crate::StubResult<String> {
    crate::stub(SOURCE, "uvDirectory")
}

/// ```typescript
/// parseInstall(command: string, args: readonly string[]): GuardRequest
/// ```
pub fn parse_install(_command_1: &str, _args_2: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseInstall")
}

/// ```typescript
/// expectedVerb(command: string, expected: string, value = ""): GuardUsageError
/// ```
pub fn expected_verb(
    _command_1: &str,
    _expected_2: &str,
    _value_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "expectedVerb")
}
