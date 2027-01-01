//! Port of `src/detectors/serverless/parse-code.ts`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::LazyLock;
use tree_sitter::Node;

use crate::port::detectors::serverless::parse_serverless_yml::RuntimeDeclaration;
use crate::port::required::CoreResult;
use crate::port::usage::tree_sitter::{Grammar, parse_source};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CodeUnknown {
    pub reference: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CodeRuntimes {
    pub declarations: Vec<RuntimeDeclaration>,
    pub unknown: Vec<CodeUnknown>,
}

static CDK_IMPORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?m)["'](?:aws-cdk-lib|@aws-cdk/)|^\s*(?:from|import)\s+aws_cdk\b"#)
        .expect("cdk import regex")
});
static PULUMI_IMPORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?m)["']@pulumi/(?:aws|gcp)\b|^\s*(?:from|import)\s+pulumi_(?:aws|gcp)\b"#)
        .expect("pulumi import regex")
});

const MAXIMUM_REFERENCE: usize = 200;

fn text<'a>(node: Node, source: &'a [u8]) -> &'a str {
    node.utf8_text(source).unwrap_or("")
}

static CDK_MEMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(NODEJS|PYTHON|RUBY|GO|JAVA|DOTNET_CORE|DOTNET|PROVIDED)((?:_[A-Z0-9]+)*)$")
        .expect("cdk member regex")
});

fn cdk_runtime(member: &str) -> Option<String> {
    let captures = CDK_MEMBER.captures(member)?;
    if member.ends_with("LATEST") {
        return None;
    }
    let family = captures
        .get(1)?
        .as_str()
        .to_lowercase()
        .replacen('_', "", 1);
    let parts: Vec<&str> = captures
        .get(2)
        .map(|group| group.as_str())
        .unwrap_or("")
        .split('_')
        .skip(1)
        .collect();
    if family == "provided" {
        let mut values = vec!["provided".to_owned()];
        values.extend(parts.iter().map(|part| (*part).to_owned()));
        return Some(values.join(".").to_lowercase());
    }
    let major = parts.first().copied();
    let minor = parts.get(1).copied();
    let Some(major) = major else {
        return (family == "nodejs").then(|| family.clone());
    };
    if family == "java" {
        if minor == Some("CORRETTO") {
            return Some(format!("java{major}.al2"));
        }
        let mut values = vec![format!("java{major}")];
        values.extend(parts.iter().skip(1).map(|part| (*part).to_owned()));
        return Some(values.join(".").to_lowercase());
    }
    if family == "dotnetcore" {
        return Some(format!("{family}{major}.{}", minor.unwrap_or("0")));
    }
    let mut values = vec![format!("{family}{major}")];
    if let Some(minor) = minor {
        values.push(minor.to_lowercase());
    }
    Some(values.join("."))
}

fn replace_digit_d(name: &str) -> String {
    let bytes = name.as_bytes();
    for index in 0..bytes.len().saturating_sub(2) {
        if bytes[index].is_ascii_digit()
            && bytes[index + 1] == b'd'
            && (bytes[index + 2].is_ascii_digit() || bytes[index + 2] == b'x')
        {
            let mut out = String::new();
            out.push_str(&name[..index + 1]);
            out.push('.');
            out.push_str(&name[index + 2..]);
            return out;
        }
    }
    name.to_owned()
}

fn replace_digit_al(name: &str) -> String {
    let bytes = name.as_bytes();
    for index in 0..bytes.len().saturating_sub(3) {
        if bytes[index].is_ascii_digit()
            && bytes[index + 1] == b'a'
            && bytes[index + 2] == b'l'
            && bytes[index + 3].is_ascii_digit()
        {
            let mut out = String::new();
            out.push_str(&name[..index + 1]);
            out.push('.');
            out.push_str(&name[index + 1..]);
            return out;
        }
    }
    name.to_owned()
}

fn pulumi_runtime(member: &str) -> Option<String> {
    let name = member.replace('_', "").to_lowercase();
    if name.starts_with("custom") {
        return Some(if name == "customruntime" {
            "provided".to_owned()
        } else {
            name.replacen("custom", "provided.", 1)
        });
    }
    let known = [
        "nodejs",
        "python",
        "ruby",
        "go",
        "java",
        "dotnet",
        "dotnetcore",
    ];
    let matches_known = known.iter().any(|family| {
        name.strip_prefix(family)
            .and_then(|rest| rest.chars().next())
            .is_some_and(|character| character.is_ascii_digit())
    });
    if !matches_known {
        return None;
    }
    Some(replace_digit_al(&replace_digit_d(&name)))
}

