//! Port of `src/usage/tree-sitter.ts` with the native tree-sitter runtime.

use std::collections::HashMap;
use std::ops::ControlFlow;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Instant;

use tree_sitter::{Language, ParseOptions, Parser, Query, Tree};

use crate::port::required::{CoreResult, JsError, required};
use crate::types::SourceLanguage;

/// The seven grammars approved by decision 0153.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Grammar {
    Javascript,
    Typescript,
    Tsx,
    Python,
    Go,
    Java,
    Csharp,
}

impl Grammar {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Javascript => "javascript",
            Self::Typescript => "typescript",
            Self::Tsx => "tsx",
            Self::Python => "python",
            Self::Go => "go",
            Self::Java => "java",
            Self::Csharp => "csharp",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "javascript" => Some(Self::Javascript),
            "typescript" => Some(Self::Typescript),
            "tsx" => Some(Self::Tsx),
            "python" => Some(Self::Python),
            "go" => Some(Self::Go),
            "java" => Some(Self::Java),
            "csharp" => Some(Self::Csharp),
            _ => None,
        }
    }

    pub fn language(self) -> Language {
        match self {
            Self::Javascript => tree_sitter_javascript::LANGUAGE.into(),
            Self::Typescript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Self::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Self::Python => tree_sitter_python::LANGUAGE.into(),
            Self::Go => tree_sitter_go::LANGUAGE.into(),
            Self::Java => tree_sitter_java::LANGUAGE.into(),
            Self::Csharp => tree_sitter_c_sharp::LANGUAGE.into(),
        }
    }
}

/// Same ceiling the regex scanner applies, so both engines skip the same files.
pub const MAXIMUM_PARSE_BYTES: usize = 1_000_000;

/// Wall-clock budget for one parse; a pathological file is skipped instead of stalling a scan.
pub const PARSE_BUDGET_MILLISECONDS: f64 = 5_000.0;

fn query_source(name: &str) -> Option<&'static str> {
    match name {
        "javascript" => Some(include_str!(
            "../../../../../src/usage/queries/javascript.scm"
        )),
        "typescript" => Some(include_str!(
            "../../../../../src/usage/queries/typescript.scm"
        )),
        "python" => Some(include_str!("../../../../../src/usage/queries/python.scm")),
        "go" => Some(include_str!("../../../../../src/usage/queries/go.scm")),
        "java" => Some(include_str!("../../../../../src/usage/queries/java.scm")),
        "csharp" => Some(include_str!("../../../../../src/usage/queries/csharp.scm")),
        _ => None,
    }
}

type QueryCache = Mutex<HashMap<(Grammar, Vec<String>), Arc<Query>>>;

static QUERIES: LazyLock<QueryCache> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Compiles and caches the query files named by `names` for one grammar.
pub fn load_query(grammar: Grammar, names: &[String]) -> CoreResult<Arc<Query>> {
    let key = (grammar, names.to_vec());
    let mut queries = QUERIES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(query) = queries.get(&key) {
        return Ok(Arc::clone(query));
    }
    let mut sources = Vec::with_capacity(names.len());
    for name in names {
        let source = required(query_source(name), &format!("query {name}"))?;
        sources.push(source);
    }
    let joined = sources.join("\n");
    let query = Query::new(&grammar.language(), &joined).map_err(|error| {
        JsError::error(format!("failed to compile tree-sitter query: {error:?}"))
    })?;
    let query = Arc::new(query);
    queries.insert(key, Arc::clone(&query));
    Ok(query)
}

