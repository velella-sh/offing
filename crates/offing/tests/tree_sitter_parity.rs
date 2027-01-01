use std::path::PathBuf;

use offing::differential::{Outcome, replay};
use offing::port::usage::tree_sitter::{Grammar, load_query, parse_source, utf16_offset};
use serde_json::{Value, json};
use tree_sitter::StreamingIterator;

const RECORDING: &str = include_str!("../../../rust/module-cases/tree-sitter.json");

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn required_text<'a>(input: &'a Value, key: &str) -> Result<&'a str, String> {
    input
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("input `{key}` must be a string"))
}

fn adapter(input: &Value) -> Result<Outcome, String> {
    let grammar = required_text(input, "grammar")?;
    let grammar = Grammar::parse(grammar).ok_or_else(|| format!("unknown grammar `{grammar}`"))?;
    let names: Vec<String> = input
        .get("names")
        .and_then(Value::as_array)
        .ok_or("input `names` must be an array")?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| "query name must be a string".to_owned())
        })
        .collect::<Result<_, _>>()?;
    let source = match input.get("source").and_then(Value::as_str) {
        Some(source) => source.to_owned(),
        None => {
            let path = repository_root().join(required_text(input, "path")?);
            std::fs::read_to_string(path).map_err(|error| error.to_string())?
        }
    };
    let Some(tree) = parse_source(grammar, &source, None).map_err(|error| error.message)? else {
        return Ok(Outcome::Undefined);
    };
    let query = load_query(grammar, &names).map_err(|error| error.message)?;
    let mut cursor = tree_sitter::QueryCursor::new();
    let mut matches = Vec::new();
    let mut iter = cursor.matches(&query, tree.root_node(), source.as_bytes());
    while let Some(matched) = iter.next() {
        let captures = matched
            .captures()
            .iter()
            .map(|capture| {
                let name = query.capture_names()[capture.index as usize];
                let text = capture
                    .node
                    .utf8_text(source.as_bytes())
                    .map_err(|error| error.to_string())?;
                let range = [
                    utf16_offset(&source, capture.node.start_byte()),
                    utf16_offset(&source, capture.node.end_byte()),
                ];
                Ok(json!({
                    "name": name,
                    "kind": capture.node.kind(),
                    "text": text,
                    "range": range,
                }))
            })
            .collect::<Result<Vec<Value>, String>>()?;
        matches.push(json!({
            "pattern": matched.pattern_index,
            "captures": captures,
        }));
    }
    Ok(Outcome::Value {
        value: json!({
            "error": tree.root_node().has_error(),
            "matches": matches,
        }),
    })
}

#[test]
fn replays_the_decision_0153_tree_sitter_fixtures() {
    replay(RECORDING, adapter).unwrap();
}

#[test]
fn covers_the_decision_0153_fixture_counts() {
    let recording: Value = serde_json::from_str(RECORDING).unwrap();
    let cases = recording["cases"].as_array().unwrap();
    let tracked = cases
        .iter()
        .filter(|case| {
            case["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("tracked:"))
        })
        .count();
    let matches: usize = cases
        .iter()
        .map(|case| {
            case["expected"]["value"]["matches"]
                .as_array()
                .map_or(0, Vec::len)
        })
        .sum();
    assert_eq!(tracked, 330);
    assert_eq!(cases.len(), 396);
    assert_eq!(matches, 2_797);
}
