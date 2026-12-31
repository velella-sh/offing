//! Scaffold for `src/commands/release-gate.ts`.

const SOURCE: &str = "src/commands/release-gate.ts";

/// ```typescript
/// attestationTrust(values: ReturnType<typeof readReleaseArgs>["values"]): AttestationTrust | undefined
/// ```
pub fn attestation_trust(
    _values_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "attestationTrust")
}

/// ```typescript
/// readReleaseArgs(args: string[])
/// ```
pub fn read_release_args(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readReleaseArgs")
}

/// ```typescript
/// releaseInputArgs(values: ReturnType<typeof readReleaseArgs>["values"], positionals: readonly string[]): Pick<Parsed, "target" | "kind" | "trust"> | string
/// ```
pub fn release_input_args(
    _values_1: &serde_json::Value,
    _positionals_2: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "releaseInputArgs")
}

/// ```typescript
/// callback_52_67(value)
/// ```
pub fn release_input_args_callback_52_67(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_52_67")
}

/// ```typescript
/// callback_57_5(value)
/// ```
pub fn release_input_args_callback_57_5(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_5")
}

/// ```typescript
/// releaseFormat(values: ReturnType<typeof readReleaseArgs>["values"]): Parsed["format"] | { error: string }
/// ```
pub fn release_format(_values_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "releaseFormat")
}

/// ```typescript
/// parseReleaseArgs(args: string[]): Promise<Parsed | string>
/// ```
pub fn parse_release_args(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseReleaseArgs")
}

/// ```typescript
/// evaluate(parsed: Parsed): Promise<GateDecision>
/// ```
pub fn evaluate(_parsed_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "evaluate")
}

/// ```typescript
/// run(args: string[], ctx: CommandContext): Promise<number>
/// ```
pub fn run(_args_1: &[String], _ctx_2: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "run")
}

/// ```typescript
/// callback_133_35(name)
/// ```
pub fn callback_133_35(_name_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_133_35")
}
