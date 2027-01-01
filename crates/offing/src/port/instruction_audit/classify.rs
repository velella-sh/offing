//! Port of `src/instruction-audit/classify.ts`.

use crate::port::answer_check::contracts::AnswerBlock;
use crate::port::offing_error::{js_is_whitespace, js_trim};
use regex::Regex;
use serde_json::{Map, Value};
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    pub sections: Vec<String>,
    pub line: i64,
    pub block: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum InstructionData {
    Package { dependency: Value },
    Typed { path: String, content: String },
    Runtime { path: String, content: String },
    Historical { reason: String },
    Unknown { reason: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Instruction {
    pub sections: Vec<String>,
    pub line: i64,
    pub block: usize,
    pub data: InstructionData,
}

impl Instruction {
    pub fn kind(&self) -> &'static str {
        match &self.data {
            InstructionData::Package { .. } => "package",
            InstructionData::Typed { .. } => "typed",
            InstructionData::Runtime { .. } => "runtime",
            InstructionData::Historical { .. } => "historical",
            InstructionData::Unknown { .. } => "unknown",
        }
    }

    pub fn reason(&self) -> Option<&str> {
        match &self.data {
            InstructionData::Historical { reason } | InstructionData::Unknown { reason } => {
                Some(reason)
            }
            _ => None,
        }
    }

    pub fn dependency(&self) -> Option<&Value> {
        match &self.data {
            InstructionData::Package { dependency } => Some(dependency),
            _ => None,
        }
    }

    pub fn path(&self) -> Option<&str> {
        match &self.data {
            InstructionData::Typed { path, .. } | InstructionData::Runtime { path, .. } => {
                Some(path)
            }
            _ => None,
        }
    }

    pub fn content(&self) -> Option<&str> {
        match &self.data {
            InstructionData::Typed { content, .. } | InstructionData::Runtime { content, .. } => {
                Some(content)
            }
            _ => None,
        }
    }

    /// The TypeScript union's plain JSON shape, including field order.
    pub fn to_value(&self) -> Value {
        let mut object = Map::new();
        object.insert(
            "sections".to_owned(),
            Value::Array(
                self.sections
                    .iter()
                    .map(|section| Value::String(section.clone()))
                    .collect(),
            ),
        );
        object.insert("line".to_owned(), Value::from(self.line));
        object.insert("block".to_owned(), Value::from(self.block));
        object.insert("kind".to_owned(), Value::String(self.kind().to_owned()));
        match &self.data {
            InstructionData::Package { dependency } => {
                object.insert("dependency".to_owned(), dependency.clone());
            }
            InstructionData::Typed { path, content }
            | InstructionData::Runtime { path, content } => {
                object.insert("path".to_owned(), Value::String(path.clone()));
                object.insert("content".to_owned(), Value::String(content.clone()));
            }
            InstructionData::Historical { reason } | InstructionData::Unknown { reason } => {
                object.insert("reason".to_owned(), Value::String(reason.clone()));
            }
        }
        Value::Object(object)
    }
}

const INSTALL_FLAGS: [&str; 7] = [
    "--save",
    "--save-dev",
    "--save-exact",
    "--global",
    "-D",
    "-E",
    "-g",
];

static REGISTRY_PACKAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:@[A-Za-z0-9_.-]+/)?[A-Za-z0-9_.-]+(?:@[A-Za-z0-9_.+-]+|==[A-Za-z0-9_.+-]+)?$")
        .expect("registry package pattern")
});
static RUNTIME_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^v?[0-9]+(?:\.[0-9]+){0,2}$").expect("runtime pattern"));
static NPM_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:@[A-Za-z0-9._~-]+/)?[A-Za-z0-9._~-]+$").expect("npm name pattern")
});
static NPM_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9._~^<>=*|+ -]+$").expect("npm version pattern"));
static SCHEME_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z][A-Za-z0-9+.-]*:").expect("scheme pattern"));

fn split_js_whitespace(text: &str) -> Vec<String> {
    if text.is_empty() {
        return vec![String::new()];
    }
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_token = false;
    for character in text.chars() {
        if js_is_whitespace(character) {
            if in_token {
                tokens.push(std::mem::take(&mut current));
                in_token = false;
            }
        } else {
            current.push(character);
            in_token = true;
        }
    }
    if in_token {
        tokens.push(current);
    }
    tokens
}

pub fn shell_tokens(command: &str) -> Vec<String> {
    let trimmed = js_trim(command);
    let without_prompt = match trimmed.strip_prefix('$') {
        Some(rest) if rest.chars().next().is_some_and(js_is_whitespace) => {
            rest.trim_start_matches(js_is_whitespace)
        }
        _ => trimmed,
    };
    split_js_whitespace(without_prompt)
        .into_iter()
        .map(|token| {
            let bytes = token.as_bytes();
            if let Some(&quote) = bytes.first()
                && (quote == b'\'' || quote == b'"')
                && bytes.last() == Some(&quote)
            {
                if token.len() <= 1 {
                    return String::new();
                }
                return token[1..token.len() - 1].to_owned();
            }
            token
        })
        .collect()
}

