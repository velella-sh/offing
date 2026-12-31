//! Scaffold for `src/drift/command.ts`.

const SOURCE: &str = "src/drift/command.ts";

/// ```typescript
/// new(message: string)
/// ```
pub fn drift_usage_error_new(_message_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// callback_40_17(options, value)
/// ```
pub fn callback_40_17(
    _options_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_17")
}

/// ```typescript
/// callback_41_15(options, value)
/// ```
pub fn callback_41_15(
    _options_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_15")
}

/// ```typescript
/// callback_42_19(options, value)
/// ```
pub fn callback_42_19(
    _options_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_19")
}

/// ```typescript
/// checkCombination(options: DriftOptions): void
/// ```
pub fn check_combination(_options_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "checkCombination")
}

/// ```typescript
/// parseOptions(args: string[]): DriftOptions
/// ```
pub fn parse_options(_args_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parseOptions")
}

/// ```typescript
/// renderText(report: DriftReport): string
/// ```
pub fn render_text(_report_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderText")
}

/// ```typescript
/// callback_84_10(runtime)
/// ```
pub fn render_text_callback_84_10(
    _runtime_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_10")
}

/// ```typescript
/// collectorsByRuntime(runtimes: readonly RuntimeDrift[]): Map<string, DriftCollector>
/// ```
pub fn collectors_by_runtime(
    _runtimes_1: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "collectorsByRuntime")
}

/// ```typescript
/// callback_106_23(runtime)
/// ```
pub fn collectors_by_runtime_callback_106_23(
    _runtime_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_23")
}

/// ```typescript
/// readAlignFile(root: string, path: string): Promise<AlignFile | undefined>
/// ```
pub fn read_align_file(
    _root_1: &str,
    _path_2: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readAlignFile")
}

/// ```typescript
/// alignPin(root: string, files: Map<string, AlignFile>, refused: RuntimePin[], pin: RuntimePin, collector: DriftCollector | undefined, release: string): Promise<void>
/// ```
pub fn align_pin(
    _root_1: &str,
    _files_2: &serde_json::Value,
    _refused_3: &[serde_json::Value],
    _pin_4: &serde_json::Value,
    _collector_5: Option<&serde_json::Value>,
    _release_6: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "alignPin")
}

/// ```typescript
/// collectAlignments(root: string, report: DriftReport, release: string): Promise<{ files: Map<string, AlignFile>; refused: RuntimePin[] }>
/// ```
pub fn collect_alignments(
    _root_1: &str,
    _report_2: &serde_json::Value,
    _release_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "collectAlignments")
}

/// ```typescript
/// printAlignedFiles(files: Map<string, AlignFile>): number
/// ```
pub fn print_aligned_files(_files_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "printAlignedFiles")
}

/// ```typescript
/// printRefusals(refused: RuntimePin[]): void
/// ```
pub fn print_refusals(_refused_1: &[serde_json::Value]) -> crate::StubResult<()> {
    crate::stub(SOURCE, "printRefusals")
}

/// ```typescript
/// renderAlign(root: string, report: DriftReport, release: string): Promise<number>
/// ```
pub fn render_align(
    _root_1: &str,
    _report_2: &serde_json::Value,
    _release_3: &str,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "renderAlign")
}

/// ```typescript
/// renderProduction(options: DriftOptions): Promise<number>
/// ```
pub fn render_production(_options_1: &serde_json::Value) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "renderProduction")
}

/// ```typescript
/// callback_210_48({ status })
/// ```
pub fn render_production_callback_210_48(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_210_48")
}

/// ```typescript
/// driftCommand(args: string[]): Promise<number>
/// ```
pub fn drift_command(_args_1: &[String]) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "driftCommand")
}

/// ```typescript
/// callback_239_32(collector)
/// ```
pub fn drift_command_callback_239_32(
    _collector_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_239_32")
}

/// ```typescript
/// callback_241_39(collector)
/// ```
pub fn drift_command_callback_241_39(
    _collector_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_241_39")
}

/// ```typescript
/// callback_251_45(runtime)
/// ```
pub fn drift_command_callback_251_45(
    _runtime_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_251_45")
}
