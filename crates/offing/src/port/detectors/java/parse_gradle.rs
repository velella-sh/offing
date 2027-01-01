//! Port of `src/detectors/java/parse-gradle.ts`.

use super::parse_catalog::{CatalogIndex, normalize_catalog_alias};
use super::parse_pins::jdk_declaration;
use super::xml::{is_js_whitespace, js_trim};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;
pub const MAXIMUM_DECLARATIONS: usize = 5000;

static TOOLCHAIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?:languageVersion[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*(?:=|\.set\()[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*JavaLanguageVersion[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\.[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*of\(|jvmToolchain\()"#,
    )
    .expect("toolchain")
});
static COMPATIBILITY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?-u:\b)(?:sourceCompatibility|targetCompatibility)(?-u:\b)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*(?:=|\.set\()?[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*([^\n;]*)",
    )
    .expect("compatibility")
});
static KOTLIN_PLUGIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?:(?-u:\b)kotlin\([\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*["'][A-Za-z0-9.-]+["'][\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\)|(?-u:\b)id[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\(?[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*["']org\.jetbrains\.kotlin\.[A-Za-z0-9.-]+["'][\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\)?)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*version[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]+["']([^"'$]+)["']"#,
    )
    .expect("kotlin plugin")
});
static ALIAS_PLUGIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?-u:\b)alias[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\(?[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*libs\.plugins\.([A-Za-z0-9_.]+)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\)?",
    )
    .expect("alias plugin")
});
static LIBS_DEPENDENCY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?-u:\b)(?:implementation|api|compileOnly|runtimeOnly|testImplementation|testRuntimeOnly|testCompileOnly|annotationProcessor|kapt|ksp|compile|runtime|testCompile)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\(?[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*libs\.([A-Za-z0-9_.]+)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\)?",
    )
    .expect("libs dependency")
});
static CONFIGURATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?-u:\b)(?:implementation|api|compileOnly|runtimeOnly|testImplementation|testRuntimeOnly|testCompileOnly|annotationProcessor|kapt|ksp|compile|runtime|testCompile)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\(?[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*["']([A-Za-z0-9_.-]+:[A-Za-z0-9_.-]+:[^"'$:@\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]+)(?::[A-Za-z0-9_.-]+)?(?:@[a-z]+)?["']"#,
    )
    .expect("configuration")
});
static CATALOG_VERSION_EXPR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:JavaVersion[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\.[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*toVersion\([\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*)?libs\.versions\.([A-Za-z0-9_.]+?)(?:\.asProvider\(\))?(?:\.get\(\))?(?:\.(?:toInt|toInteger|toString)\(\))?(?:[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\))?$",
    )
    .expect("catalog version expression")
});
static CONSTANT_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^JavaVersion[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\.[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*VERSION_([0-9_]+)$",
    )
    .expect("constant version")
});
static NUMERIC_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]+(?:\.[0-9]+)?$").expect("numeric version"));
static ARGUMENT_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^["']?[0-9]+["']?$"#).expect("argument version"));
static INTEGER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9]+$").expect("integer"));

#[derive(Clone, Copy, PartialEq, Eq)]
enum TokenKind {
    Plain,
    Comment,
    String,
}

struct Token {
    kind: TokenKind,
    end: usize,
}

struct Scanned {
    code: String,
    strings: Vec<(usize, usize)>,
}

fn trim_end_js(text: &str) -> &str {
    text.trim_end_matches(is_js_whitespace)
}

fn quoted_end(source: &str, index: usize) -> Option<usize> {
    let quote = source[index..].chars().next()?;
    let mut position = index + quote.len_utf8();
    while position < source.len() {
        let character = source[position..].chars().next()?;
        if character == quote {
            return Some(position + character.len_utf8());
        }
        if character == '\n' {
            return None;
        }
        if character == '\\' {
            position += 1;
            if position < source.len() {
                let next = source[position..].chars().next()?;
                position += next.len_utf8();
            }
            continue;
        }
        position += character.len_utf8();
    }
    None
}

