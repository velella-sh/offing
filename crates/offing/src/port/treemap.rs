//! Scaffold for `src/treemap.ts`.

const SOURCE: &str = "src/treemap.ts";

/// ```typescript
/// compareText(left: string, right: string): number
/// ```
pub fn compare_text(_left_1: &str, _right_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "compareText")
}

/// ```typescript
/// total(values: readonly number[]): number
/// ```
pub fn total(_values_1: &[f64]) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "total")
}

/// ```typescript
/// callback_104_68(sum, value)
/// ```
pub fn total_callback_104_68(
    _sum_1: &serde_json::Value,
    _value_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_104_68")
}

/// ```typescript
/// emptyCounts(): Record<Severity, number>
/// ```
pub fn empty_counts() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "emptyCounts")
}

/// ```typescript
/// worstRatio(areas: readonly number[], side: number): number
/// ```
pub fn worst_ratio(_areas_1: &[f64], _side_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "worstRatio")
}

/// ```typescript
/// placeRow(areas: readonly number[], box: TreemapBox, output: TreemapBox[]): TreemapBox
/// ```
pub fn place_row(
    _areas_1: &[f64],
    _ts_box_2: &serde_json::Value,
    _output_3: &[serde_json::Value],
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "placeRow")
}

/// ```typescript
/// squarify(weights: readonly number[], box: TreemapBox): TreemapBox[]
/// ```
pub fn squarify(
    _weights_1: &[f64],
    _ts_box_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "squarify")
}

/// ```typescript
/// callback_153_29(weight)
/// ```
pub fn squarify_callback_153_29(
    _weight_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_153_29")
}

/// ```typescript
/// directoryOf(path: string): string
/// ```
pub fn directory_of(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "directoryOf")
}

/// ```typescript
/// basename(path: string): string
/// ```
pub fn basename(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "basename")
}

/// ```typescript
/// highestSeverity(counts: Record<Severity, number>): Severity
/// ```
pub fn highest_severity(
    _counts_1: &serde_json::Value,
) -> crate::StubResult<crate::types::Severity> {
    crate::stub(SOURCE, "highestSeverity")
}

/// ```typescript
/// severityCounts(counts: Record<Severity, number>): string
/// ```
pub fn severity_counts(_counts_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "severityCounts")
}

/// ```typescript
/// callback_193_13(severity)
/// ```
pub fn severity_counts_callback_193_13(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_193_13")
}

/// ```typescript
/// callback_194_10(severity)
/// ```
pub fn severity_counts_callback_194_10(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_194_10")
}

/// ```typescript
/// leavesOf(files: readonly FileNode[]): LeafInput[]
/// ```
pub fn leaves_of(_files_1: &[serde_json::Value]) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "leavesOf")
}

/// ```typescript
/// callback_200_35(left, right)
/// ```
pub fn leaves_of_callback_200_35(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_200_35")
}

/// ```typescript
/// callback_201_80(file)
/// ```
pub fn leaves_of_callback_201_80(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_201_80")
}

/// ```typescript
/// callback_220_32(file)
/// ```
pub fn leaves_of_callback_220_32(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_220_32")
}

/// ```typescript
/// callback_221_34(file)
/// ```
pub fn leaves_of_callback_221_34(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_221_34")
}

/// ```typescript
/// callback_227_5(left, right)
/// ```
pub fn leaves_of_callback_227_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_227_5")
}

/// ```typescript
/// treemapFileId(path: string): string
/// ```
pub fn treemap_file_id(_path_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "treemapFileId")
}

/// ```typescript
/// dimension(value: number | undefined, minimum: number, fallback: number): number
/// ```
pub fn dimension(
    _value_1: Option<f64>,
    _minimum_2: f64,
    _fallback_3: f64,
) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "dimension")
}

/// ```typescript
/// layoutTreemap(findings: readonly TreemapFinding[], options: TreemapOptions = {}): TreemapLayout
/// ```
pub fn layout_treemap(
    _findings_1: &[serde_json::Value],
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "layoutTreemap")
}

/// ```typescript
/// callback_265_10([path, files])
/// ```
pub fn layout_treemap_callback_265_10(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_265_10")
}

/// ```typescript
/// callback_267_31(file)
/// ```
pub fn layout_treemap_callback_265_10_callback_267_31(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_267_31")
}

/// ```typescript
/// callback_268_33(file)
/// ```
pub fn layout_treemap_callback_265_10_callback_268_33(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_268_33")
}

/// ```typescript
/// callback_271_11(left, right)
/// ```
pub fn layout_treemap_callback_271_11(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_271_11")
}

/// ```typescript
/// callback_273_21(directory)
/// ```
pub fn layout_treemap_callback_273_21(
    _directory_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_273_21")
}

/// ```typescript
/// callback_279_46(node)
/// ```
pub fn layout_treemap_callback_279_46(
    _node_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_279_46")
}

/// ```typescript
/// callback_281_34(directory, index)
/// ```
pub fn layout_treemap_callback_281_34(
    _directory_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_281_34")
}

/// ```typescript
/// placeLeaves(leaves: readonly LeafInput[], directory: TreemapBox): TreemapLeaf[]
/// ```
pub fn place_leaves(
    _leaves_1: &[serde_json::Value],
    _directory_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "placeLeaves")
}

/// ```typescript
/// callback_310_16(leaf)
/// ```
pub fn place_leaves_callback_310_16(
    _leaf_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_310_16")
}

/// ```typescript
/// callback_313_21(leaf, index)
/// ```
pub fn place_leaves_callback_313_21(
    _leaf_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_313_21")
}

/// ```typescript
/// escape(value: string): string
/// ```
pub fn escape(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "escape")
}

/// ```typescript
/// callback_326_36(character)
/// ```
pub fn escape_callback_326_36(
    _character_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_326_36")
}

/// ```typescript
/// coordinate(value: number): string
/// ```
pub fn coordinate(_value_1: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "coordinate")
}

/// ```typescript
/// fitLabel(text: string, width: number, size = 10): string | undefined
/// ```
pub fn fit_label(
    _text_1: &str,
    _width_2: f64,
    _size_3: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "fitLabel")
}

/// ```typescript
/// cellTitle(leaf: TreemapLeaf, directory: string): string
/// ```
pub fn cell_title(_leaf_1: &serde_json::Value, _directory_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "cellTitle")
}

/// ```typescript
/// renderLeaf(leaf: TreemapLeaf, directory: string): string
/// ```
pub fn render_leaf(_leaf_1: &serde_json::Value, _directory_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderLeaf")
}

/// ```typescript
/// paletteVariables(scheme: "light" | "dark"): string
/// ```
pub fn palette_variables(_scheme_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "paletteVariables")
}

/// ```typescript
/// callback_362_7(severity)
/// ```
pub fn palette_variables_callback_362_7(
    _severity_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_362_7")
}

/// ```typescript
/// callback_379_5(severity)
/// ```
pub fn callback_379_5(_severity_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_379_5")
}

/// ```typescript
/// renderDirectory(directory: TreemapDirectory): string
/// ```
pub fn render_directory(_directory_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderDirectory")
}

/// ```typescript
/// callback_396_29(leaf)
/// ```
pub fn render_directory_callback_396_29(
    _leaf_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_396_29")
}

/// ```typescript
/// renderTreemapSvg(findings: readonly TreemapFinding[], options: TreemapOptions = {}): string
/// ```
pub fn render_treemap_svg(
    _findings_1: &[serde_json::Value],
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "renderTreemapSvg")
}
