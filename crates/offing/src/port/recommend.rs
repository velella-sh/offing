//! Scaffold for `src/recommend.ts`.

const SOURCE: &str = "src/recommend.ts";

/// ```typescript
/// isRealDate(date: string): boolean
/// ```
pub fn is_real_date(_date_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isRealDate")
}

/// ```typescript
/// dayNumber(date: string): number
/// ```
pub fn day_number(_date_1: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "dayNumber")
}

/// ```typescript
/// boundedLine(vers: string): { line: string; lower: string } | undefined
/// ```
pub fn bounded_line(_vers_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "boundedLine")
}

/// ```typescript
/// rangeLabel(vers: string): string
/// ```
pub fn range_label(_vers_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rangeLabel")
}

/// ```typescript
/// callback_96_10(constraint: VersConstraint)
/// ```
pub fn range_label_callback_96_10(
    _constraint_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_96_10")
}

/// ```typescript
/// toCandidate(finding: LookupFinding): Candidate | undefined
/// ```
pub fn to_candidate(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "toCandidate")
}

/// ```typescript
/// avoidEntry(finding: LookupFinding, asOfDay: number, thresholdDay: number): AvoidedLine
/// ```
pub fn avoid_entry(
    _finding_1: &serde_json::Value,
    _as_of_day_2: f64,
    _threshold_day_3: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "avoidEntry")
}

/// ```typescript
/// newestFirst(left: Candidate, right: Candidate): number
/// ```
pub fn newest_first(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "newestFirst")
}

/// ```typescript
/// bySortKey(left: AvoidedLine, right: AvoidedLine): number
/// ```
pub fn by_sort_key(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "bySortKey")
}

/// ```typescript
/// describe(result: Pick<RecommendResult, "status" | "recommended" | "supportedUntil">, name: string): string
/// ```
pub fn describe(_result_1: &serde_json::Value, _name_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "describe")
}

/// ```typescript
/// validate(input: RecommendInput): RecommendResult["query"]
/// ```
pub fn validate(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "validate")
}

/// ```typescript
/// noData(query: RecommendResult["query"], product?: RecommendResult["product"]): RecommendResult
/// ```
pub fn no_data(
    _query_1: &serde_json::Value,
    _product_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "noData")
}

/// ```typescript
/// scheduleKey(purl: string): RuntimeScheduleKey | undefined
/// ```
pub fn schedule_key(_purl_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "scheduleKey")
}

/// ```typescript
/// scheduleCandidate(line: RuntimeLine, findings: readonly LookupFinding[]): Candidate
/// ```
pub fn schedule_candidate(
    _line_1: &serde_json::Value,
    _findings_2: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "scheduleCandidate")
}

/// ```typescript
/// callback_185_33(item)
/// ```
pub fn schedule_candidate_callback_185_33(
    _item_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_185_33")
}

/// ```typescript
/// classifyFindings(findings: readonly LookupFinding[], query: RecommendResult["query"], thresholdDay: number, schedule: RuntimeSchedule | undefined, qualifyingLines: ReadonlySet<string>): { qualifying: Candidate[]; avoid: AvoidedLine[] }
/// ```
pub fn classify_findings(
    _findings_1: &[serde_json::Value],
    _query_2: &serde_json::Value,
    _threshold_day_3: f64,
    _schedule_4: Option<&serde_json::Value>,
    _qualifying_lines_5: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classifyFindings")
}

/// ```typescript
/// classify(findings: readonly LookupFinding[], query: RecommendResult["query"], schedule?: RuntimeSchedule)
/// ```
pub fn classify(
    _findings_1: &[serde_json::Value],
    _query_2: &serde_json::Value,
    _schedule_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classify")
}

/// ```typescript
/// callback_220_15(line)
/// ```
pub fn classify_callback_220_15(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_220_15")
}

/// ```typescript
/// callback_221_12(line)
/// ```
pub fn classify_callback_221_12(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_221_12")
}

/// ```typescript
/// callback_227_27(candidate)
/// ```
pub fn classify_callback_227_27(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_227_27")
}

/// ```typescript
/// callback_231_40(candidate)
/// ```
pub fn classify_callback_231_40(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_231_40")
}

/// ```typescript
/// uniqueSources(findings: readonly LookupFinding[]): EvidenceSource[]
/// ```
pub fn unique_sources(
    _findings_1: &[serde_json::Value],
) -> crate::StubResult<Vec<crate::types::EvidenceSource>> {
    crate::stub(SOURCE, "uniqueSources")
}

/// ```typescript
/// callback_238_36(finding)
/// ```
pub fn unique_sources_callback_238_36(
    _finding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_238_36")
}

/// ```typescript
/// callback_239_34(source)
/// ```
pub fn unique_sources_callback_239_34(
    _source_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_239_34")
}

/// ```typescript
/// recommendVersion(input: RecommendInput): Promise<RecommendResult>
/// ```
pub fn recommend_version(_input_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "recommendVersion")
}

/// ```typescript
/// callback_267_30(candidate)
/// ```
pub fn recommend_version_callback_267_30(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_267_30")
}
