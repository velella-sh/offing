//! Port of `src/detectors/nix-bazel/parse.ts`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::LazyLock;

use crate::port::detectors::json_lines::{member, read_json_lines};
use crate::port::required::js_trim;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NixBazelDeclaration {
    pub value: String,
    pub line: usize,
}

static CHANNEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:refs/heads/)?(?:nixos|nixpkgs|release)-(\d{2}\.\d{2})(?:-(?:small|darwin|aarch64))?$",
    )
    .expect("nix channel regex")
});
static CHANNEL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^https://(?:channels\.)?nixos\.org/(?:channels/)?(?:nixos|nixpkgs)-(\d{2}\.\d{2})[-/]",
    )
    .expect("nix channel url regex")
});
static NIXPKGS_GIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)github\.com[/:]nixos/nixpkgs(?:\.git)?/?$").expect("nixpkgs git regex")
});
static BAZEL_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\d+\.(?:\d+|[x*])(?:\.(?:\d+|[x*]))?$").expect("bazel version regex")
});
static BAZEL_COMPATIBILITY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bbazel_compatibility\s*=\s*\[([^\]]*)\]").expect("bazel compatibility regex")
});
static BAZEL_BOUNDS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"["'](<=?)(\d+)\.(\d+)\.(\d+)["']"#).expect("bazel bound regex"));

fn node_kind(node: &Value) -> Option<&str> {
    node.get("kind").and_then(Value::as_str)
}

fn node_value<'a>(node: &'a Value, key: &str) -> Option<&'a str> {
    node.get(key).and_then(Value::as_str)
}

fn text(node: Option<&Value>, key: &str) -> Option<String> {
    let member = member(node, key).ok().flatten()?;
    let value = member.get("value")?;
    if node_kind(value) == Some("string") {
        node_value(value, "value").map(str::to_owned)
    } else {
        None
    }
}

fn member_value(node: Option<&Value>, key: &str) -> Option<Value> {
    member(node, key)
        .ok()
        .flatten()
        .and_then(|entry| entry.get("value").cloned())
}

fn resolve_input(nodes: Option<&Value>, root: &str, input: &Value, depth: usize) -> Option<String> {
    match node_kind(input) {
        Some("string") => return node_value(input, "value").map(str::to_owned),
        Some("array") => {}
        _ => return None,
    }
    if depth > 8 {
        return None;
    }
    let mut name = Some(root.to_owned());
    let items = input.get("items").and_then(Value::as_array)?;
    for step in items {
        if node_kind(step) != Some("string") {
            return None;
        }
        let current = name?;
        let step_name = node_value(step, "value")?;
        let node = member_value(nodes, &current);
        let inputs = member_value(node.as_ref(), "inputs");
        let next = member_value(inputs.as_ref(), step_name);
        name = match next {
            Some(next) => resolve_input(nodes, root, &next, depth + 1),
            None => None,
        };
    }
    name
}

fn channel_of(original: Option<&Value>) -> Option<NixBazelDeclaration> {
    let kind = text(original, "type");
    let owner_lower = text(original, "owner").map(|value| value.to_lowercase());
    let repo_lower = text(original, "repo").map(|value| value.to_lowercase());
    let is_nixpkgs = (kind.as_deref() == Some("github")
        && owner_lower.as_deref() == Some("nixos")
        && repo_lower.as_deref() == Some("nixpkgs"))
        || (kind.as_deref() == Some("indirect")
            && text(original, "id").as_deref() == Some("nixpkgs"))
        || (kind.as_deref() == Some("git")
            && NIXPKGS_GIT.is_match(&text(original, "url").unwrap_or_default()));
    let key = if is_nixpkgs { "ref" } else { "url" };
    let raw = text(original, key).unwrap_or_default();
    let regex = if is_nixpkgs { &*CHANNEL } else { &*CHANNEL_URL };
    let channel = regex
        .captures(&raw)
        .and_then(|captures| captures.get(1))
        .map(|group| group.as_str().to_owned())?;
    let line = member(original, key)
        .ok()
        .flatten()
        .and_then(|entry| entry.pointer("/value/line").and_then(Value::as_u64))?
        as usize;
    Some(NixBazelDeclaration {
        value: channel,
        line,
    })
}