fn read_token(source: &str, index: usize) -> Option<Token> {
    let rest = &source[index..];
    if rest.starts_with("//") {
        let end = source[index..]
            .find('\n')
            .map(|offset| index + offset)
            .unwrap_or(source.len());
        return Some(Token {
            kind: TokenKind::Comment,
            end,
        });
    }
    if rest.starts_with("/*") {
        let end = source[index + 2..]
            .find("*/")
            .map(|offset| index + 2 + offset)?;
        return Some(Token {
            kind: TokenKind::Comment,
            end: end + 2,
        });
    }
    if rest.starts_with("\"\"\"") || rest.starts_with("'''") {
        let delimiter = &source[index..index + 3];
        let end = source[index + 3..]
            .find(delimiter)
            .map(|offset| index + 3 + offset)?;
        return Some(Token {
            kind: TokenKind::String,
            end: end + 3,
        });
    }
    let first = rest.chars().next()?;
    if first == '"' || first == '\'' {
        let end = quoted_end(source, index)?;
        return Some(Token {
            kind: TokenKind::String,
            end,
        });
    }
    Some(Token {
        kind: TokenKind::Plain,
        end: index + first.len_utf8(),
    })
}

fn blank_preserving_bytes(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    for character in text.chars() {
        if character == '\n' {
            output.push('\n');
        } else {
            for _ in 0..character.len_utf8() {
                output.push(' ');
            }
        }
    }
    output
}

fn blank_comment_units(text: &str) -> String {
    let mut output = String::new();
    for unit in text.encode_utf16() {
        if unit == u16::from(b'\n') {
            output.push('\n');
        } else {
            output.push(' ');
        }
    }
    output
}

fn scan(source: &str) -> Option<Scanned> {
    let mut strings = Vec::new();
    let mut code = String::with_capacity(source.len());
    let mut index = 0usize;
    while index < source.len() {
        let token = read_token(source, index)?;
        let slice = &source[index..token.end];
        let token_start = code.len();
        match token.kind {
            TokenKind::Comment => code.push_str(&blank_comment_units(slice)),
            _ => code.push_str(slice),
        }
        if token.kind == TokenKind::String {
            strings.push((token_start, code.len()));
        }
        index = token.end;
    }
    Some(Scanned { code, strings })
}

fn blank_overlong_lines(code: &str, source: &str) -> String {
    let mut output = String::with_capacity(code.len());
    let code_lines: Vec<&str> = code.split('\n').collect();
    let source_lines: Vec<&str> = source.split('\n').collect();
    for (index, line) in code_lines.iter().enumerate() {
        if source_lines
            .get(index)
            .is_some_and(|original| original.encode_utf16().count() > MAXIMUM_LINE_LENGTH)
        {
            output.push_str(&blank_preserving_bytes(line));
        } else {
            output.push_str(line);
        }
        if index + 1 < code_lines.len() {
            output.push('\n');
        }
    }
    output
}

fn unquote(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut start = 0;
    let mut end = chars.len();
    if end > start && (chars[start] == '"' || chars[start] == '\'') {
        start += 1;
    }
    if end > start && (chars[end - 1] == '"' || chars[end - 1] == '\'') {
        end -= 1;
    }
    chars[start..end].iter().collect()
}

fn declare(role: &str, raw: &str, literal: Option<String>, line: usize) -> Option<Value> {
    match literal {
        None if raw.is_empty() => None,
        None => Some(json!({
            "kind": "dynamic",
            "role": role,
            "value": raw,
            "line": line as u64,
        })),
        Some(literal) => jdk_declaration(&json!(role), &literal, line as f64).unwrap_or(None),
    }
}

fn balanced_argument(code: &str, from: usize) -> Option<String> {
    let mut depth = 1i64;
    for (offset, character) in code[from..].char_indices() {
        if character == '\n' {
            break;
        }
        if character == '(' {
            depth += 1;
        } else if character == ')' {
            depth -= 1;
            if depth == 0 {
                let index = from + offset;
                return Some(js_trim(&code[from..index]).to_owned());
            }
        }
    }
    None
}

