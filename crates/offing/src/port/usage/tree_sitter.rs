//! Port of `src/usage/tree-sitter.ts`.
//!
//! The grammar/runtime helpers that do not need a native parser are implemented here. Loading the
//! tree-sitter runtime and compiling the seven approved grammars needs the candidate crates recorded
//! in decision 0153 (`tree-sitter` 0.27.3 and the grammar crates); `Cargo.toml` is a shared file and
//! does not carry them in this package yet, so `parse_source` reports that missing prerequisite
//! instead of silently falling back to another parser.

use crate::port::required::{CoreResult, JsError, required};
use crate::types::SourceLanguage;
use serde_json::Value;

pub type TreeSitterGrammar = &'static str;

/// Same ceiling the regex scanner applies, so both engines skip the same files.
pub const MAXIMUM_PARSE_BYTES: usize = 1_000_000;

/// Wall-clock budget for one parse; a pathological file is skipped instead of stalling a scan.
pub const PARSE_BUDGET_MILLISECONDS: f64 = 5_000.0;

pub const TREE_SITTER_PREREQUISITE: &str = "tree-sitter 0.27.3 and grammar crates tree-sitter-javascript 0.25.0, tree-sitter-typescript 0.23.2, tree-sitter-python 0.25.0, tree-sitter-go 0.25.0, tree-sitter-java 0.23.5, tree-sitter-c-sharp 0.24.0";

fn unsupported() -> JsError {
    JsError::error(format!(
        "native tree-sitter parser requires the approved dependency change: {TREE_SITTER_PREREQUISITE}"
    ))
}

pub fn load_payload(_directory: &str, _file: &str) -> CoreResult<Value> {
    Err(unsupported())
}

pub fn load_runtime() -> CoreResult<Value> {
    Err(unsupported())
}

pub fn load_language(_grammar: &Value) -> CoreResult<Value> {
    Err(unsupported())
}

pub fn load_query(_grammar: &Value, _names: &[String]) -> CoreResult<Value> {
    Err(unsupported())
}

/// Picks the grammar for a source file, or undefined when no tree-sitter grammar covers it.
pub fn grammar_for(language: &SourceLanguage, path: &str) -> CoreResult<Option<Value>> {
    let grammar = match language {
        SourceLanguage::Python => Some("python"),
        SourceLanguage::Go => Some("go"),
        SourceLanguage::Java => Some("java"),
        SourceLanguage::Csharp => Some("csharp"),
        SourceLanguage::Javascript => Some("javascript"),
        SourceLanguage::Typescript => Some(if path.to_lowercase().ends_with(".tsx") {
            "tsx"
        } else {
            "typescript"
        }),
        _ => None,
    };
    Ok(grammar.map(|value| Value::String(value.to_owned())))
}

/// Parses source text with a lazily loaded grammar.
pub fn parse_source(
    grammar: &Value,
    source: &str,
    budget_milliseconds: Option<&Value>,
) -> CoreResult<Option<Value>> {
    let _ = grammar;
    if source.len() > MAXIMUM_PARSE_BYTES {
        return Ok(None);
    }
    let budget = budget_milliseconds
        .and_then(Value::as_f64)
        .unwrap_or(PARSE_BUDGET_MILLISECONDS);
    if budget < 0.0 {
        return Ok(None);
    }
    Err(unsupported())
}

pub type LineLocator = Box<dyn Fn(f64) -> (f64, f64)>;

/// Maps a UTF-16 offset in `source` to a one-based line and UTF-16 column.
pub fn line_locator(source: &str) -> CoreResult<LineLocator> {
    let units: Vec<u16> = source.encode_utf16().collect();
    let mut starts = vec![0usize];
    let mut index = 0;
    while index < units.len() {
        if units[index] == b'\r' as u16 && units.get(index + 1) == Some(&(b'\n' as u16)) {
            index += 2;
            starts.push(index);
        } else if units[index] == b'\n' as u16 {
            index += 1;
            starts.push(index);
        } else {
            index += 1;
        }
    }
    Ok(Box::new(move |offset: f64| {
        let mut low = 0usize;
        let mut high = starts.len() - 1;
        while low < high {
            let middle = (low + high).div_ceil(2);
            if starts[middle] as f64 <= offset {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        ((low + 1) as f64, offset - starts[low] as f64 + 1.0)
    }))
}

/// The trimmed text of a one-based line of a source the caller already split into lines.
pub fn line_excerpt(lines: &[String], line: f64) -> CoreResult<String> {
    if !line.is_finite() || line.fract() != 0.0 || line < 1.0 || line - 1.0 >= lines.len() as f64 {
        return Err(JsError::error("missing the source line"));
    }
    let index = (line - 1.0) as usize;
    let text = required(lines.get(index).cloned(), "the source line")?;
    Ok(crate::port::required::js_trim(&text).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maps_source_languages_to_grammars() {
        assert_eq!(
            grammar_for(&SourceLanguage::Python, "a.py").unwrap(),
            Some(json!("python"))
        );
        assert_eq!(
            grammar_for(&SourceLanguage::Typescript, "A.TSX").unwrap(),
            Some(json!("tsx"))
        );
        assert_eq!(grammar_for(&SourceLanguage::Ruby, "a.rb").unwrap(), None);
    }

    #[test]
    fn locates_lines_and_columns() {
        let locate = line_locator("alpha\nbeta\n\ngamma").unwrap();
        assert_eq!(locate(0.0), (1.0, 1.0));
        assert_eq!(locate(4.0), (1.0, 5.0));
        assert_eq!(locate(6.0), (2.0, 1.0));
        assert_eq!(locate(11.0), (3.0, 1.0));
        assert_eq!(locate(12.0), (4.0, 1.0));
        assert_eq!(locate(14.0), (4.0, 3.0));
        assert_eq!(locate(-1.0), (1.0, 0.0));
        assert_eq!(locate(1.5), (1.0, 2.5));
    }

    #[test]
    fn extracts_trimmed_excerpts() {
        let lines: Vec<String> = "alpha\n  beta  \n\ngamma"
            .split('\n')
            .map(str::to_owned)
            .collect();
        assert_eq!(line_excerpt(&lines, 1.0).unwrap(), "alpha");
        assert_eq!(line_excerpt(&lines, 2.0).unwrap(), "beta");
        assert_eq!(line_excerpt(&lines, 3.0).unwrap(), "");
        assert_eq!(line_excerpt(&lines, 4.0).unwrap(), "gamma");
        assert!(
            line_excerpt(&lines, 5.0)
                .unwrap_err()
                .message
                .contains("missing the source line")
        );
        assert!(
            line_excerpt(&lines, 1.5)
                .unwrap_err()
                .message
                .contains("missing the source line")
        );
    }

    #[test]
    fn skips_oversized_and_cancelled_parses() {
        assert!(
            parse_source(
                &json!("javascript"),
                &"a".repeat(MAXIMUM_PARSE_BYTES + 1),
                None
            )
            .unwrap()
            .is_none()
        );
        assert!(
            parse_source(&json!("python"), "x = 1\n", Some(&json!(-1)))
                .unwrap()
                .is_none()
        );
    }
}
