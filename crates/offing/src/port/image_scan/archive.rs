//! Scaffold for `src/image-scan/archive.ts`.

const SOURCE: &str = "src/image-scan/archive.ts";

/// ```typescript
/// archivePath(value: unknown): string
/// ```
pub fn archive_path(_value_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "archivePath")
}

/// ```typescript
/// unsafePathCharacter(character: string): boolean
/// ```
pub fn unsafe_path_character(_character_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "unsafePathCharacter")
}

/// ```typescript
/// regular(entry: ReadEntry): boolean
/// ```
pub fn regular(_entry_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "regular")
}

/// ```typescript
/// budget(): Budget
/// ```
pub fn budget() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "budget")
}

/// ```typescript
/// readEntries(input: TarInput, limits: Budget)
/// ```
pub fn read_entries(
    _input_1: &serde_json::Value,
    _limits_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readEntries")
}

/// ```typescript
/// filter(_path, entry)
/// ```
pub fn read_entries_filter(
    _path_1: &serde_json::Value,
    _entry_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "filter")
}

/// ```typescript
/// metadata(entry: ReadEntry, limits: Budget): Promise<string>
/// ```
pub fn metadata(
    _entry_1: &serde_json::Value,
    _limits_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "metadata")
}

/// ```typescript
/// chunks(file: FileHandle, length: number): AsyncGenerator<Buffer>
/// ```
pub fn chunks(_file_1: &serde_json::Value, _length_2: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "chunks")
}

/// ```typescript
/// parseManifest(document: unknown): Manifest
/// ```
pub fn parse_manifest(_document_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseManifest")
}

/// ```typescript
/// readManifest(file: FileHandle, length: number): Promise<Manifest>
/// ```
pub fn read_manifest(
    _file_1: &serde_json::Value,
    _length_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readManifest")
}

/// ```typescript
/// whiteout(layer: Layer, path: string, name: string): void
/// ```
pub fn whiteout(
    _layer_1: &serde_json::Value,
    _path_2: &str,
    _name_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "whiteout")
}

/// ```typescript
/// readLayer(input: TarInput, limits: Budget): Promise<Layer>
/// ```
pub fn read_layer(
    _input_1: &serde_json::Value,
    _limits_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readLayer")
}

/// ```typescript
/// hidden(layer: Layer, path: string): boolean
/// ```
pub fn hidden(_layer_1: &serde_json::Value, _path_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "hidden")
}

/// ```typescript
/// overlay(layers: readonly string[], read: Map<string, Layer>): Map<string, string>
/// ```
pub fn overlay(
    _layers_1: &[String],
    _read_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "overlay")
}

/// ```typescript
/// readArchive(file: FileHandle): Promise<{ config: Record<string, unknown>; files: Map<string, string> }>
/// ```
pub fn read_archive(_file_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readArchive")
}