fn trim_unbalanced(value: &str) -> String {
    let mut text = js_trim(value).to_owned();
    {
        let chars: Vec<char> = text.chars().collect();
        let mut end = chars.len();
        while end > 0 && is_js_whitespace(chars[end - 1]) {
            end -= 1;
        }
        if end > 0 && chars[end - 1] == ',' {
            let mut prefix_end = end - 1;
            while prefix_end > 0 && is_js_whitespace(chars[prefix_end - 1]) {
                prefix_end -= 1;
            }
            text = chars[..prefix_end].iter().collect();
        }
    }
    while text.ends_with(')') && text.matches(')').count() > text.matches('(').count() {
        let trimmed = text[..text.len() - 1].to_owned();
        text = trim_end_js(&trimmed).to_owned();
    }
    text
}

fn resolve_catalog_version(value: &str, catalog: Option<&CatalogIndex>) -> Option<String> {
    let catalog = catalog?;
    let captures = CATALOG_VERSION_EXPR.captures(js_trim(value))?;
    let alias = captures.get(1).map(|m| m.as_str()).unwrap_or("");
    catalog
        .versions
        .get(&normalize_catalog_alias(alias))
        .cloned()
}

fn compatibility_literal(value: &str, catalog: Option<&CatalogIndex>) -> Option<String> {
    if let Some(captures) = CONSTANT_VERSION.captures(value) {
        let version = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        return Some(version.replace('_', "."));
    }
    let chars: Vec<char> = value.chars().collect();
    if chars.len() >= 3
        && (chars[0] == '"' || chars[0] == '\'')
        && chars[chars.len() - 1] == chars[0]
        && chars[1..chars.len() - 1]
            .iter()
            .all(|character| character.is_ascii_digit() || *character == '.')
    {
        return Some(chars[1..chars.len() - 1].iter().collect());
    }
    if NUMERIC_VERSION.is_match(value) {
        return Some(value.to_owned());
    }
    let catalog_version = resolve_catalog_version(value, catalog);
    catalog_version.filter(|version| NUMERIC_VERSION.is_match(version))
}

struct LineLocator {
    line_starts: Vec<usize>,
}

