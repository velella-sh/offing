//! Port of `src/detectors/python/parse-notebook.ts`.

use crate::port::detectors::python::shared::parse_requirement;
use crate::port::detectors::python::types::NotebookLocation;
use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotebookLine {
    pub text: String,
    pub line: f64,
    pub notebook: NotebookLocation,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotebookPackage {
    pub name: String,
    pub constraint: String,
    pub source: NotebookLine,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CondaPython {
    pub constraint: String,
    pub source: NotebookLine,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kernel {
    pub version: String,
    pub line: f64,
    pub json_pointer: String,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notebook {
    pub code: Vec<NotebookLine>,
    pub packages: Vec<NotebookPackage>,
    pub conda_python: Vec<CondaPython>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kernel: Option<Kernel>,
}

#[derive(Debug)]
enum NodeKind {
    Object(Vec<(String, Node)>),
    Array(Vec<Node>),
    String(String),
    Number,
    Bool,
    Null,
}

#[derive(Debug)]
struct Node {
    offset: usize,
    kind: NodeKind,
}

impl Node {
    fn value(&self) -> Option<&str> {
        match &self.kind {
            NodeKind::String(value) => Some(value),
            _ => None,
        }
    }

    fn get(&self, key: &str) -> Option<&Node> {
        let NodeKind::Object(entries) = &self.kind else {
            return None;
        };
        entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, node)| node)
    }

    fn path(&self, path: &[&str]) -> Option<&Node> {
        let mut current = self;
        for key in path {
            current = current.get(key)?;
        }
        Some(current)
    }
}

struct Parser<'a> {
    text: &'a str,
    bytes: &'a [u8],
    position: usize,
    depth: usize,
}

type ParseResult<T> = Result<T, ()>;

impl<'a> Parser<'a> {
    fn skip(&mut self) {
        while self.position < self.bytes.len()
            && matches!(self.bytes[self.position], b' ' | b'\t' | b'\r' | b'\n')
        {
            self.position += 1;
        }
    }

    fn parse_value(&mut self) -> ParseResult<Node> {
        if self.depth > 512 {
            return Err(());
        }
        self.skip();
        let offset = self.position;
        let Some(byte) = self.bytes.get(self.position).copied() else {
            return Err(());
        };
        match byte {
            b'{' => self.parse_object(),
            b'[' => self.parse_array(),
            b'"' => Ok(Node {
                offset,
                kind: NodeKind::String(self.parse_string()?),
            }),
            b't' => {
                self.expect_literal("true")?;
                Ok(Node {
                    offset,
                    kind: NodeKind::Bool,
                })
            }
            b'f' => {
                self.expect_literal("false")?;
                Ok(Node {
                    offset,
                    kind: NodeKind::Bool,
                })
            }
            b'n' => {
                self.expect_literal("null")?;
                Ok(Node {
                    offset,
                    kind: NodeKind::Null,
                })
            }
            b'-' | b'0'..=b'9' => {
                self.parse_number()?;
                Ok(Node {
                    offset,
                    kind: NodeKind::Number,
                })
            }
            _ => Err(()),
        }
    }

    fn expect_literal(&mut self, literal: &str) -> ParseResult<()> {
        if self.text[self.position..].starts_with(literal) {
            self.position += literal.len();
            Ok(())
        } else {
            Err(())
        }
    }

    fn parse_number(&mut self) -> ParseResult<()> {
        let start = self.position;
        if self.bytes.get(self.position) == Some(&b'-') {
            self.position += 1;
        }
        match self.bytes.get(self.position).copied() {
            Some(b'0') => self.position += 1,
            Some(b'1'..=b'9') => {
                while self
                    .bytes
                    .get(self.position)
                    .is_some_and(u8::is_ascii_digit)
                {
                    self.position += 1;
                }
            }
            _ => return Err(()),
        }
        if self.bytes.get(self.position) == Some(&b'.') {
            self.position += 1;
            let digits = self.position;
            while self
                .bytes
                .get(self.position)
                .is_some_and(u8::is_ascii_digit)
            {
                self.position += 1;
            }
            if self.position == digits {
                return Err(());
            }
        }
        if matches!(self.bytes.get(self.position), Some(b'e' | b'E')) {
            self.position += 1;
            if matches!(self.bytes.get(self.position), Some(b'+' | b'-')) {
                self.position += 1;
            }
            let digits = self.position;
            while self
                .bytes
                .get(self.position)
                .is_some_and(u8::is_ascii_digit)
            {
                self.position += 1;
            }
            if self.position == digits {
                return Err(());
            }
        }
        if self.position == start {
            return Err(());
        }
        Ok(())
    }

    fn parse_string(&mut self) -> ParseResult<String> {
        if self.bytes.get(self.position) != Some(&b'"') {
            return Err(());
        }
        self.position += 1;
        let mut output = String::new();
        loop {
            let Some(byte) = self.bytes.get(self.position).copied() else {
                return Err(());
            };
            self.position += 1;
            match byte {
                b'"' => return Ok(output),
                b'\\' => {
                    let Some(escaped) = self.bytes.get(self.position).copied() else {
                        return Err(());
                    };
                    self.position += 1;
                    match escaped {
                        b'"' => output.push('"'),
                        b'\\' => output.push('\\'),
                        b'/' => output.push('/'),
                        b'b' => output.push('\u{8}'),
                        b'f' => output.push('\u{c}'),
                        b'n' => output.push('\n'),
                        b'r' => output.push('\r'),
                        b't' => output.push('\t'),
                        b'u' => {
                            let value = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&value) {
                                let next = self.position;
                                let mut low = None;
                                if self.bytes.get(next) == Some(&b'\\')
                                    && self.bytes.get(next + 1) == Some(&b'u')
                                {
                                    self.position += 2;
                                    let parsed = self.parse_hex4()?;
                                    if (0xDC00..=0xDFFF).contains(&parsed) {
                                        low = Some(parsed);
                                    } else {
                                        self.position = next;
                                    }
                                }
                                if let Some(low) = low {
                                    let code = 0x10000
                                        + (((value - 0xD800) as u32) << 10)
                                        + (low - 0xDC00) as u32;
                                    output.push(char::from_u32(code).ok_or(())?);
                                } else {
                                    output.push('\u{FFFD}');
                                }
                            } else if (0xDC00..=0xDFFF).contains(&value) {
                                output.push('\u{FFFD}');
                            } else {
                                output.push(char::from_u32(value as u32).ok_or(())?);
                            }
                        }
                        _ => return Err(()),
                    }
                }
                byte if byte < 0x20 => return Err(()),
                _ => {
                    self.position -= 1;
                    let rest = &self.text[self.position..];
                    let character = rest.chars().next().ok_or(())?;
                    output.push(character);
                    self.position += character.len_utf8();
                }
            }
        }
    }

    fn parse_hex4(&mut self) -> ParseResult<u16> {
        let mut value = 0u16;
        for _ in 0..4 {
            let digit = self.bytes.get(self.position).copied().ok_or(())?;
            self.position += 1;
            let digit = char::from(digit).to_digit(16).ok_or(())? as u16;
            value = value * 16 + digit;
        }
        Ok(value)
    }

    fn parse_object(&mut self) -> ParseResult<Node> {
        let offset = self.position;
        self.depth += 1;
        self.position += 1;
        self.skip();
        let mut entries = Vec::new();
        if self.bytes.get(self.position) == Some(&b'}') {
            self.position += 1;
            self.depth -= 1;
            return Ok(Node {
                offset,
                kind: NodeKind::Object(entries),
            });
        }
        loop {
            self.skip();
            if self.bytes.get(self.position) != Some(&b'"') {
                return Err(());
            }
            let key = self.parse_string()?;
            self.skip();
            if self.bytes.get(self.position) != Some(&b':') {
                return Err(());
            }
            self.position += 1;
            let value = self.parse_value()?;
            entries.push((key, value));
            self.skip();
            match self.bytes.get(self.position) {
                Some(b',') => {
                    self.position += 1;
                }
                Some(b'}') => {
                    self.position += 1;
                    self.depth -= 1;
                    return Ok(Node {
                        offset,
                        kind: NodeKind::Object(entries),
                    });
                }
                _ => return Err(()),
            }
        }
    }

    fn parse_array(&mut self) -> ParseResult<Node> {
        let offset = self.position;
        self.depth += 1;
        self.position += 1;
        self.skip();
        let mut items = Vec::new();
        if self.bytes.get(self.position) == Some(&b']') {
            self.position += 1;
            self.depth -= 1;
            return Ok(Node {
                offset,
                kind: NodeKind::Array(items),
            });
        }
        loop {
            items.push(self.parse_value()?);
            self.skip();
            match self.bytes.get(self.position) {
                Some(b',') => self.position += 1,
                Some(b']') => {
                    self.position += 1;
                    self.depth -= 1;
                    return Ok(Node {
                        offset,
                        kind: NodeKind::Array(items),
                    });
                }
                _ => return Err(()),
            }
        }
    }
}