fn last_segment(node: Node, source: &[u8]) -> String {
    let value = text(node, source);
    let start = value.rfind('.').map(|index| index + 1).unwrap_or(0);
    value[start..].to_owned()
}

fn string_value(node: Node, source: &[u8]) -> Option<String> {
    let kind = node.kind();
    if kind != "string" && kind != "template_string" {
        return None;
    }
    for index in 0..node.named_child_count() {
        if let Some(child) = node.named_child(index as u32)
            && matches!(child.kind(), "template_substitution" | "interpolation")
        {
            return None;
        }
    }
    let raw = text(node, source);
    let stripped = raw.trim_start_matches(['r', 'R', 'u', 'U', 'b', 'B', 'f', 'F']);
    let mut chars = stripped.chars();
    let quote = chars.next()?;
    if !matches!(quote, '"' | '\'' | '`') {
        return None;
    }
    if !stripped.ends_with(quote) || stripped.len() < quote.len_utf8() * 2 {
        return None;
    }
    let content = &stripped[quote.len_utf8()..stripped.len() - quote.len_utf8()];
    Some(content.to_owned())
}

fn sdk_runtime(node: Node, sdk: &str, source: &[u8]) -> Option<String> {
    if matches!(node.kind(), "member_expression" | "attribute") {
        let owner = node.child_by_field_name("object")?;
        let member = node
            .child_by_field_name("property")
            .or_else(|| node.child_by_field_name("attribute"))?;
        if last_segment(owner, source) != "Runtime" {
            return None;
        }
        let member_text = text(member, source);
        return if sdk == "pulumi" {
            pulumi_runtime(member_text)
        } else {
            cdk_runtime(member_text)
        };
    }
    let callee = node
        .child_by_field_name("constructor")
        .or_else(|| node.child_by_field_name("function"))?;
    if last_segment(callee, source) != "Runtime" {
        return None;
    }
    let first = node
        .child_by_field_name("arguments")
        .and_then(|arguments| arguments.named_child(0))?;
    string_value(first, source)
}

fn property<'a>(node: Node<'a>, source: &[u8]) -> Option<(String, Node<'a>)> {
    if node.kind() == "shorthand_property_identifier" {
        return Some((text(node, source).to_owned(), node));
    }
    let key = node
        .child_by_field_name("key")
        .or_else(|| node.child_by_field_name("name"))?;
    let value = node.child_by_field_name("value")?;
    if node.kind() != "pair" && node.kind() != "keyword_argument" {
        return None;
    }
    let raw = text(key, source);
    let stripped = raw.trim_matches(|character| character == '"' || character == '\'');
    Some((stripped.to_owned(), value))
}

fn properties<'a>(node: Node<'a>, source: &[u8]) -> Vec<(String, Node<'a>)> {
    let holder = node.child_by_field_name("arguments").unwrap_or(node);
    let mut found = Vec::new();
    for index in 0..holder.named_child_count() {
        let Some(child) = holder.named_child(index as u32) else {
            continue;
        };
        if holder.kind() == "arguments" && child.kind() == "object" {
            found.extend(properties(child, source));
            continue;
        }
        if let Some(pair) = property(child, source) {
            found.push(pair);
        }
    }
    found
}

struct Collector {
    sdk: &'static str,
    result: CodeRuntimes,
    seen: HashSet<usize>,
}

fn prefix_utf16(text: &str, maximum: usize) -> String {
    let mut end = 0usize;
    let mut units = 0usize;
    for character in text.chars() {
        let length = character.len_utf16();
        if units + length > maximum {
            break;
        }
        units += length;
        end += character.len_utf8();
    }
    text[..end].to_owned()
}

