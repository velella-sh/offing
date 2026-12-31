//! Scaffold for `src/image-scan/input.ts`.

const SOURCE: &str = "src/image-scan/input.ts";

/// ```typescript
/// reference(input: ImageInput): string | undefined
/// ```
pub fn reference(_input_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "reference")
}

/// ```typescript
/// readFile(path: string): ReturnType<typeof readArchive>
/// ```
pub fn read_file(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readFile")
}

/// ```typescript
/// readLocalImage(ref: string, pull: boolean): ReturnType<typeof readArchive>
/// ```
pub fn read_local_image(_ts_ref_1: &str, _pull_2: bool) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readLocalImage")
}

/// ```typescript
/// archivePath(target: string, root: string, workspaceOnly: boolean): Promise<string>
/// ```
pub fn archive_path(
    _target_1: &str,
    _root_2: &str,
    _workspace_only_3: bool,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "archivePath")
}

/// ```typescript
/// readImage(input: ImageInput, root: string, workspaceOnly: boolean): ReturnType<typeof readArchive>
/// ```
pub fn read_image(
    _input_1: &serde_json::Value,
    _root_2: &str,
    _workspace_only_3: bool,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readImage")
}
