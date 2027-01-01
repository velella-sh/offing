//! Port of `src/detectors/serverless/parse-template.ts`.

use serde::{Deserialize, Serialize};

use crate::port::detectors::github_actions_matrix::{Node, ScalarType, ScalarValue};
use crate::port::detectors::kubernetes::index::yaml;
use crate::port::required::js_trim;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

const FUNCTION_TYPES: &[&str] = &["AWS::Serverless::Function", "AWS::Lambda::Function"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuntimeDeclaration {
    pub value: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NamedFunction {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runtime: Option<String>,
    pub line: usize,
}

fn literal(map: &Node, key: &str) -> Option<RuntimeDeclaration> {
    let node = yaml::map_get_node(map, key)?;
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
    let value = js_trim(raw);
    if value.is_empty() || value.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
        return None;
    }
    Some(RuntimeDeclaration {
        value: value.to_owned(),
        line: node.line,
    })
}

fn as_map(node: Option<&Node>) -> Option<&Node> {
    node.filter(|node| node.is_map())
}

fn global_runtime(root: &Node) -> Option<RuntimeDeclaration> {
    let globals = as_map(yaml::map_get_node(root, "Globals"))?;
    let function = as_map(yaml::map_get_node(globals, "Function"))?;
    literal(function, "Runtime")
}

fn is_function_resource(resource: &Node) -> bool {
    let Some(resource_type) = yaml::map_get_node(resource, "Type") else {
        return false;
    };
    let Some(scalar) = resource_type.scalar() else {
        return false;
    };
    match &scalar.value {
        ScalarValue::String(value) if !value.starts_with(yaml::ALIAS_MARKER) => {
            FUNCTION_TYPES.contains(&value.as_str())
        }
        _ => false,
    }
}

fn function_runtime(node: Option<&Node>) -> Option<RuntimeDeclaration> {
    let resource = as_map(node)?;
    if !is_function_resource(resource) {
        return None;
    }
    let properties = as_map(yaml::map_get_node(resource, "Properties"))?;
    literal(properties, "Runtime")
}

/// Functions with a literal `FunctionName`, each with its own runtime or the inherited `Globals` one.
pub fn named_functions(contents: &str) -> Vec<NamedFunction> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let Ok(Some(document)) = yaml::parse_single(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let root = &document.contents;
    let inherited = global_runtime(root);
    let Some(resources) = as_map(yaml::map_get_node(root, "Resources")) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for item in resources.map_entries().into_iter().flatten() {
        let Some(resource) = as_map(Some(&item.value)) else {
            continue;
        };
        if !is_function_resource(resource) {
            continue;
        }
        let Some(properties) = as_map(yaml::map_get_node(resource, "Properties")) else {
            continue;
        };
        let Some(name) = literal(properties, "FunctionName") else {
            continue;
        };
        let runtime = if yaml::map_has_key(properties, "Runtime") {
            literal(properties, "Runtime")
        } else {
            inherited.clone()
        };
        let line = runtime
            .as_ref()
            .map(|runtime| runtime.line)
            .unwrap_or(name.line);
        result.push(NamedFunction {
            name: name.value,
            runtime: runtime.map(|runtime| runtime.value),
            line,
        });
    }
    result
}

/// Parse SAM and CloudFormation Runtime declarations without file, network, or process I/O.
pub fn parse_template(contents: &str) -> Vec<RuntimeDeclaration> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let Ok(Some(document)) = yaml::parse_single(contents) else {
        return Vec::new();
    };
    if !document.contents.is_map() {
        return Vec::new();
    }
    let root = &document.contents;
    let mut declarations = Vec::new();
    if let Some(inherited) = global_runtime(root) {
        declarations.push(inherited);
    }
    let Some(resources) = as_map(yaml::map_get_node(root, "Resources")) else {
        return declarations;
    };
    for item in resources.map_entries().into_iter().flatten() {
        if let Some(runtime) = function_runtime(Some(&item.value)) {
            declarations.push(runtime);
        }
    }
    declarations
}
