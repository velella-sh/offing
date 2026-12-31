//! Scaffold for `src/fix/codemods/shared/python-classifiers.ts`.

const SOURCE: &str = "src/fix/codemods/shared/python-classifiers.ts";

/// ```typescript
/// isClassifierFinding(finding: Finding): boolean
/// ```
pub fn is_classifier_finding(_finding_1: &crate::types::Finding) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isClassifierFinding")
}

/// ```typescript
/// removeClassifier(text: string, entry: ClassifierEntry): Edit[]
/// ```
pub fn remove_classifier(
    _text_1: &str,
    _entry_2: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "removeClassifier")
}

/// ```typescript
/// rewritePythonClassifiers(text: string, findings: readonly Finding[], refuse: Refuse | undefined): string
/// ```
pub fn rewrite_python_classifiers(
    _text_1: &str,
    _findings_2: &[crate::types::Finding],
    _refuse_3: Option<&serde_json::Value>,
) -> crate::StubResult<String> {
    crate::stub(SOURCE, "rewritePythonClassifiers")
}

/// ```typescript
/// callback_34_55(list)
/// ```
pub fn rewrite_python_classifiers_callback_34_55(
    _list_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_34_55")
}

/// ```typescript
/// callback_39_7(entry)
/// ```
pub fn rewrite_python_classifiers_callback_39_7(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_7")
}

/// ```typescript
/// callback_46_27(entry)
/// ```
pub fn rewrite_python_classifiers_callback_46_27(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_27")
}

/// ```typescript
/// callback_48_35(entry)
/// ```
pub fn rewrite_python_classifiers_callback_48_35(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_35")
}

/// ```typescript
/// callback_48_72({ text })
/// ```
pub fn rewrite_python_classifiers_callback_48_72(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_48_72")
}

/// ```typescript
/// callback_49_57(list)
/// ```
pub fn rewrite_python_classifiers_callback_49_57(
    _list_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_57")
}

/// ```typescript
/// callback_49_84({ text })
/// ```
pub fn rewrite_python_classifiers_callback_49_57_callback_49_84(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_49_84")
}

/// ```typescript
/// callback_50_57(value, index)
/// ```
pub fn rewrite_python_classifiers_callback_50_57(
    _value_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_50_57")
}