/// Picks the grammar for a source file, or `None` when no tree-sitter grammar covers it.
pub fn grammar_for(language: &SourceLanguage, path: &str) -> CoreResult<Option<Grammar>> {
    let grammar = match language {
        SourceLanguage::Python => Some(Grammar::Python),
        SourceLanguage::Go => Some(Grammar::Go),
        SourceLanguage::Java => Some(Grammar::Java),
        SourceLanguage::Csharp => Some(Grammar::Csharp),
        SourceLanguage::Javascript => Some(Grammar::Javascript),
        SourceLanguage::Typescript => Some(if path.to_lowercase().ends_with(".tsx") {
            Grammar::Tsx
        } else {
            Grammar::Typescript
        }),
        _ => None,
    };
    Ok(grammar)
}

/// Parses source text with a lazily loaded grammar. Returns `None` when the source exceeds
/// [`MAXIMUM_PARSE_BYTES`] or the parse budget expires. Syntax errors return a tree with an error node.
pub fn parse_source(
    grammar: Grammar,
    source: &str,
    budget_milliseconds: Option<f64>,
) -> CoreResult<Option<Tree>> {
    if source.len() > MAXIMUM_PARSE_BYTES {
        return Ok(None);
    }
    let budget = budget_milliseconds.unwrap_or(PARSE_BUDGET_MILLISECONDS);
    let mut parser = Parser::new();
    parser
        .set_language(&grammar.language())
        .map_err(|error| JsError::error(format!("failed to set tree-sitter grammar: {error:?}")))?;
    let start = Instant::now();
    let mut progress = |_: &tree_sitter::ParseState| {
        if start.elapsed().as_secs_f64() * 1000.0 > budget {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let bytes = source.as_bytes();
    let mut read =
        |offset: usize, _: tree_sitter::Point| -> &[u8] { &bytes[offset.min(bytes.len())..] };
    let options = ParseOptions::new().progress_callback(&mut progress);
    Ok(parser.parse_with_options(&mut read, None, Some(options)))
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

/// Converts a UTF-8 byte offset from a native tree-sitter node to the baseline's UTF-16 offset.
pub fn utf16_offset(source: &str, byte_offset: usize) -> usize {
    let end = byte_offset.min(source.len());
    let end = (0..=end)
        .rev()
        .find(|index| source.is_char_boundary(*index))
        .unwrap_or(0);
    source[..end].encode_utf16().count()
}

/// Maps a UTF-8 byte offset from a native tree-sitter node to a one-based line and UTF-16 column.
pub fn locate_byte(source: &str, byte_offset: usize) -> CoreResult<(f64, f64)> {
    Ok(line_locator(source)?(
        utf16_offset(source, byte_offset) as f64
    ))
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
    use tree_sitter::StreamingIterator;

    #[test]
    fn maps_source_languages_to_grammars() {
        assert_eq!(
            grammar_for(&SourceLanguage::Python, "a.py").unwrap(),
            Some(Grammar::Python)
        );
        assert_eq!(
            grammar_for(&SourceLanguage::Typescript, "A.TSX").unwrap(),
            Some(Grammar::Tsx)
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
    fn converts_byte_offsets_to_utf16_columns() {
        let source = "const s = \"héllo 😀\";\nnext();\n";
        let emoji_end = source.find(';').unwrap();
        let (line, column) = locate_byte(source, emoji_end).unwrap();
        let expected_column = source[..emoji_end].encode_utf16().count() as f64 + 1.0;
        assert_eq!((line, column), (1.0, expected_column));
        // `é` counts once and `😀` twice; raw byte columns would disagree here.
        assert_ne!(expected_column, emoji_end as f64 + 1.0);
        assert_eq!(
            utf16_offset(source, emoji_end),
            source[..emoji_end].encode_utf16().count()
        );
        assert_eq!(
            locate_byte(source, source.find("next").unwrap()).unwrap(),
            (2.0, 1.0)
        );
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
    fn parses_every_grammar_and_reports_syntax_errors() {
        let samples = [
            (
                Grammar::Javascript,
                "import fs from 'node:fs';\nfs.exists(path, cb);\n",
                "import_statement",
            ),
            (
                Grammar::Typescript,
                "const x: number = require('request');\n",
                "lexical_declaration",
            ),
            (
                Grammar::Tsx,
                "const view = <div>{value as string}</div>;\n",
                "jsx_element",
            ),
            (
                Grammar::Python,
                "import os\nos.getcwdu()\n",
                "import_statement",
            ),
            (Grammar::Go, "package main\n", "source_file"),
            (Grammar::Java, "class A {}\n", "class_declaration"),
            (Grammar::Csharp, "class A {}\n", "compilation_unit"),
        ];
        for (grammar, source, expected) in samples {
            let tree = parse_source(grammar, source, None).unwrap().unwrap();
            assert!(!tree.root_node().has_error(), "{}", grammar.name());
            assert!(
                tree.root_node().to_sexp().contains(expected),
                "{}: {}",
                grammar.name(),
                tree.root_node().to_sexp()
            );
        }
        let tree = parse_source(Grammar::Python, "def (:\n", None)
            .unwrap()
            .unwrap();
        assert!(tree.root_node().has_error());
    }

    #[test]
    fn skips_oversized_sources_and_honours_the_parse_budget() {
        assert!(
            parse_source(
                Grammar::Javascript,
                &"a".repeat(MAXIMUM_PARSE_BYTES + 1),
                None
            )
            .unwrap()
            .is_none()
        );
        let source = format!("x = [{}]\n", "1, ".repeat(200_000));
        assert!(
            parse_source(Grammar::Python, &source, Some(-1.0))
                .unwrap()
                .is_none()
        );
        let tree = parse_source(Grammar::Python, "x = 1\n", None)
            .unwrap()
            .unwrap();
        assert!(!tree.root_node().has_error());
    }

    #[test]
    fn caches_and_runs_queries_for_every_grammar() {
        let javascript = load_query(Grammar::Javascript, &["javascript".to_owned()]).unwrap();
        let again = load_query(Grammar::Javascript, &["javascript".to_owned()]).unwrap();
        assert!(Arc::ptr_eq(&javascript, &again));
        let source = "import fs from 'node:fs';\nfs.exists(path, cb);\n";
        let tree = parse_source(Grammar::Javascript, source, None)
            .unwrap()
            .unwrap();
        let mut cursor = tree_sitter::QueryCursor::new();
        let mut matches = cursor.matches(&javascript, tree.root_node(), source.as_bytes());
        let mut capture_names = Vec::new();
        while let Some(matched) = matches.next() {
            for capture in matched.captures() {
                capture_names.push(javascript.capture_names()[capture.index as usize].to_owned());
            }
        }
        assert!(capture_names.contains(&"module".to_owned()));
        assert!(capture_names.contains(&"callee".to_owned()));

        for (grammar, names) in [
            (Grammar::Typescript, vec!["javascript", "typescript"]),
            (Grammar::Tsx, vec!["javascript", "typescript"]),
            (Grammar::Python, vec!["python"]),
            (Grammar::Go, vec!["go"]),
            (Grammar::Java, vec!["java"]),
            (Grammar::Csharp, vec!["csharp"]),
        ] {
            let owned: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
            assert!(load_query(grammar, &owned).is_ok(), "{}", grammar.name());
        }
    }

    #[test]
    fn parses_concurrently_and_recovers_after_a_cancelled_parse() {
        let handles: Vec<_> = (1..=3)
            .map(|number| {
                std::thread::spawn(move || {
                    parse_source(Grammar::Python, &format!("x = {number}\n"), None)
                        .unwrap()
                        .is_some()
                })
            })
            .collect();
        for handle in handles {
            assert!(handle.join().unwrap());
        }
        let source = format!("x = [{}]\n", "1, ".repeat(200_000));
        assert!(
            parse_source(Grammar::Python, &source, Some(-1.0))
                .unwrap()
                .is_none()
        );
        assert!(
            parse_source(Grammar::Python, "x = 1\n", None)
                .unwrap()
                .is_some()
        );
    }
}
