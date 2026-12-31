//! Scaffold for `src/detectors/python/classifiers.ts`.

const SOURCE: &str = "src/detectors/python/classifiers.ts";

/// ```typescript
/// skipTrivia(contents: string, start: number): number
/// ```
pub fn skip_trivia(_contents_1: &str, _start_2: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "skipTrivia")
}

/// ```typescript
/// newlines(contents: string, start: number, end: number): number
/// ```
pub fn newlines(_contents_1: &str, _start_2: f64, _end_3: f64) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "newlines")
}

/// ```typescript
/// itemEnd(contents: string, start: number): number | undefined
/// ```
pub fn item_end(_contents_1: &str, _start_2: f64) -> crate::StubResult<Option<f64>> {
    crate::stub(SOURCE, "itemEnd")
}

/// ```typescript
/// listAt(contents: string, offset: number, line: number): ClassifierList | undefined
/// ```
pub fn list_at(
    _contents_1: &str,
    _offset_2: f64,
    _line_3: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "listAt")
}

/// ```typescript
/// classifierLists(contents: string, document: UnknownRecord): ClassifierList[]
/// ```
pub fn classifier_lists(
    _contents_1: &str,
    _document_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "classifierLists")
}

/// ```typescript
/// callback_100_20(value, index)
/// ```
pub fn classifier_lists_callback_100_20(
    _value_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_20")
}

/// ```typescript
/// pythonClassifierVersion(value: string): string | undefined
/// ```
pub fn python_classifier_version(_value_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "pythonClassifierVersion")
}

/// ```typescript
/// classifierDeclarations(path: string, contents: string, document: UnknownRecord): Declaration[]
/// ```
pub fn classifier_declarations(
    _path_1: &str,
    _contents_2: &str,
    _document_3: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "classifierDeclarations")
}

/// ```typescript
/// callback_112_54({ entries })
/// ```
pub fn classifier_declarations_callback_112_54(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_112_54")
}

/// ```typescript
/// callback_113_21({ text, line })
/// ```
pub fn classifier_declarations_callback_112_54_callback_113_21(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_113_21")
}

/// ```typescript
/// parsedClassifierLists(contents: string): ClassifierList[]
/// ```
pub fn parsed_classifier_lists(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parsedClassifierLists")
}
