//! Port of `src/detectors/serverless/parse-serverless-yml.ts`.

use serde::{Deserialize, Serialize};

use crate::port::detectors::github_actions_matrix::{Node, ScalarType, ScalarValue};
use crate::port::detectors::kubernetes::index::yaml;
use crate::port::required::js_trim;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuntimeDeclaration {
    pub value: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stack: Option<String>,
}

fn scalar_literal(node: &Node) -> Option<&str> {
    let scalar = node.scalar()?;
    let ScalarValue::String(raw) = &scalar.value else {
        return None;
    };
    if raw.starts_with(yaml::ALIAS_MARKER) {
        return None;
    }
    if !matches!(
        scalar.scalar_type,
        ScalarType::Plain | ScalarType::QuoteDouble | ScalarType::QuoteSingle
    ) {
        return None;
    }
    if scalar.scalar_type == ScalarType::Plain && raw.starts_with('!') && !raw.starts_with("!!str")
    {
        return None;
    }
    Some(raw)
}

fn is_dynamic(value: &str) -> bool {
    value.contains("${") || value.contains('$') || value.contains("#{")
}

fn is_floating(value: &str) -> bool {
    value == "latest" || value.ends_with("-latest")
}

fn literal(map: &Node, key: &str) -> Option<RuntimeDeclaration> {
    let node = yaml::map_get_node(map, key)?;
    let raw = scalar_literal(node)?;
    let value = js_trim(raw);
    if value.is_empty()
        || value.encode_utf16().count() > MAXIMUM_LINE_LENGTH
        || is_dynamic(value)
        || is_floating(value)
    {
        return None;
    }
    Some(RuntimeDeclaration {
        value: value.to_owned(),
        line: node.line,
        platform: None,
        stack: None,
    })
}

fn from_yaml(
    contents: &str,
    read: impl FnOnce(&Node) -> Vec<RuntimeDeclaration>,
) -> Vec<RuntimeDeclaration> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let Ok(Some(document)) = yaml::parse_single(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    read(&document.contents)
}

/// Parse Serverless Framework runtime declarations without file, network, or process I/O.
pub fn parse_serverless_yml(contents: &str) -> Vec<RuntimeDeclaration> {
    from_yaml(contents, |root| {
        let mut declarations = Vec::new();
        let provider = yaml::map_get_node(root, "provider").filter(|node| node.is_map());
        if let Some(provider) = provider
            && let Some(runtime) = literal(provider, "runtime")
        {
            declarations.push(runtime);
        }
        let Some(functions) = yaml::map_get_node(root, "functions").filter(|node| node.is_map())
        else {
            return declarations;
        };
        for item in functions.map_entries().into_iter().flatten() {
            if !item.value.is_map() {
                continue;
            }
            if let Some(runtime) = literal(&item.value, "runtime") {
                declarations.push(runtime);
            }
        }
        declarations
    })
}

/// The top-level `runtime` of an App Engine `app.yaml`.
pub fn parse_app_yaml(contents: &str) -> Vec<RuntimeDeclaration> {
    from_yaml(contents, |root| {
        let mut runtime = literal(root, "runtime");
        if let Some(runtime) = &mut runtime {
            runtime.platform = Some("gae".to_owned());
        }
        runtime.into_iter().collect()
    })
}