fn parse_registry_spec(spec: &str) -> Option<Map<String, Value>> {
    if spec.is_empty()
        || spec.starts_with('.')
        || spec.starts_with('/')
        || spec.starts_with('~')
        || SCHEME_PREFIX.is_match(spec)
    {
        return None;
    }
    let (name, version) = if spec.starts_with('@') {
        let slash = spec.find('/')?;
        if slash <= 1 {
            return None;
        }
        match spec[slash + 1..].find('@') {
            Some(offset) => (
                spec[..slash + 1 + offset].to_owned(),
                Some(spec[slash + 1 + offset + 1..].to_owned()),
            ),
            None => (spec.to_owned(), None),
        }
    } else {
        match spec.find('@') {
            Some(offset) => (
                spec[..offset].to_owned(),
                Some(spec[offset + 1..].to_owned()),
            ),
            None => (spec.to_owned(), None),
        }
    };
    if !NPM_NAME.is_match(&name) {
        return None;
    }
    if let Some(version) = &version
        && (version.is_empty()
            || version.contains('/')
            || version.starts_with("npm:")
            || !NPM_VERSION.is_match(version))
    {
        return None;
    }
    let checkable = version.and_then(|version| {
        let trimmed = version.trim();
        if trimmed.is_empty() {
            return None;
        }
        let numeric = Regex::new(r"^[v=^~]?\s*([0-9]+(?:\.[0-9]+){0,2})").ok()?;
        let captures = numeric.captures(trimmed)?;
        let raw = captures.get(1)?.as_str();
        let mut parts: Vec<&str> = raw.split('.').collect();
        while parts.len() < 3 {
            parts.push("0");
        }
        Some(parts.join("."))
    });
    let encoded = if let Some(rest) = name.strip_prefix('@') {
        format!("%40{rest}")
    } else {
        name.clone()
    };
    let mut package = Map::new();
    package.insert(
        "purl".to_owned(),
        Value::String(format!("pkg:npm/{encoded}")),
    );
    if let Some(version) = checkable {
        package.insert("version".to_owned(), Value::String(version));
    }
    package.insert("spec".to_owned(), Value::String(spec.to_owned()));
    Some(package)
}

fn parse_python_spec(spec: &str) -> Option<Map<String, Value>> {
    static REQUIREMENT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^([A-Za-z0-9][A-Za-z0-9._-]*)(?:\[[^\]]*\])?\s*(.*)$")
            .expect("python requirement pattern")
    });
    static CONSTRAINT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:===?|~=|!=|<=?|>=?).+").expect("constraint pattern"));
    static EXACT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^===?\s*([A-Za-z0-9!+._-]+)$").expect("exact version pattern")
    });
    let captures = REQUIREMENT.captures(spec)?;
    let name = captures.get(1)?.as_str();
    let constraint = captures.get(2).map(|value| value.as_str()).unwrap_or("");
    if !constraint.is_empty() && !CONSTRAINT.is_match(constraint) {
        return None;
    }
    let version = EXACT
        .captures(constraint)
        .and_then(|captures| captures.get(1))
        .map(|value| value.as_str().to_owned());
    let mut package = Map::new();
    package.insert("purl".to_owned(), Value::String(format!("pkg:pypi/{name}")));
    if let Some(version) = version {
        package.insert("version".to_owned(), Value::String(version));
    }
    package.insert("spec".to_owned(), Value::String(spec.to_owned()));
    Some(package)
}

/// The public guard parser when implemented; a narrow local parser keeps package
/// classification usable while the concurrent guard-parse port is still a stub.
fn parse_install_adapter(command: &str, args: &[String]) -> Option<Value> {
    match crate::port::guard_parse::parse_install(command, args) {
        Ok(request) => serde_json::to_value(request).ok(),
        Err(error) => {
            let message = format!("{error}");
            if message.contains("is still a stub") {
                parse_install_fallback(command, args)
            } else {
                None
            }
        }
    }
}

fn parse_install_fallback(command: &str, args: &[String]) -> Option<Value> {
    let expected = match command {
        "npm" => "install",
        "pnpm" | "yarn" | "bun" | "uv" => "add",
        "pip" => "install",
        _ => return None,
    };
    let verb = args.first()?;
    let accepts = if command == "npm" {
        matches!(verb.as_str(), "install" | "i" | "add")
    } else {
        verb == expected
    };
    if !accepts {
        return None;
    }
    let python = command == "pip" || command == "uv";
    let mut arguments = vec![{
        let mut entry = Map::new();
        entry.insert("value".to_owned(), Value::String(verb.clone()));
        Value::Object(entry)
    }];
    for spec in &args[1..] {
        let package = if python {
            parse_python_spec(spec)
        } else {
            parse_registry_spec(spec)
        };
        let mut entry = Map::new();
        entry.insert("value".to_owned(), Value::String(spec.clone()));
        if let Some(package) = package {
            entry.insert("package".to_owned(), Value::Object(package));
        }
        arguments.push(Value::Object(entry));
    }
    let mut request = Map::new();
    request.insert("command".to_owned(), Value::String(command.to_owned()));
    request.insert("arguments".to_owned(), Value::Array(arguments));
    Some(Value::Object(request))
}

