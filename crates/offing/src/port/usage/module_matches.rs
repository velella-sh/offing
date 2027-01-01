//! Port of `src/usage/module-matches.ts`.

use crate::types::SourceLanguage;

fn separator(language: &SourceLanguage) -> Option<&'static str> {
    match language {
        SourceLanguage::Python => Some("."),
        SourceLanguage::Go => Some("/"),
        SourceLanguage::Java | SourceLanguage::Kotlin => Some("."),
        SourceLanguage::Rust => Some("::"),
        SourceLanguage::Csharp | SourceLanguage::Swift => Some("."),
        _ => None,
    }
}

/// True when `actual` names `expected` or one of its submodules in `language`.
pub fn module_matches(actual: &str, expected: &str, language: &SourceLanguage) -> bool {
    if *language == SourceLanguage::Ruby {
        let actual_name = actual.strip_suffix(".rb").unwrap_or(actual);
        let expected_name = expected.strip_suffix(".rb").unwrap_or(expected);
        return actual_name == expected_name
            || actual_name.starts_with(&format!("{expected_name}/"));
    }
    if *language == SourceLanguage::Php {
        fn normalize(value: &str) -> &str {
            let value = value.trim_start_matches('\\');
            value.strip_suffix(".php").unwrap_or(value)
        }
        let actual_name = normalize(actual);
        let expected_name = normalize(expected);
        return actual_name == expected_name
            || actual_name.starts_with(&format!("{expected_name}\\"))
            || actual_name.starts_with(&format!("{expected_name}/"));
    }
    match separator(language) {
        None => actual == expected,
        Some(separator) => {
            actual == expected || actual.starts_with(&format!("{expected}{separator}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_submodules_per_language() {
        assert!(module_matches(
            "requests.adapters",
            "requests",
            &SourceLanguage::Python
        ));
        assert!(!module_matches(
            "requests_extra",
            "requests",
            &SourceLanguage::Python
        ));
        assert!(module_matches("serde/json", "serde", &SourceLanguage::Go));
        assert!(module_matches(
            "active_record/base.rb",
            "active_record",
            &SourceLanguage::Ruby
        ));
        assert!(module_matches("\\Foo\\Bar", "Foo", &SourceLanguage::Php));
        assert!(module_matches(
            "node:fs",
            "node:fs",
            &SourceLanguage::Javascript
        ));
    }
}
