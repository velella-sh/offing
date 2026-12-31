//! Scaffold for `src/action-tree.ts`.

const SOURCE: &str = "src/action-tree.ts";

/// ```typescript
/// commit(source: ActionSource, repository: string, ref: string): Promise<string>
/// ```
pub fn commit(
    _source_1: &serde_json::Value,
    _repository_2: &str,
    _ts_ref_3: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "commit")
}

/// ```typescript
/// download(source: ActionTreeSource, repository: string, folder: string[], sha: string): Promise<string>
/// ```
pub fn download(
    _source_1: &serde_json::Value,
    _repository_2: &str,
    _folder_3: &[String],
    _sha_4: &str,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "download")
}

/// ```typescript
/// callback_59_83()
/// ```
pub fn download_callback_59_83() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_83")
}

/// ```typescript
/// callback_68_13()
/// ```
pub fn download_callback_68_13() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_68_13")
}

/// ```typescript
/// callback_69_14()
/// ```
pub fn download_callback_69_14() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_69_14")
}

/// ```typescript
/// once(values: Map<string, Promise<string>>, key: string, make: () => Promise<string>): Promise<string>
/// ```
pub fn once(
    _values_1: &serde_json::Value,
    _key_2: &str,
    _make_3: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "once")
}

/// ```typescript
/// metadataReader(source: ActionTreeSource): Reader
/// ```
pub fn metadata_reader(_source_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "metadataReader")
}

/// ```typescript
/// callback_89_10({ action, ref })
/// ```
pub fn metadata_reader_callback_89_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_89_10")
}

/// ```typescript
/// callback_91_41(part)
/// ```
pub fn metadata_reader_callback_89_10_callback_91_41(
    _part_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_91_41")
}

/// ```typescript
/// callback_95_61()
/// ```
pub fn metadata_reader_callback_89_10_callback_95_61() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_95_61")
}

/// ```typescript
/// callback_101_36()
/// ```
pub fn metadata_reader_callback_89_10_callback_101_36() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_36")
}

/// ```typescript
/// runsUsing(text: string): unknown
/// ```
pub fn runs_using(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runsUsing")
}

/// ```typescript
/// outdatedNested({ reference, chain, prefix, path, line }: Step, rules: Rules): DetectorFinding | undefined
/// ```
pub fn outdated_nested(
    _binding_1: &serde_json::Value,
    _rules_2: &serde_json::Value,
) -> crate::StubResult<Option<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "outdatedNested")
}

/// ```typescript
/// retiredRuntime({ reference, chain, prefix, path, line }: Step, text: string, rules: Rules): DetectorFinding | undefined
/// ```
pub fn retired_runtime(
    _binding_1: &serde_json::Value,
    _text_2: &str,
    _rules_3: &serde_json::Value,
) -> crate::StubResult<Option<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "retiredRuntime")
}

/// ```typescript
/// notFollowed({ reference, chain, path, line }: Step, reason: string): DetectorUnclassifiedReference
/// ```
pub fn not_followed(
    _binding_1: &serde_json::Value,
    _reason_2: &str,
) -> crate::StubResult<crate::types::DetectorUnclassifiedReference> {
    crate::stub(SOURCE, "notFollowed")
}

/// ```typescript
/// children(step: Step, text: string, tree: Tree): Step[]
/// ```
pub fn children(
    _step_1: &serde_json::Value,
    _text_2: &str,
    _tree_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "children")
}

/// ```typescript
/// callback_183_19(reference)
/// ```
pub fn children_callback_183_19(
    _reference_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_183_19")
}

/// ```typescript
/// walk(first: Step, judged: boolean, read: Reader, rules: Rules, tree: Tree): Promise<void>
/// ```
pub fn walk(
    _first_1: &serde_json::Value,
    _judged_2: bool,
    _read_3: &serde_json::Value,
    _rules_4: &serde_json::Value,
    _tree_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// loadRules(): Promise<Rules>
/// ```
pub fn load_rules() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "loadRules")
}

/// ```typescript
/// callback_222_35({ id })
/// ```
pub fn load_rules_callback_222_35(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_222_35")
}

/// ```typescript
/// actionTree(context: DetectorContext, source: ActionTreeSource, direct: readonly DetectorFinding[])
/// ```
pub fn action_tree(
    _context_1: &crate::types::DetectorContext,
    _source_2: &serde_json::Value,
    _direct_3: &[crate::types::DetectorFinding],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "actionTree")
}

/// ```typescript
/// callback_233_37({ location })
/// ```
pub fn action_tree_callback_233_37(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_233_37")
}

/// ```typescript
/// actionTreeDetector(base: Detector, source: ActionTreeSource): Detector
/// ```
pub fn action_tree_detector(
    _base_1: &serde_json::Value,
    _source_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "actionTreeDetector")
}

/// ```typescript
/// scan(context)
/// ```
pub fn action_tree_detector_scan(
    _context_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// analyze(context)
/// ```
pub fn action_tree_detector_analyze(
    _context_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "analyze")
}