pub fn install_inputs(tokens: &[String]) -> Vec<Value> {
    let manager = tokens.first().map(String::as_str).unwrap_or("");
    let verb = tokens.get(1).map(String::as_str).unwrap_or("");
    let args = tokens.get(2..).unwrap_or(&[]);
    if manager.is_empty() || verb.is_empty() || args.is_empty() {
        return Vec::new();
    }
    let packages: Vec<String> = args
        .iter()
        .filter(|arg| !INSTALL_FLAGS.contains(&arg.as_str()))
        .cloned()
        .collect();
    if !packages.iter().all(|arg| {
        !arg.starts_with('-') && REGISTRY_PACKAGE.is_match(arg) && arg.encode_utf16().count() <= 256
    }) {
        return Vec::new();
    }
    let normalized_manager = if manager == "pip3" { "pip" } else { manager };
    let mut parse_args = Vec::with_capacity(packages.len() + 1);
    parse_args.push(verb.to_owned());
    parse_args.extend(packages.iter().cloned());
    let Some(request) = parse_install_adapter(normalized_manager, &parse_args) else {
        return Vec::new();
    };
    let entries: Vec<Value> = request
        .get("arguments")
        .and_then(Value::as_array)
        .map(|arguments| {
            arguments
                .iter()
                .filter_map(|argument| {
                    argument
                        .get("package")
                        .filter(|package| package.is_object())
                        .cloned()
                })
                .collect()
        })
        .unwrap_or_default();
    if entries.len() == packages.len() {
        entries
    } else {
        Vec::new()
    }
}

fn shell_instructions(
    content: &str,
    sections: &[String],
    line: i64,
    block: usize,
) -> Vec<Instruction> {
    let tokens = shell_tokens(content);
    let manager = tokens.first().map(String::as_str).unwrap_or("");
    let verb = tokens.get(1).map(String::as_str).unwrap_or("");
    let version = tokens.get(2).map(String::as_str);
    let runtime_path = match manager {
        "nvm" => Some(".nvmrc"),
        "pyenv" => Some(".python-version"),
        _ => None,
    };
    if let Some(path) = runtime_path
        && (verb == "use" || verb == "install")
        && tokens.len() == 3
        && version.is_some_and(|value| RUNTIME_VERSION.is_match(value))
    {
        return vec![Instruction {
            sections: sections.to_vec(),
            line,
            block,
            data: InstructionData::Runtime {
                path: path.to_owned(),
                content: format!("{}\n", version.unwrap_or("")),
            },
        }];
    }
    let packages = install_inputs(&tokens);
    if packages.is_empty() {
        return vec![Instruction {
            sections: sections.to_vec(),
            line,
            block,
            data: InstructionData::Unknown {
                reason: "unsupported-command".to_owned(),
            },
        }];
    }
    packages
        .into_iter()
        .map(|dependency| Instruction {
            sections: sections.to_vec(),
            line,
            block,
            data: InstructionData::Package { dependency },
        })
        .collect()
}

pub fn classify_instruction(block: &AnswerBlock) -> Vec<Instruction> {
    let sections = block.sections.clone();
    let line = block.line;
    let block_number = block.number;
    if block.historical {
        return vec![Instruction {
            sections,
            line,
            block: block_number,
            data: InstructionData::Historical {
                reason: "historical-or-negative-example".to_owned(),
            },
        }];
    }
    if block.kind == "prose" {
        return vec![Instruction {
            sections,
            line,
            block: block_number,
            data: InstructionData::Unknown {
                reason: "ambiguous-prose".to_owned(),
            },
        }];
    }
    if block.kind == "unavailable" {
        return vec![Instruction {
            sections,
            line,
            block: block_number,
            data: InstructionData::Unknown {
                reason: block
                    .reason
                    .clone()
                    .unwrap_or_else(|| "unsupported-block".to_owned()),
            },
        }];
    }
    if block.kind == "typed"
        && let Some(path) = &block.virtual_path
    {
        return vec![Instruction {
            sections,
            line: block.content_line,
            block: block_number,
            data: InstructionData::Typed {
                path: path.clone(),
                content: block.content.clone(),
            },
        }];
    }
    block
        .content
        .split('\n')
        .enumerate()
        .flat_map(|(index, literal)| {
            let content = js_trim(literal);
            if content.is_empty() || content.starts_with('#') {
                return Vec::new();
            }
            shell_instructions(
                content,
                &sections,
                block.content_line + index as i64,
                block_number,
            )
        })
        .collect()
}
