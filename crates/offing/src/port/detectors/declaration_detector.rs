//! Scaffold for `src/detectors/declaration-detector.ts`.

const SOURCE: &str = "src/detectors/declaration-detector.ts";

/// ```typescript
/// matches(pattern: string, name: string): boolean
/// ```
pub fn matches(_pattern_1: &str, _name_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "matches")
}

/// ```typescript
/// declarationFiles(root: string, kinds: readonly DeclarationFile[]): Promise<{ file: string; kind: DeclarationFile }[]>
/// ```
pub fn declaration_files(
    _root_1: &str,
    _kinds_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "declarationFiles")
}

/// ```typescript
/// walk(directory: string, depth: number): Promise<void>
/// ```
pub fn declaration_files_walk(_directory_1: &str, _depth_2: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_50_77()
/// ```
pub fn declaration_files_walk_callback_50_77() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_77")
}

/// ```typescript
/// callback_51_38(left, right)
/// ```
pub fn declaration_files_walk_callback_51_38(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_51_38")
}

/// ```typescript
/// callback_57_48(item)
/// ```
pub fn declaration_files_walk_callback_57_48(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_57_48")
}

/// ```typescript
/// declarationDetector(id: string, kinds: readonly DeclarationFile[])
/// ```
pub fn declaration_detector(
    _id_1: &str,
    _kinds_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declarationDetector")
}

/// ```typescript
/// callback_69_36(kind)
/// ```
pub fn declaration_detector_callback_69_36(
    _kind_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_36")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<DetectorFinding[]>
/// ```
pub fn declaration_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// callback_73_48({ kind })
/// ```
pub fn declaration_detector_scan_callback_73_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_73_48")
}

/// ```typescript
/// callback_75_18(data)
/// ```
pub fn declaration_detector_scan_callback_75_18(
    _data_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_75_18")
}

/// ```typescript
/// callback_82_41(rule)
/// ```
pub fn declaration_detector_scan_callback_82_41(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_82_41")
}