fn parse_tree(contents: &str) -> Option<Node> {
    let mut parser = Parser {
        text: contents,
        bytes: contents.as_bytes(),
        position: 0,
        depth: 0,
    };
    let node = parser.parse_value().ok()?;
    parser.skip();
    if parser.position != parser.bytes.len() {
        return None;
    }
    Some(node)
}

static PYTHON_CELL_MAGICS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*%%(?:time|timeit|capture|prun|snakeviz|wandb|memit)(?:$|[^A-Za-z0-9_])")
        .expect("cell magic")
});
static MAGIC_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*)[%!]").expect("magic line"));
static INSTALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\s*[%!]\s*(?:(?:python3?|\{sys\.executable\})\s+-m\s+)?(pip3?|conda)\s+install\s+(.*)$",
    )
    .expect("install")
});
static WORD_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""[^"]*"|'[^']*'|[^\s"']+"#).expect("word token"));
static INSTALL_STOP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:#|;|&|\||[0-9]?>)").expect("install stop"));
static NON_PACKAGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)[{}$/\\]|\.(?:whl|txt|zip|gz)$").expect("non package"));
static LEADING_WHITESPACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*").expect("leading whitespace"));
static TRIPLE_QUOTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""""|'''"#).expect("triple quote"));
static BACKSLASH_END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\\s*$").expect("backslash"));
static CONDA_SPEC: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r"^([A-Za-z0-9._-]+)=(?!=)([^=]+)(?:=.*)?$").expect("conda spec")
});
const VALUE_OPTIONS: &[&str] = &[
    "-r",
    "--requirement",
    "-c",
    "--constraint",
    "--channel",
    "-i",
    "--index-url",
    "--extra-index-url",
    "-f",
    "--find-links",
    "-t",
    "--target",
    "-e",
    "--editable",
    "-n",
    "--name",
    "-p",
    "--prefix",
    "--trusted-host",
    "--platform",
    "--python-version",
    "--only-binary",
    "--no-binary",
    "--progress-bar",
    "--timeout",
    "--retries",
    "--proxy",
    "--cache-dir",
];

fn install_words(command: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut skip = false;
    for found in WORD_TOKEN.find_iter(command) {
        let raw = found.as_str();
        if INSTALL_STOP.is_match(raw) {
            break;
        }
        let last = raw.ends_with(';');
        let mut word = raw.strip_suffix(';').unwrap_or(raw).to_owned();
        if word.len() >= 2 {
            let first = word.as_bytes()[0];
            let last_char = word.as_bytes()[word.len() - 1];
            if (first == b'"' || first == b'\'') && first == last_char {
                word = word[1..word.len() - 1].to_owned();
            }
        }
        if skip {
            skip = false;
        } else if word.starts_with('-') {
            skip = VALUE_OPTIONS.contains(&word.as_str());
        } else {
            words.push(word);
        }
        if last {
            break;
        }
    }
    words
}

fn add_install(notebook: &mut Notebook, manager: &str, word: &str, source: &NotebookLine) {
    if NON_PACKAGE.is_match(word) {
        return;
    }
    let conda = manager == "conda";
    let spec = if conda {
        let without_channel = match word.rfind("::") {
            Some(index) => &word[index + 2..],
            None => word,
        };
        match CONDA_SPEC.captures(without_channel) {
            Ok(Some(found)) => format!(
                "{}=={}",
                found.get(1).map(|value| value.as_str()).unwrap_or(""),
                found.get(2).map(|value| value.as_str()).unwrap_or("")
            ),
            _ => without_channel.to_owned(),
        }
    } else {
        word.to_owned()
    };
    let Some((name, constraint)) = parse_requirement(&spec) else {
        return;
    };
    if !constraint.is_empty() && !constraint.starts_with(['<', '>', '=', '!', '~', '@']) {
        return;
    }
    if name != "python" {
        notebook.packages.push(NotebookPackage {
            name,
            constraint,
            source: source.clone(),
        });
    } else if conda && !constraint.is_empty() {
        notebook.conda_python.push(CondaPython {
            constraint,
            source: source.clone(),
        });
    }
}

fn read_command(notebook: &mut Notebook, text: &str, source: &NotebookLine) {
    let Some(found) = INSTALL.captures(text) else {
        return;
    };
    let Some(manager) = found.get(1) else {
        return;
    };
    let Some(rest) = found.get(2) else {
        return;
    };
    for word in install_words(rest.as_str()) {
        add_install(notebook, manager.as_str(), &word, source);
    }
}

fn open_quote(open: &str, text: &str) -> String {
    let mut quote = open.to_owned();
    for found in TRIPLE_QUOTE.find_iter(text) {
        let mark = found.as_str();
        quote = if quote.is_empty() {
            mark.to_owned()
        } else if quote == mark {
            String::new()
        } else {
            quote
        };
    }
    quote
}

fn read_cell(notebook: &mut Notebook, lines: &[NotebookLine]) {
    let first = lines
        .iter()
        .find(|line| !line.text.trim().is_empty())
        .map(|line| line.text.as_str())
        .unwrap_or("");
    if first.trim_start().starts_with("%%") && !PYTHON_CELL_MAGICS.is_match(first) {
        return;
    }
    let mut quote = String::new();
    let mut command: Option<(String, NotebookLine)> = None;
    for source in lines {
        if command.is_none() && (!quote.is_empty() || !MAGIC_LINE.is_match(&source.text)) {
            quote = open_quote(&quote, &source.text);
            notebook.code.push(source.clone());
            continue;
        }
        let indent = LEADING_WHITESPACE
            .find(&source.text)
            .map(|found| found.as_str().to_owned())
            .unwrap_or_default();
        notebook.code.push(NotebookLine {
            text: format!("{indent}pass"),
            line: source.line,
            notebook: source.notebook.clone(),
        });
        let (command_text, start) = match command.take() {
            Some((text, start)) => (format!("{text}{}", source.text), start),
            None => (source.text.clone(), source.clone()),
        };
        let continued = BACKSLASH_END.is_match(&command_text);
        if continued {
            let text = BACKSLASH_END.replace(&command_text, " ").into_owned();
            command = Some((text, start));
        } else {
            read_command(notebook, &command_text, &start);
        }
    }
}

fn cell_lines(source: &Node, cell: usize, contents: &str) -> Vec<NotebookLine> {
    let list = matches!(source.kind, NodeKind::Array(_));
    let nodes: Vec<&Node> = match &source.kind {
        NodeKind::Array(items) => items.iter().collect(),
        _ => vec![source],
    };
    let mut lines: Vec<NotebookLine> = Vec::new();
    let mut open = false;
    for (index, node) in nodes.into_iter().enumerate() {
        let Some(value) = node.value() else {
            continue;
        };
        let json_pointer = if list {
            format!("/cells/{}/source/{index}", cell - 1)
        } else {
            format!("/cells/{}/source", cell - 1)
        };
        let mut parts: Vec<&str> = value
            .split('\n')
            .map(|line| line.strip_suffix('\r').unwrap_or(line))
            .collect();
        if parts.len() > 1 && parts.last() == Some(&"") {
            parts.pop();
        }
        for (part_index, part) in parts.into_iter().enumerate() {
            if part_index == 0
                && open
                && let Some(previous) = lines.last_mut()
            {
                previous.text.push_str(part);
                continue;
            }
            let line = contents[..node.offset.min(contents.len())]
                .bytes()
                .filter(|byte| *byte == b'\n')
                .count() as f64
                + 1.0;
            let cell_line = (lines.len() + 1) as f64;
            lines.push(NotebookLine {
                text: part.to_owned(),
                line,
                notebook: NotebookLocation {
                    json_pointer: json_pointer.clone(),
                    cell: Some(cell as f64),
                    cell_line: Some(cell_line),
                },
            });
        }
        open = !value.ends_with('\n');
    }
    lines
}

fn kernel_version(root: &Node, contents: &str) -> Option<Kernel> {
    let info = root.path(&["metadata", "language_info"])?;
    if info.path(&["name"])?.value() != Some("python") {
        return None;
    }
    let node = info.path(&["version"])?;
    let value = node.value()?;
    if !Regex::new(r"^[0-9]+\.[0-9]+(?:\.[0-9]+)?$")
        .ok()?
        .is_match(value)
    {
        return None;
    }
    let line = contents[..node.offset.min(contents.len())]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count() as f64
        + 1.0;
    Some(Kernel {
        version: value.to_owned(),
        line,
        json_pointer: "/metadata/language_info/version".to_owned(),
    })
}

pub fn parse_notebook(contents: &str) -> Option<Notebook> {
    let root = parse_tree(contents)?;
    let cells = root.path(&["cells"])?;
    let NodeKind::Array(items) = &cells.kind else {
        return None;
    };
    let kernel = kernel_version(&root, contents);
    let mut notebook = Notebook {
        kernel,
        ..Notebook::default()
    };
    for (index, cell) in items.iter().enumerate() {
        let Some(source) = cell.get("source") else {
            continue;
        };
        if cell.get("cell_type").and_then(Node::value) != Some("code") {
            continue;
        }
        let lines = cell_lines(source, index + 1, contents);
        read_cell(&mut notebook, &lines);
    }
    Some(notebook)
}
