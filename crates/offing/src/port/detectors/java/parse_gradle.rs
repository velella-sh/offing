//! Scaffold for `src/detectors/java/parse-gradle.ts`.

const SOURCE: &str = "src/detectors/java/parse-gradle.ts";

/// ```typescript
/// quotedEnd(source: string, index: number): number | undefined
/// ```
pub fn quoted_end(_source_1: &str, _index_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "quotedEnd")
}

/// ```typescript
/// readToken(source: string, index: number): Token | undefined
/// ```
pub fn read_token(_source_1: &str, _index_2: f64) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readToken")
}

/// ```typescript
/// scan(source: string): Scanned | undefined
/// ```
pub fn scan(_source_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "scan")
}

/// ```typescript
/// blank(text: string)
/// ```
pub fn scan_blank(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "blank")
}

/// ```typescript
/// unquote(text: string): string
/// ```
pub fn unquote(_text_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "unquote")
}

/// ```typescript
/// declare(role: JdkRole, raw: string, literal: string | undefined, line: number): GradleDeclaration | undefined
/// ```
pub fn declare(
    _role_1: &serde_json::Value,
    _raw_2: &str,
    _literal_3: Option<&str>,
    _line_4: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "declare")
}

/// ```typescript
/// balancedArgument(code: string, from: number): string | undefined
/// ```
pub fn balanced_argument(_code_1: &str, _from_2: f64) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "balancedArgument")
}

/// ```typescript
/// trimUnbalanced(value: string): string
/// ```
pub fn trim_unbalanced(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "trimUnbalanced")
}

/// ```typescript
/// count(character: string)
/// ```
pub fn trim_unbalanced_count(_character_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "count")
}

/// ```typescript
/// locatedMatches(code: string, pattern: RegExp, insideString: (offset: number) => boolean): Generator<readonly [number, RegExpMatchArray]>
/// ```
pub fn located_matches(
    _code_1: &str,
    _pattern_2: &serde_json::Value,
    _inside_string_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "locatedMatches")
}

/// ```typescript
/// resolveCatalogVersion(value: string, catalog: CatalogIndex | undefined): string | undefined
/// ```
pub fn resolve_catalog_version(
    _value_1: &str,
    _catalog_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "resolveCatalogVersion")
}

/// ```typescript
/// compatibilityLiteral(value: string, catalog: CatalogIndex | undefined): string | undefined
/// ```
pub fn compatibility_literal(
    _value_1: &str,
    _catalog_2: Option<&serde_json::Value>,
) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "compatibilityLiteral")
}

/// ```typescript
/// lineLocator(code: string): (offset: number) => number
/// ```
pub fn line_locator(_code_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "lineLocator")
}

/// ```typescript
/// callback_176_10(offset)
/// ```
pub fn line_locator_callback_176_10(
    _offset_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_176_10")
}

/// ```typescript
/// collectCatalogGradle(code: string, catalog: CatalogIndex | undefined, insideString: (offset: number) => boolean, lineAt: (offset: number) => number, add: (declaration: GradleDeclaration | undefined) => void): void
/// ```
pub fn collect_catalog_gradle(
    _code_1: &str,
    _catalog_2: Option<&serde_json::Value>,
    _inside_string_3: &serde_json::Value,
    _line_at_4: &serde_json::Value,
    _add_5: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "collectCatalogGradle")
}

/// ```typescript
/// parseGradle(contents: string, catalog?: CatalogIndex): GradleDeclaration[]
/// ```
pub fn parse_gradle(
    _contents_1: &str,
    _catalog_2: Option<&serde_json::Value>,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseGradle")
}

/// ```typescript
/// callback_220_12(line)
/// ```
pub fn parse_gradle_callback_220_12(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_220_12")
}

/// ```typescript
/// insideString(offset: number)
/// ```
pub fn parse_gradle_inside_string(_offset_1: f64) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "insideString")
}

/// ```typescript
/// callback_223_67([start, end])
/// ```
pub fn parse_gradle_inside_string_callback_223_67(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_223_67")
}

/// ```typescript
/// add(declaration: GradleDeclaration | undefined)
/// ```
pub fn parse_gradle_add(
    _declaration_1: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// callback_251_23(left, right)
/// ```
pub fn parse_gradle_callback_251_23(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_251_23")
}
