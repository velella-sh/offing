//! Scaffold for `src/lineage/index.ts`.

const SOURCE: &str = "src/lineage/index.ts";

/// ```typescript
/// nameWithTag(image: ImageReference): string
/// ```
pub fn name_with_tag(_image_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "nameWithTag")
}

/// ```typescript
/// digestKey(image: ImageReference): string
/// ```
pub fn digest_key(_image_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "digestKey")
}

/// ```typescript
/// documentKey(inputs: LineageInputs, doc: LineageDocument): string
/// ```
pub fn document_key(
    _inputs_1: &serde_json::Value,
    _doc_2: &serde_json::Value,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "documentKey")
}

/// ```typescript
/// targetKey({ inputs, document, index }: BuildTarget): string
/// ```
pub fn target_key(_binding_1: &serde_json::Value) -> crate::StubResult<String> {
    crate::stub(SOURCE, "targetKey")
}

/// ```typescript
/// publishedTargets(inputs: LineageInputs): BuildTarget[]
/// ```
pub fn published_targets(
    _inputs_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "publishedTargets")
}

/// ```typescript
/// callback_90_50(doc)
/// ```
pub fn published_targets_callback_90_50(
    _doc_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_50")
}

/// ```typescript
/// callback_91_32(build)
/// ```
pub fn published_targets_callback_91_32(
    _build_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_91_32")
}

/// ```typescript
/// repositoryOf(inputs: LineageInputs): { repository?: string }
/// ```
pub fn repository_of(_inputs_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "repositoryOf")
}

/// ```typescript
/// producerFor(producers: ReadonlyMap<string, BuildTarget[]>, image: ImageReference): BuildTarget | undefined
/// ```
pub fn producer_for(
    _producers_1: &serde_json::Value,
    _image_2: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "producerFor")
}

/// ```typescript
/// callback_109_33(entry)
/// ```
pub fn producer_for_callback_109_33(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_33")
}

/// ```typescript
/// indexTarget(context: GraphContext, target: BuildTarget): void
/// ```
pub fn index_target(
    _context_1: &serde_json::Value,
    _target_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "indexTarget")
}

/// ```typescript
/// classify(image: ImageReference, context: GraphContext): Pick<LineageLink, "status" | "ruleId" | "deadline" | "reason">
/// ```
pub fn classify(
    _image_1: &serde_json::Value,
    _context_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classify")
}

/// ```typescript
/// classifyUnresolved(value: string): Pick<LineageLink, "status" | "reason">
/// ```
pub fn classify_unresolved(_value_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "classifyUnresolved")
}

/// ```typescript
/// digestLink(link: LineageLink, image: ImageReference, context: GraphContext): { link: LineageLink; image?: ImageReference }
/// ```
pub fn digest_link(
    _link_1: &serde_json::Value,
    _image_2: &serde_json::Value,
    _context_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "digestLink")
}

/// ```typescript
/// imageLink(origin: LinkOrigin, value: string, context: GraphContext): { link: LineageLink; image?: ImageReference }
/// ```
pub fn image_link(
    _origin_1: &serde_json::Value,
    _value_2: &str,
    _context_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "imageLink")
}

/// ```typescript
/// impliedBaseOs(image: ImageReference): LineageLink["baseOs"]
/// ```
pub fn implied_base_os(_image_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "impliedBaseOs")
}

/// ```typescript
/// new(private readonly context: GraphContext)
/// ```
pub fn chain_builder_new(_context_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "new")
}

/// ```typescript
/// append(link: LineageLink, parent?: number): number | undefined
/// ```
pub fn chain_builder_append(
    _link_1: &serde_json::Value,
    _parent_2: Option<f64>,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "append")
}

/// ```typescript
/// image(origin: LinkOrigin, value: string, parent?: number): void
/// ```
pub fn chain_builder_image(
    _origin_1: &serde_json::Value,
    _value_2: &str,
    _parent_3: Option<f64>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "image")
}

/// ```typescript
/// alias(origin: LinkOrigin, parent?: number): number | undefined
/// ```
pub fn chain_builder_alias(
    _origin_1: &serde_json::Value,
    _parent_2: Option<f64>,
) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "alias")
}

/// ```typescript
/// copy(target: BuildTarget, copy: { reference: string; line: number; stage?: number }, parent: number): void
/// ```
pub fn chain_builder_copy(
    _target_1: &serde_json::Value,
    _copy_2: &serde_json::Value,
    _parent_3: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "copy")
}

/// ```typescript
/// stage(target: BuildTarget, parent?: number): void
/// ```
pub fn chain_builder_stage(
    _target_1: &serde_json::Value,
    _parent_2: Option<f64>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "stage")
}

/// ```typescript
/// inDependencyOrder(links: LineageLink[]): LineageLink[]
/// ```
pub fn in_dependency_order(
    _links_1: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "inDependencyOrder")
}

/// ```typescript
/// emit(index: number): number
/// ```
pub fn in_dependency_order_emit(_index_1: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "emit")
}

/// ```typescript
/// callback_301_63(a, b)
/// ```
pub fn in_dependency_order_emit_callback_301_63(
    _a_1: &serde_json::Value,
    _b_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_301_63")
}

/// ```typescript
/// callback_306_17(_, index)
/// ```
pub fn in_dependency_order_callback_306_17(
    _unnamed_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_306_17")
}

/// ```typescript
/// describeChain(builder: ChainBuilder, origin: Omit<ImageChain, "links" | "truncated">): ImageChain
/// ```
pub fn describe_chain(
    _builder_1: &serde_json::Value,
    _origin_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "describeChain")
}

/// ```typescript
/// stageChain(target: BuildTarget, stage: LineageDocument["stages"][number], context: GraphContext): ImageChain
/// ```
pub fn stage_chain(
    _target_1: &serde_json::Value,
    _stage_2: &serde_json::Value,
    _context_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "stageChain")
}

/// ```typescript
/// documentChains(inputs: LineageInputs, document: LineageDocument, context: GraphContext): ImageChain[]
/// ```
pub fn document_chains(
    _inputs_1: &serde_json::Value,
    _document_2: &serde_json::Value,
    _context_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "documentChains")
}

/// ```typescript
/// callback_328_42(declaration)
/// ```
pub fn document_chains_callback_328_42(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_328_42")
}

/// ```typescript
/// callback_338_33({ index })
/// ```
pub fn document_chains_callback_338_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_338_33")
}

/// ```typescript
/// callback_341_27(target)
/// ```
pub fn document_chains_callback_341_27(
    _target_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_341_27")
}

/// ```typescript
/// buildImageLineage(repositories: readonly LineageInputs[], rules: ImageRules, digestTags: ReadonlyMap<string, DigestTags> = new Map()): ImageLineage
/// ```
pub fn build_image_lineage(
    _repositories_1: &[serde_json::Value],
    _rules_2: &serde_json::Value,
    _digest_tags_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "buildImageLineage")
}

/// ```typescript
/// callback_363_34(inputs)
/// ```
pub fn build_image_lineage_callback_363_34(
    _inputs_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_363_34")
}

/// ```typescript
/// callback_363_71(doc)
/// ```
pub fn build_image_lineage_callback_363_34_callback_363_71(
    _doc_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_363_71")
}

/// ```typescript
/// repositoryLineage(path: string): Promise<ImageLineage>
/// ```
pub fn repository_lineage(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "repositoryLineage")
}
