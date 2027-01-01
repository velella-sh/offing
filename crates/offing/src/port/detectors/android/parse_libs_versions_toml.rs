//! Port of `src/detectors/android/parse-libs-versions-toml.ts`.

use super::gradle_scan::{is_literal_version, js_trim};
use crate::port::detectors::java::parse_catalog::parse_catalog_index;
use crate::port::detectors::package_support::locale_cmp;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub use super::gradle_scan::{MAXIMUM_DECLARATIONS, MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH};

static SECTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*\[\[?([^\]]+)\]\]?[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*$",
    )
    .expect("section")
});
static ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"^[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*(agp|kotlin)[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*=[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*(?:"([^"]*)"|'([^']*)')[\x09-\x0D\x20\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]*$"#,
    )
    .expect("assignment")
});

fn starts_chars(chars: &[char], index: usize, text: &str) -> bool {
    let needle: Vec<char> = text.chars().collect();
    index + needle.len() <= chars.len() && chars[index..index + needle.len()] == needle[..]
}

fn strings_readable(source: &str) -> bool {
    let chars: Vec<char> = source.chars().collect();
    let mut index = 0usize;
    while index < chars.len() {
        let code = chars[index];
        if code == '#' {
            let end = chars[index..]
                .iter()
                .position(|c| *c == '\n')
                .map(|offset| index + offset);
            index = match end {
                Some(end) => end + 1,
                None => chars.len(),
            };
            continue;
        }
        if starts_chars(&chars, index, "\"\"\"") || starts_chars(&chars, index, "'''") {
            return false;
        }
        if code == '"' || code == '\'' {
            let quote = code;
            let mut position = index + 1;
            while position < chars.len() {
                let inner = chars[position];
                if inner == '\n' {
                    return false;
                }
                if quote == '"' && inner == '\\' {
                    position += 2;
                    continue;
                }
                if inner == quote {
                    index = position + 1;
                    break;
                }
                position += 1;
            }
            if position >= chars.len() || chars[position] == '\n' {
                return false;
            }
            continue;
        }
        index += 1;
    }
    true
}

fn strip_comment(line: &str) -> Option<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut index = 0usize;
    while index < chars.len() {
        let code = chars[index];
        if code == '#' {
            return Some(chars[..index].iter().collect());
        }
        if code == '"' || code == '\'' {
            let quote = code;
            let mut position = index + 1;
            while position < chars.len() {
                let inner = chars[position];
                if quote == '"' && inner == '\\' {
                    position += 2;
                    continue;
                }
                if inner == quote {
                    index = position + 1;
                    break;
                }
                position += 1;
            }
            if position >= chars.len() {
                return None;
            }
            continue;
        }
        index += 1;
    }
    Some(line.to_owned())
}

struct Entry {
    kind: String,
    value: String,
    line: usize,
}

fn read_version_assignment(line: &str, line_number: usize) -> Option<Entry> {
    let captures = ASSIGNMENT.captures(line)?;
    let value = captures
        .get(2)
        .or_else(|| captures.get(3))
        .map(|m| m.as_str())
        .unwrap_or("");
    if value.is_empty() || value.contains('$') || !is_literal_version(value) {
        return None;
    }
    Some(Entry {
        kind: captures.get(1)?.as_str().to_owned(),
        value: value.to_owned(),
        line: line_number,
    })
}

fn collect_version_pins(contents: &str) -> Option<Vec<Entry>> {
    let mut found = Vec::new();
    let mut section = String::new();
    for (index, raw) in contents.split('\n').enumerate() {
        if raw.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
            continue;
        }
        let without_cr = raw.strip_suffix('\r').unwrap_or(raw);
        let stripped = strip_comment(without_cr)?;
        let line = js_trim(&stripped);
        if line.is_empty() {
            continue;
        }
        if let Some(captures) = SECTION.captures(line) {
            section = js_trim(captures.get(1).map(|m| m.as_str()).unwrap_or("")).to_owned();
            continue;
        }
        if section != "versions" {
            continue;
        }
        if let Some(declaration) = read_version_assignment(line, index + 1) {
            if found.len() >= MAXIMUM_DECLARATIONS {
                break;
            }
            found.push(declaration);
        }
    }
    Some(found)
}

pub fn parse_android_libs_versions_toml(contents: &str) -> Vec<Value> {
    if contents.len() > MAXIMUM_INPUT_BYTES || contents.contains('\0') {
        return Vec::new();
    }
    if !strings_readable(contents) {
        return Vec::new();
    }
    let Some(mut found) = collect_version_pins(contents) else {
        return Vec::new();
    };
    let catalog = parse_catalog_index(contents);
    for plugin in catalog.plugins.values() {
        if found.len() >= MAXIMUM_DECLARATIONS {
            break;
        }
        let kind = match plugin.id.as_str() {
            "com.android.application" | "com.android.library" => "agp",
            "org.jetbrains.kotlin.android" => "kotlin",
            _ => continue,
        };
        if plugin.version.contains('$') || !is_literal_version(&plugin.version) {
            continue;
        }
        found.push(Entry {
            kind: kind.to_owned(),
            value: plugin.version.clone(),
            line: plugin.line,
        });
    }
    found.sort_by(|left, right| {
        left.line
            .cmp(&right.line)
            .then_with(|| locale_cmp(&left.kind, &right.kind))
    });
    found
        .into_iter()
        .map(|entry| {
            json!({
                "kind": entry.kind,
                "value": entry.value,
                "line": entry.line as u64,
            })
        })
        .collect()
}
