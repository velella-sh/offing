//! Port of `src/usage/guard-symbols.ts`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use tree_sitter::{Node, QueryCursor, StreamingIterator};

use crate::port::required::CoreResult;
use crate::port::usage::tree_sitter::{
    Grammar, line_locator, load_query, parse_source, utf16_offset,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GuardLanguage {
    Go,
    Java,
    Csharp,
}

impl GuardLanguage {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Go => "go",
            Self::Java => "java",
            Self::Csharp => "csharp",
        }
    }

    const fn grammar(self) -> Grammar {
        match self {
            Self::Go => Grammar::Go,
            Self::Java => Grammar::Java,
            Self::Csharp => Grammar::Csharp,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GuardImportKind {
    #[serde(rename = "alias")]
    Alias,
    #[serde(rename = "namespace")]
    Namespace,
    #[serde(rename = "type")]
    Type,
    #[serde(rename = "static")]
    Static,
    #[serde(rename = "static-wildcard")]
    StaticWildcard,
    #[serde(rename = "dot")]
    Dot,
    #[serde(rename = "blank")]
    Blank,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GuardPosition {
    pub line: f64,
    pub column: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GuardImport {
    pub module: String,
    pub kind: GuardImportKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global: Option<bool>,
    #[serde(flatten)]
    pub position: GuardPosition,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GuardInvocationKind {
    Call,
    Construct,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GuardInvocation {
    pub kind: GuardInvocationKind,
    pub name: String,
    pub candidates: Vec<String>,
    #[serde(flatten)]
    pub position: GuardPosition,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GuardSymbols {
    pub imports: Vec<GuardImport>,
    pub invocations: Vec<GuardInvocation>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SourceNames {
    pub aliases: HashMap<String, Option<String>>,
    pub namespace: Option<String>,
    pub static_module: Option<String>,
}

thread_local! {
    static CURRENT_SOURCE: RefCell<Option<String>> = const { RefCell::new(None) };
}

struct SourceScope {
    previous: Option<String>,
}

impl Drop for SourceScope {
    fn drop(&mut self) {
        CURRENT_SOURCE.with(|cell| {
            *cell.borrow_mut() = self.previous.take();
        });
    }
}

fn enter_source(source: &str) -> SourceScope {
    let previous = CURRENT_SOURCE.with(|cell| cell.replace(Some(source.to_owned())));
    SourceScope { previous }
}

/// The UTF-8 text of a node in the source currently being analyzed.
pub fn node_text(node: Node<'_>) -> Option<String> {
    CURRENT_SOURCE.with(|cell| {
        let borrow = cell.borrow();
        let source = borrow.as_deref()?;
        node.utf8_text(source.as_bytes()).ok().map(str::to_owned)
    })
}

const IDENTIFIER_KINDS: [&str; 4] = [
    "identifier",
    "field_identifier",
    "package_identifier",
    "type_identifier",
];

const DOTTED_KINDS: [&str; 6] = [
    "selector_expression",
    "scoped_identifier",
    "scoped_type_identifier",
    "field_access",
    "qualified_name",
    "member_access_expression",
];

/// Reads an AST name without including comments, receivers that need type resolution, or type arguments.
pub fn dotted_name(node: Option<Node<'_>>, depth: usize) -> Option<String> {
    let node = node?;
    if depth > 64 {
        return None;
    }
    let kind = node.kind();
    if IDENTIFIER_KINDS.contains(&kind) {
        let text = node_text(node)?;
        return Some(text.strip_prefix('@').unwrap_or(&text).to_owned());
    }
    if kind == "generic_type" || kind == "generic_name" {
        return dotted_name(node.named_child(0), depth + 1);
    }
    if kind == "alias_qualified_name" {
        let part = dotted_name(node.child_by_field_name("name"), depth + 1)?;
        if part.is_empty() {
            return None;
        }
        let alias_is_global = node
            .child_by_field_name("alias")
            .and_then(node_text)
            .is_some_and(|text| text == "global");
        return alias_is_global.then(|| format!("global::{part}"));
    }
    if !DOTTED_KINDS.contains(&kind) {
        return None;
    }
    let mut cursor = node.walk();
    let mut parts: Vec<Node<'_>> = Vec::new();
    for child in node.named_children(&mut cursor) {
        if child.kind() == "comment" {
            continue;
        }
        parts.push(child);
        if parts.len() == 2 {
            break;
        }
    }
    drop(cursor);
    let head = dotted_name(parts.first().copied(), depth + 1)?;
    let tail = dotted_name(parts.get(1).copied(), depth + 1)?;
    if head.is_empty() || tail.is_empty() {
        return None;
    }
    Some(format!("{head}.{tail}"))
}

/// The module shared by all imports of the given kinds, when exactly one module matches.
pub fn single_module(imports: &[GuardImport], kinds: &[GuardImportKind]) -> Option<String> {
    let mut modules: HashSet<&str> = HashSet::new();
    for import in imports {
        if kinds.contains(&import.kind) {
            modules.insert(import.module.as_str());
            if modules.len() > 1 {
                return None;
            }
        }
    }
    if modules.len() == 1 {
        modules.into_iter().next().map(str::to_owned)
    } else {
        None
    }
}

pub fn source_names(imports: &[GuardImport]) -> SourceNames {
    let mut aliases: HashMap<String, Option<String>> = HashMap::new();
    for import in imports {
        let Some(alias) = import.alias.as_deref() else {
            continue;
        };
        if alias.is_empty() {
            continue;
        }
        let next = match aliases.get(alias) {
            None => Some(import.module.clone()),
            Some(Some(previous)) if *previous == import.module => Some(import.module.clone()),
            Some(_) => None,
        };
        aliases.insert(alias.to_owned(), next);
    }
    SourceNames {
        aliases,
        namespace: single_module(imports, &[GuardImportKind::Namespace]),
        static_module: single_module(
            imports,
            &[GuardImportKind::StaticWildcard, GuardImportKind::Dot],
        ),
    }
}

pub fn candidates(
    language: &GuardLanguage,
    names: &SourceNames,
    name: &str,
    kind: &GuardInvocationKind,
) -> Vec<String> {
    if let Some(rest) = name.strip_prefix("global::") {
        return vec![rest.to_owned()];
    }
    let parts: Vec<&str> = name.split('.').collect();
    let first = parts.first().copied().unwrap_or(name);
    match names.aliases.get(first) {
        Some(None) => return Vec::new(),
        Some(Some(alias)) if !alias.is_empty() => {
            let suffix = &name[first.len()..];
            return vec![format!("{alias}{suffix}")];
        }
        _ => {}
    }
    if parts.len() == 1
        && *kind == GuardInvocationKind::Call
        && let Some(static_module) = names.static_module.as_deref()
        && !static_module.is_empty()
    {
        return vec![format!("{static_module}.{name}")];
    }
    if *language == GuardLanguage::Go {
        return Vec::new();
    }
    if let Some(namespace) = names.namespace.as_deref()
        && !namespace.is_empty()
        && parts.len()
            == (if *kind == GuardInvocationKind::Construct {
                1
            } else {
                2
            })
    {
        return vec![format!("{namespace}.{name}")];
    }
    if parts.len() > 1 {
        vec![name.to_owned()]
    } else {
        Vec::new()
    }
}

pub type ReadImport = for<'tree> fn(Node<'tree>) -> Option<GuardImport>;
pub type ReadCall = for<'tree> fn(Node<'tree>) -> Option<String>;

/// Parses one snippet and returns recognized declarations and invocations at their original locations.
pub fn analyze_guard_language(
    language: GuardLanguage,
    source: &str,
    read_import: ReadImport,
    read_call: ReadCall,
) -> CoreResult<Option<GuardSymbols>> {
    let grammar = language.grammar();
    let Some(tree) = parse_source(grammar, source, None)? else {
        return Ok(None);
    };
    let _scope = enter_source(source);
    let query = load_query(grammar, &[language.name().to_owned()])?;
    let root = tree.root_node();
    let mut query_cursor = QueryCursor::new();
    let mut stream = query_cursor.captures(&query, root, source.as_bytes());
    let mut captures: Vec<(String, Node<'_>)> = Vec::new();
    while let Some(item) = stream.next() {
        let (matched, capture_index) = item;
        let Some(capture) = matched
            .captures()
            .get(*capture_index)
            .or_else(|| matched.captures().first())
        else {
            continue;
        };
        let name = query
            .capture_names()
            .get(capture.index as usize)
            .copied()
            .unwrap_or("")
            .to_owned();
        captures.push((name, capture.node));
    }
    drop(stream);
    drop(query_cursor);
    let locate = line_locator(source)?;
    let mut imports: Vec<GuardImport> = Vec::new();
    for (name, node) in &captures {
        if name != "import" || node.has_error() {
            continue;
        }
        let Some(mut entry) = read_import(*node) else {
            continue;
        };
        let offset = utf16_offset(source, node.start_byte()) as f64;
        let (line, column) = locate(offset);
        entry.position = GuardPosition { line, column };
        imports.push(entry);
    }
    let names = source_names(&imports);
    let mut invocations: Vec<GuardInvocation> = Vec::new();
    for (name, node) in &captures {
        if (name != "call" && name != "construct") || node.has_error() {
            continue;
        }
        let Some(written) = read_call(*node) else {
            continue;
        };
        let kind = if name == "call" {
            GuardInvocationKind::Call
        } else {
            GuardInvocationKind::Construct
        };
        let candidates_found = candidates(&language, &names, &written, &kind);
        let offset = utf16_offset(source, node.start_byte()) as f64;
        let (line, column) = locate(offset);
        invocations.push(GuardInvocation {
            kind,
            name: written,
            candidates: candidates_found,
            position: GuardPosition { line, column },
        });
    }
    Ok(Some(GuardSymbols {
        imports,
        invocations,
    }))
}