/// The channels of the nixpkgs inputs the root flake itself declares.
pub fn parse_flake_lock(contents: &str) -> Vec<NixBazelDeclaration> {
    let lock = read_json_lines(contents, &json!({"comments": false}))
        .ok()
        .flatten();
    let nodes = member_value(lock.as_ref(), "nodes");
    let root = text(lock.as_ref(), "root").unwrap_or_else(|| "root".to_owned());
    let root_node = member_value(nodes.as_ref(), &root);
    let inputs = member_value(root_node.as_ref(), "inputs");
    let Some(inputs) = inputs else {
        return Vec::new();
    };
    if node_kind(&inputs) != Some("object") {
        return Vec::new();
    }
    let mut names = Vec::new();
    let mut seen = HashSet::new();
    if let Some(members) = inputs.get("members").and_then(Value::as_array) {
        for entry in members {
            let Some(value) = entry.get("value") else {
                continue;
            };
            if let Some(name) = resolve_input(nodes.as_ref(), &root, value, 0)
                && seen.insert(name.clone())
            {
                names.push(name);
            }
        }
    }
    let mut result = Vec::new();
    for name in names {
        let node = member_value(nodes.as_ref(), &name);
        let original = member_value(node.as_ref(), "original");
        if let Some(declaration) = channel_of(original.as_ref()) {
            result.push(declaration);
        }
    }
    result
}

/// Bazelisk reads the first line of `.bazelversion`.
pub fn parse_bazel_version(contents: &str) -> Vec<NixBazelDeclaration> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let first = js_trim(contents.split('\n').next().unwrap_or(""));
    if BAZEL_VERSION.is_match(first) {
        vec![NixBazelDeclaration {
            value: first.replace(['x', '*'], "0"),
            line: 1,
        }]
    } else {
        Vec::new()
    }
}

fn strip_module_comments(contents: &str) -> String {
    let chars: Vec<char> = contents.chars().collect();
    let mut out = String::with_capacity(contents.len());
    let mut index = 0usize;
    while index < chars.len() {
        let character = chars[index];
        if character == '"' || character == '\'' {
            let quote = character;
            let start = index;
            index += 1;
            let mut closed = false;
            while index < chars.len() {
                let next = chars[index];
                if next == '\n' {
                    break;
                }
                if next == '\\' {
                    index += 1;
                    if index < chars.len() && chars[index] != '\n' {
                        index += 1;
                    }
                    continue;
                }
                index += 1;
                if next == quote {
                    closed = true;
                    break;
                }
            }
            if closed {
                out.extend(&chars[start..index]);
            } else {
                out.push(quote);
            }
            continue;
        }
        if character == '#' {
            while index < chars.len() && chars[index] != '\n' {
                index += 1;
            }
            continue;
        }
        out.push(character);
        index += 1;
    }
    out
}

/// The newest Bazel major that the upper bound of `module(bazel_compatibility = [...])` still allows.
pub fn parse_module_bazel(contents: &str) -> Vec<NixBazelDeclaration> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let code = strip_module_comments(contents);
    let Some(captures) = BAZEL_COMPATIBILITY.captures(&code) else {
        return Vec::new();
    };
    let whole = captures.get(0).unwrap();
    let list = captures.get(1).map(|group| group.as_str()).unwrap_or("");
    let mut bounds = Vec::new();
    for bound in BAZEL_BOUNDS.captures_iter(list) {
        let operator = bound.get(1).map(|group| group.as_str()).unwrap_or("");
        let major: i64 = bound
            .get(2)
            .and_then(|group| group.as_str().parse().ok())
            .unwrap_or(0);
        let minor: i64 = bound
            .get(3)
            .and_then(|group| group.as_str().parse().ok())
            .unwrap_or(0);
        let patch: i64 = bound
            .get(4)
            .and_then(|group| group.as_str().parse().ok())
            .unwrap_or(0);
        bounds.push(if operator == "<" && minor == 0 && patch == 0 {
            major - 1
        } else {
            major
        });
    }
    let Some(minimum) = bounds.into_iter().min() else {
        return Vec::new();
    };
    let line = code[..whole.start()]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1;
    vec![NixBazelDeclaration {
        value: format!("{minimum}.0.0"),
        line,
    }]
}
