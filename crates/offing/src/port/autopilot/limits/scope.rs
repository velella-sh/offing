//! Scaffold for `src/autopilot/limits/scope.ts`.

const SOURCE: &str = "src/autopilot/limits/scope.ts";

/// ```typescript
/// canonical(path: string): string
/// ```
pub fn canonical(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "canonical")
}

/// ```typescript
/// callback_13_10(part)
/// ```
pub fn canonical_callback_13_10(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_13_10")
}

/// ```typescript
/// protectedPath(path: string): boolean
/// ```
pub fn protected_path(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "protectedPath")
}

/// ```typescript
/// callback_23_16(part)
/// ```
pub fn protected_path_callback_23_16(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_16")
}

/// ```typescript
/// createPathScope(config: Pick<AutopilotConfig, "allowedPaths" | "deniedPaths">, packets: readonly Pick<MigrationPacket, "affectedFiles">[], testFiles: readonly string[])
/// ```
pub fn create_path_scope(
    _config_1: &serde_json::Value,
    _packets_2: &[serde_json::Value],
    _test_files_3: &[String],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createPathScope")
}

/// ```typescript
/// callback_35_70(packet)
/// ```
pub fn create_path_scope_callback_35_70(
    _packet_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_35_70")
}

/// ```typescript
/// callback_37_10(path: string): boolean
/// ```
pub fn create_path_scope_callback_37_10(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_37_10")
}

/// ```typescript
/// permitsCodemodPatches(patches: readonly FilePatch[], permits: (path: string) => boolean, containsSecret: (text: string) => boolean): boolean
/// ```
pub fn permits_codemod_patches(
    _patches_1: &[crate::types::FilePatch],
    _permits_2: &serde_json::Value,
    _contains_secret_3: &serde_json::Value,
) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "permitsCodemodPatches")
}

/// ```typescript
/// callback_50_24({ path, diff })
/// ```
pub fn permits_codemod_patches_callback_50_24(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_24")
}