impl LineLocator {
    fn new(code: &str) -> Self {
        let mut line_starts = vec![0];
        for (index, byte) in code.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push(index + 1);
            }
        }
        Self { line_starts }
    }

    fn line_at(&self, offset: usize) -> usize {
        let mut low = 0;
        let mut high = self.line_starts.len() - 1;
        while low < high {
            let mid = (low + high + 1) >> 1;
            if self.line_starts[mid] <= offset {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        low + 1
    }
}

fn inside_string(strings: &[(usize, usize)], offset: usize) -> bool {
    strings
        .iter()
        .any(|(start, end)| offset > *start && offset < *end)
}

fn add_declaration(found: &mut Vec<Value>, declaration: Option<Value>) {
    if let Some(declaration) = declaration
        && found.len() < MAXIMUM_DECLARATIONS
    {
        found.push(declaration);
    }
}

fn line_of(value: &Value) -> f64 {
    value.get("line").and_then(Value::as_f64).unwrap_or(0.0)
}

fn collect_catalog_gradle(
    code: &str,
    catalog: Option<&CatalogIndex>,
    strings: &[(usize, usize)],
    line_at: &LineLocator,
    found: &mut Vec<Value>,
) {
    let Some(catalog) = catalog else {
        return;
    };
    for captures in ALIAS_PLUGIN.captures_iter(code) {
        let Some(full) = captures.get(0) else {
            continue;
        };
        let offset = full.start();
        if inside_string(strings, offset) {
            continue;
        }
        let alias = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        let Some(plugin) = catalog.plugins.get(&normalize_catalog_alias(alias)) else {
            continue;
        };
        if plugin.id.starts_with("org.jetbrains.kotlin.") {
            add_declaration(
                found,
                Some(json!({
                    "kind": "kotlin-plugin",
                    "value": plugin.version,
                    "line": line_at.line_at(offset) as u64,
                })),
            );
        }
    }
    for captures in LIBS_DEPENDENCY.captures_iter(code) {
        let Some(full) = captures.get(0) else {
            continue;
        };
        let offset = full.start();
        if inside_string(strings, offset) {
            continue;
        }
        let alias = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        if alias.starts_with("versions.")
            || alias.starts_with("plugins.")
            || alias.starts_with("bundles.")
        {
            continue;
        }
        let Some(library) = catalog.libraries.get(&normalize_catalog_alias(alias)) else {
            continue;
        };
        add_declaration(
            found,
            Some(json!({
                "kind": "dependency",
                "group": library.group,
                "artifact": library.artifact,
                "version": library.version,
                "line": line_at.line_at(offset) as u64,
            })),
        );
    }
}

pub fn parse_gradle(contents: &str, catalog: Option<&CatalogIndex>) -> Vec<Value> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let Some(scanned) = scan(contents) else {
        return Vec::new();
    };
    let code = blank_overlong_lines(&scanned.code, contents);
    let line_at = LineLocator::new(&code);
    let strings = &scanned.strings;

    let mut found: Vec<Value> = Vec::new();
    for captures in TOOLCHAIN.captures_iter(&code) {
        let Some(full) = captures.get(0) else {
            continue;
        };
        let offset = full.start();
        if inside_string(strings, offset) {
            continue;
        }
        let Some(argument) = balanced_argument(&code, full.end()) else {
            continue;
        };
        let resolved = if ARGUMENT_VERSION.is_match(&argument) {
            Some(unquote(&argument))
        } else {
            resolve_catalog_version(&argument, catalog)
        };
        let literal = resolved.filter(|resolved| INTEGER.is_match(resolved));
        add_declaration(
            &mut found,
            declare("toolchain", &argument, literal, line_at.line_at(offset)),
        );
    }
    for captures in COMPATIBILITY.captures_iter(&code) {
        let Some(full) = captures.get(0) else {
            continue;
        };
        let offset = full.start();
        if inside_string(strings, offset) {
            continue;
        }
        let raw = trim_unbalanced(captures.get(1).map(|m| m.as_str()).unwrap_or(""));
        if !raw.is_empty() {
            add_declaration(
                &mut found,
                declare(
                    "compile-level",
                    &raw,
                    compatibility_literal(&raw, catalog),
                    line_at.line_at(offset),
                ),
            );
        }
    }
    for captures in KOTLIN_PLUGIN.captures_iter(&code) {
        let Some(full) = captures.get(0) else {
            continue;
        };
        let offset = full.start();
        if inside_string(strings, offset) {
            continue;
        }
        let version = js_trim(captures.get(1).map(|m| m.as_str()).unwrap_or(""));
        add_declaration(
            &mut found,
            Some(json!({
                "kind": "kotlin-plugin",
                "value": version,
                "line": line_at.line_at(offset) as u64,
            })),
        );
    }
    for captures in CONFIGURATION.captures_iter(&code) {
        let Some(full) = captures.get(0) else {
            continue;
        };
        let offset = full.start();
        if inside_string(strings, offset) {
            continue;
        }
        let notation = captures.get(1).map(|m| m.as_str()).unwrap_or("");
        let parts: Vec<&str> = notation.split(':').collect();
        let (Some(group), Some(artifact), Some(version)) =
            (parts.first(), parts.get(1), parts.get(2))
        else {
            continue;
        };
        add_declaration(
            &mut found,
            Some(json!({
                "kind": "dependency",
                "group": group,
                "artifact": artifact,
                "version": version,
                "line": line_at.line_at(offset) as u64,
            })),
        );
    }
    collect_catalog_gradle(&code, catalog, strings, &line_at, &mut found);
    found.sort_by(|left, right| {
        line_of(left)
            .partial_cmp(&line_of(right))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    found
}
