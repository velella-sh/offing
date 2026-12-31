//! Scaffold for `src/cle-ingest.ts`.

const SOURCE: &str = "src/cle-ingest.ts";

/// ```typescript
/// isRecord(value: unknown): value is Record<string, unknown>
/// ```
pub fn is_record(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRecord")
}

/// ```typescript
/// isNonEmptyString(value: unknown): value is string
/// ```
pub fn is_non_empty_string(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isNonEmptyString")
}

/// ```typescript
/// deadlineOf(effective: string): string | undefined
/// ```
pub fn deadline_of(_effective_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "deadlineOf")
}

/// ```typescript
/// isScheduled(effective: string, scannedAt: string): boolean
/// ```
pub fn is_scheduled(_effective_1: &str, _scanned_at_2: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isScheduled")
}

/// ```typescript
/// packagePurl(name: string): string | undefined
/// ```
pub fn package_purl(_name_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "packagePurl")
}

/// ```typescript
/// sourcesFor(clePath: string, event: CleEventRecord): EvidenceSource[]
/// ```
pub fn sources_for(
    _cle_path_1: &str,
    _event_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::EvidenceSource>> {
    crate::stub(SOURCE, "sourcesFor")
}

/// ```typescript
/// ruleIdFor(packageIdentity: string, event: CleEventRecord): string
/// ```
pub fn rule_id_for(
    _package_identity_1: &str,
    _event_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "ruleIdFor")
}

/// ```typescript
/// findingFor(root: string, clePath: string, packageIdentity: string, version: string, event: CleEventRecord, scannedAt: string): DetectorFinding
/// ```
pub fn finding_for(
    _root_1: &str,
    _cle_path_2: &str,
    _package_identity_3: &str,
    _version_4: &str,
    _event_5: &serde_json::Value,
    _scanned_at_6: &str,
) -> crate::StubResult<crate::types::DetectorFinding> {
    crate::stub(SOURCE, "findingFor")
}

/// ```typescript
/// readJson(path: string): Promise<unknown | undefined>
/// ```
pub fn read_json(_path_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readJson")
}

/// ```typescript
/// clePackages(root: string): Promise<string[]>
/// ```
pub fn cle_packages(_root_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "clePackages")
}

/// ```typescript
/// callback_151_21(left, right)
/// ```
pub fn cle_packages_callback_151_21(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_151_21")
}

/// ```typescript
/// readSortedEntries(directory: string): Promise<Dirent[]>
/// ```
pub fn read_sorted_entries(_directory_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "readSortedEntries")
}

/// ```typescript
/// callback_157_69(left, right)
/// ```
pub fn read_sorted_entries_callback_157_69(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_157_69")
}

/// ```typescript
/// walkNodeModules(directory: string, found: string[]): Promise<void>
/// ```
pub fn walk_node_modules(_directory_1: &str, _found_2: &[String]) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walkNodeModules")
}

/// ```typescript
/// considerPackage(directory: string, found: string[]): Promise<void>
/// ```
pub fn consider_package(_directory_1: &str, _found_2: &[String]) -> crate::StubResult<()> {
    crate::stub(SOURCE, "considerPackage")
}

/// ```typescript
/// reportableType(value: unknown): value is ReportableType
/// ```
pub fn reportable_type(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "reportableType")
}

/// ```typescript
/// eventId(event: Record<string, unknown>): number
/// ```
pub fn event_id(_event_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "eventId")
}

/// ```typescript
/// matchingCleEvents(document: unknown, purl: string, version: string, asOf: string): CleEventRecord[]
/// ```
pub fn matching_cle_events(
    _document_1: &serde_json::Value,
    _purl_2: &str,
    _version_3: &str,
    _as_of_4: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "matchingCleEvents")
}

/// ```typescript
/// callback_206_13({ type, versions })
/// ```
pub fn matching_cle_events_callback_206_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_206_13")
}

/// ```typescript
/// callback_207_11(left, right)
/// ```
pub fn matching_cle_events_callback_207_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_207_11")
}

/// ```typescript
/// callback_213_24({ id, type, effective, published, versions, eventId })
/// ```
pub fn matching_cle_events_callback_213_24(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_213_24")
}

/// ```typescript
/// callback_227_44({ sources })
/// ```
pub fn matching_cle_events_callback_227_44(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_227_44")
}

/// ```typescript
/// callback_227_73({ pointer })
/// ```
pub fn matching_cle_events_callback_227_44_callback_227_73(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_227_73")
}

/// ```typescript
/// callback_228_25({ id, effective, type, description, references }, index)
/// ```
pub fn matching_cle_events_callback_228_25(
    _binding_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_228_25")
}

/// ```typescript
/// openEoxFindings(input: unknown, root: string, file: string, purl: string, version: string, asOf: string): DetectorFinding[]
/// ```
pub fn open_eox_findings(
    _input_1: &serde_json::Value,
    _root_2: &str,
    _file_3: &str,
    _purl_4: &str,
    _version_5: &str,
    _as_of_6: &str,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "openEoxFindings")
}

/// ```typescript
/// callback_253_65({ ruleId })
/// ```
pub fn open_eox_findings_callback_253_65(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_253_65")
}

/// ```typescript
/// callback_255_13({ id })
/// ```
pub fn open_eox_findings_callback_255_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_255_13")
}

/// ```typescript
/// callback_256_10({ id, title, summary, severity, deadline, sources })
/// ```
pub fn open_eox_findings_callback_256_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_256_10")
}

/// ```typescript
/// callback_264_28(source)
/// ```
pub fn open_eox_findings_callback_256_10_callback_264_28(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_264_28")
}

/// ```typescript
/// packageFindings(root: string, directory: string, scannedAt: string): Promise<DetectorFinding[]>
/// ```
pub fn package_findings(
    _root_1: &str,
    _directory_2: &str,
    _scanned_at_3: &str,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "packageFindings")
}

/// ```typescript
/// ingestCle(root: string, options: CleIngestOptions): Promise<DetectorFinding[]>
/// ```
pub fn ingest_cle(
    _root_1: &str,
    _options_2: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "ingestCle")
}

/// ```typescript
/// callback_300_24(left, right)
/// ```
pub fn ingest_cle_callback_300_24(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_300_24")
}

/// ```typescript
/// scan(context: DetectorContext): Promise<readonly DetectorFinding[]>
/// ```
pub fn cle_ingest_detector_scan(
    _context_1: &crate::types::DetectorContext,
) -> crate::StubResult<Vec<crate::types::DetectorFinding>> {
    crate::stub(SOURCE, "scan")
}