fn declare(collector: &mut Collector, value: Node, platform: Option<&str>, source: &[u8]) {
    let line = value.start_position().row + 1;
    if collector.seen.contains(&value.start_byte()) {
        return;
    }
    collector.seen.insert(value.start_byte());
    let literal = string_value(value, source).or_else(|| sdk_runtime(value, collector.sdk, source));
    match literal {
        None => collector.result.unknown.push(CodeUnknown {
            reference: prefix_utf16(text(value, source), MAXIMUM_REFERENCE),
            line,
        }),
        Some(literal) => collector.result.declarations.push(RuntimeDeclaration {
            value: literal,
            line,
            platform: platform.map(str::to_owned),
            stack: None,
        }),
    }
}

fn read_function(collector: &mut Collector, node: Node, source: &[u8]) {
    let Some(callee) = node
        .child_by_field_name("constructor")
        .or_else(|| node.child_by_field_name("function"))
    else {
        return;
    };
    if !last_segment(callee, source).ends_with("Function") {
        return;
    }
    let platform = if text(callee, source).contains("cloudfunctions") {
        "gcp"
    } else {
        "aws"
    };
    for (name, value) in properties(node, source) {
        if name == "runtime" {
            declare(collector, value, Some(platform), source);
        }
        if name != "buildConfig" && name != "build_config" {
            continue;
        }
        for (inner, runtime) in properties(value, source) {
            if inner == "runtime" {
                declare(collector, runtime, Some(platform), source);
            }
        }
    }
}

fn is_serverless_runtime(pair: Node, source: &[u8]) -> bool {
    let Some(owner) = pair.parent().and_then(|parent| parent.parent()) else {
        return false;
    };
    if owner.kind() != "pair" {
        return false;
    }
    let name = property(owner, source).map(|pair| pair.0);
    let outer = owner.parent().and_then(|parent| parent.parent());
    if name.as_deref() == Some("provider") {
        return true;
    }
    outer.is_some_and(|outer| {
        outer.kind() == "pair"
            && property(outer, source)
                .map(|pair| pair.0 == "functions")
                .unwrap_or(false)
    })
}

fn visit(collector: &mut Collector, node: Node, source: &[u8]) {
    let found = property(node, source);
    if collector.sdk == "serverless" {
        if let Some((name, value)) = &found
            && name == "runtime"
            && is_serverless_runtime(node, source)
        {
            declare(collector, *value, None, source);
        }
        return;
    }
    if matches!(node.kind(), "new_expression" | "call") {
        read_function(collector, node, source);
    }
    if let Some((name, value)) = &found
        && name == "runtime"
        && sdk_runtime(*value, collector.sdk, source).is_some()
    {
        declare(collector, *value, Some("aws"), source);
    }
}

fn sdk_of(file_name: &str, contents: &str) -> Option<&'static str> {
    if file_name == "serverless.ts" {
        return Some("serverless");
    }
    if PULUMI_IMPORT.is_match(contents) {
        return Some("pulumi");
    }
    if CDK_IMPORT.is_match(contents) {
        return Some("cdk");
    }
    None
}

fn grammar_of(file_name: &str) -> Grammar {
    if file_name.ends_with(".py") {
        Grammar::Python
    } else if file_name.ends_with("ts") {
        Grammar::Typescript
    } else {
        Grammar::Javascript
    }
}

/// Parse one source file; a file that imports neither CDK nor Pulumi is not parsed at all.
pub fn parse_code(file_name: &str, contents: &str) -> CoreResult<CodeRuntimes> {
    let mut result = CodeRuntimes {
        declarations: Vec::new(),
        unknown: Vec::new(),
    };
    let lower = file_name.to_lowercase();
    let Some(sdk) = sdk_of(&lower, contents) else {
        return Ok(result);
    };
    let Some(tree) = parse_source(grammar_of(&lower), contents, None)? else {
        return Ok(result);
    };
    if tree.root_node().has_error() {
        return Ok(result);
    }
    let source = contents.as_bytes();
    let mut collector = Collector {
        sdk,
        result: CodeRuntimes {
            declarations: Vec::new(),
            unknown: Vec::new(),
        },
        seen: HashSet::new(),
    };
    let mut pending = vec![tree.root_node()];
    while let Some(node) = pending.pop() {
        visit(&mut collector, node, source);
        for index in (0..node.named_child_count()).rev() {
            if let Some(child) = node.named_child(index as u32) {
                pending.push(child);
            }
        }
    }
    result = collector.result;
    Ok(result)
}
