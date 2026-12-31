//! Scaffold for `src/fix/codemods/php-8.ts`.

const SOURCE: &str = "src/fix/codemods/php-8.ts";

/// ```typescript
/// callPattern(names: readonly string[]): RegExp
/// ```
pub fn call_pattern(_names_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callPattern")
}

/// ```typescript
/// phpRegions(text: string): Region[]
/// ```
pub fn php_regions(_text_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "phpRegions")
}

/// ```typescript
/// renameCalls(region: Region, declared: ReadonlySet<string>, out: Rewrite): void
/// ```
pub fn rename_calls(
    _region_1: &serde_json::Value,
    _declared_2: &serde_json::Value,
    _out_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "renameCalls")
}

/// ```typescript
/// constantCalls(region: Region, declared: ReadonlySet<string>, out: Rewrite): void
/// ```
pub fn constant_calls(
    _region_1: &serde_json::Value,
    _declared_2: &serde_json::Value,
    _out_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "constantCalls")
}

/// ```typescript
/// castsAndConstants(region: Region, out: Rewrite): void
/// ```
pub fn casts_and_constants(
    _region_1: &serde_json::Value,
    _out_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "castsAndConstants")
}

/// ```typescript
/// closing(code: string, open: number): number
/// ```
pub fn closing(_code_1: &str, _open_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "closing")
}

/// ```typescript
/// curlyOffsets(region: Region, text: string, out: Rewrite): void
/// ```
pub fn curly_offsets(
    _region_1: &serde_json::Value,
    _text_2: &str,
    _out_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "curlyOffsets")
}

/// ```typescript
/// visit(open: number): void
/// ```
pub fn curly_offsets_visit(_open_1: f64) -> crate::StubResult<()> {
    crate::stub(SOURCE, "visit")
}

/// ```typescript
/// curlyInStrings(region: Region, text: string, out: Rewrite): void
/// ```
pub fn curly_in_strings(
    _region_1: &serde_json::Value,
    _text_2: &str,
    _out_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "curlyInStrings")
}

/// ```typescript
/// callArguments(region: Region, open: number): [number, number][]
/// ```
pub fn call_arguments(
    _region_1: &serde_json::Value,
    _open_2: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "callArguments")
}

/// ```typescript
/// reversedImplode(region: Region, text: string, declared: ReadonlySet<string>, out: Rewrite): void
/// ```
pub fn reversed_implode(
    _region_1: &serde_json::Value,
    _text_2: &str,
    _declared_3: &serde_json::Value,
    _out_4: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "reversedImplode")
}

/// ```typescript
/// callback_194_39([start, end])
/// ```
pub fn reversed_implode_callback_194_39(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_194_39")
}

/// ```typescript
/// manualCalls(region: Region, declared: ReadonlySet<string>, out: Rewrite): void
/// ```
pub fn manual_calls(
    _region_1: &serde_json::Value,
    _declared_2: &serde_json::Value,
    _out_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "manualCalls")
}

/// ```typescript
/// callback_208_56(name)
/// ```
pub fn manual_calls_callback_208_56(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_208_56")
}

/// ```typescript
/// rewrite(source: Source, declared: ReadonlySet<string>): Rewrite
/// ```
pub fn rewrite(
    _source_1: &serde_json::Value,
    _declared_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rewrite")
}

/// ```typescript
/// phpSources(root: string, refuse: Refuse | undefined): Promise<Source[]>
/// ```
pub fn php_sources(
    _root_1: &str,
    _refuse_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "phpSources")
}

/// ```typescript
/// include(language)
/// ```
pub fn php_sources_include(
    _language_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "include")
}

/// ```typescript
/// callback_235_13({ path })
/// ```
pub fn php_sources_callback_235_13(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_235_13")
}

/// ```typescript
/// callback_236_11(left, right)
/// ```
pub fn php_sources_callback_236_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_236_11")
}

/// ```typescript
/// declaredFunctions(sources: readonly Source[]): Set<string>
/// ```
pub fn declared_functions(
    _sources_1: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "declaredFunctions")
}

/// ```typescript
/// callback_247_33({ regions })
/// ```
pub fn declared_functions_callback_247_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_247_33")
}

/// ```typescript
/// callback_248_21({ code })
/// ```
pub fn declared_functions_callback_247_33_callback_248_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_248_21")
}

/// ```typescript
/// callback_248_88(match)
/// ```
pub fn declared_functions_callback_247_33_callback_248_21_callback_248_88(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_248_88")
}

/// ```typescript
/// callback_250_28(name)
/// ```
pub fn declared_functions_callback_250_28(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_250_28")
}

/// ```typescript
/// callback_250_65(name)
/// ```
pub fn declared_functions_callback_250_65(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_250_65")
}

/// ```typescript
/// plan(result, refuse)
/// ```
pub fn plan(
    _result_1: &serde_json::Value,
    _refuse_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}
