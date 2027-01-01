//! Port of `src/detectors/rust/parse-cargo-toml.ts`.

pub use crate::port::detectors::rust::toml_lines::{MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH};
use crate::port::detectors::rust::toml_lines::{read_toml_lines, string_value};
use crate::port::required::{CoreResult, JsError};
use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::LazyLock;

static SECTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:workspace\.(dependencies)|(dependencies|dev-dependencies|build-dependencies)|target\..+\.(dependencies|dev-dependencies|build-dependencies))$")
        .expect("section")
});
static DETAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^(workspace\.dependencies|dependencies|dev-dependencies|build-dependencies|target\..+\.(?:dependencies|dev-dependencies|build-dependencies))\.([A-Za-z0-9_-]+|"[^"]+")$"#)
        .expect("detail")
});
static INLINE_ENTRY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"([A-Za-z0-9_.-]+)\s*=\s*("(?:[^"\\]|\\.)*"|'[^']*'|\[[^\]]*\]|true|false|[0-9]+)"#,
    )
    .expect("inline entry")
});

#[derive(Clone)]
struct SectionInfo {
    section: String,
    name: Option<String>,
}

fn section_of(table: &str) -> CoreResult<Option<SectionInfo>> {
    if let Some(found) = SECTION.captures(table) {
        let section = if found.get(1).is_some() {
            "workspace".to_owned()
        } else if let Some(value) = found.get(2) {
            value.as_str().to_owned()
        } else if let Some(value) = found.get(3) {
            value.as_str().to_owned()
        } else {
            return Err(JsError::error("missing section"));
        };
        let _ = &section;
        return Ok(Some(SectionInfo {
            section,
            name: None,
        }));
    }
    if let Some(found) = DETAIL.captures(table) {
        let parent = found
            .get(1)
            .map(|value| value.as_str())
            .ok_or_else(|| JsError::error("missing parent table"))?;
        let Some(parent_info) = section_of(parent)? else {
            return Ok(None);
        };
        if parent_info.name.is_some() {
            return Ok(None);
        }
        let raw = found
            .get(2)
            .map(|value| value.as_str())
            .ok_or_else(|| JsError::error("missing dependency name"))?;
        let name = raw.trim_matches('"').to_owned();
        return Ok(Some(SectionInfo {
            section: parent_info.section,
            name: Some(name),
        }));
    }
    Ok(None)
}

fn inline_table(value: &str) -> Option<HashMap<String, String>> {
    if !value.starts_with('{') || !value.ends_with('}') {
        return None;
    }
    let body = &value[1..value.len() - 1];
    let mut pairs = HashMap::new();
    for captures in INLINE_ENTRY.captures_iter(body) {
        let key = captures.get(1)?.as_str().to_owned();
        let value = captures.get(2)?.as_str().to_owned();
        pairs.insert(key, value);
    }
    Some(pairs)
}

fn dependency_from(
    name: &str,
    fields: &HashMap<String, String>,
    section: &str,
    line: f64,
) -> CoreResult<Option<Value>> {
    if fields.contains_key("path")
        || fields.contains_key("git")
        || fields.contains_key("workspace")
        || fields.contains_key("workspace.workspace")
    {
        return Ok(None);
    }
    let Some(version) = string_value(fields.get("version").map(String::as_str))? else {
        return Ok(None);
    };
    if version.is_empty() || version.contains('$') {
        return Ok(None);
    }
    let renamed = string_value(fields.get("package").map(String::as_str))?;
    Ok(Some(json!({
        "kind": "dependency",
        "crate": renamed.unwrap_or_else(|| name.to_owned()),
        "name": name,
        "section": section,
        "value": version,
        "line": line,
    })))
}

struct DetailTable {
    name: String,
    section: String,
    line: f64,
    fields: HashMap<String, String>,
}

fn is_key_value(entry: &Value) -> bool {
    entry.get("key").and_then(Value::as_str).is_some()
        && entry.get("value").and_then(Value::as_str).is_some()
}

fn is_package_table(table: &str) -> bool {
    table == "package" || table == "workspace.package"
}

fn edition_declaration(entry: &Value) -> CoreResult<Option<Value>> {
    let key = entry.get("key").and_then(Value::as_str).unwrap_or("");
    if key != "edition" && key != "rust-version" {
        return Ok(None);
    }
    let Some(value) = string_value(entry.get("value").and_then(Value::as_str))? else {
        return Ok(None);
    };
    if value.is_empty() {
        return Ok(None);
    }
    Ok(Some(json!({
        "kind": key,
        "value": value,
        "line": entry.get("line").and_then(Value::as_f64).unwrap_or(0.0),
    })))
}

fn start_detail_table(
    entry: &Value,
    header: &str,
    detail: &mut IndexMap<String, DetailTable>,
) -> CoreResult<()> {
    if entry
        .get("arrayTable")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return Ok(());
    }
    if let Some(found) = section_of(header)?
        && let Some(name) = found.name
    {
        detail.insert(
            header.to_owned(),
            DetailTable {
                name,
                section: found.section,
                line: entry.get("line").and_then(Value::as_f64).unwrap_or(0.0),
                fields: HashMap::new(),
            },
        );
    }
    Ok(())
}

fn add_dotted_field(
    entry: &Value,
    section: &str,
    detail: &mut IndexMap<String, DetailTable>,
) -> CoreResult<()> {
    let key = entry.get("key").and_then(Value::as_str).unwrap_or("");
    let Some(dot) = key.find('.') else {
        return Ok(());
    };
    let name = &key[..dot];
    let field = &key[dot + 1..];
    let table = entry.get("table").and_then(Value::as_str).unwrap_or("");
    let id = format!("{table}\0{name}");
    let value = entry
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    if let Some(existing) = detail.get_mut(&id) {
        existing.fields.insert(field.to_owned(), value);
        return Ok(());
    }
    let mut fields = HashMap::new();
    fields.insert(field.to_owned(), value);
    detail.insert(
        id,
        DetailTable {
            name: name.to_owned(),
            section: section.to_owned(),
            line: entry.get("line").and_then(Value::as_f64).unwrap_or(0.0),
            fields,
        },
    );
    Ok(())
}

fn inline_declaration(entry: &Value, section: &str) -> CoreResult<Option<Value>> {
    let key = entry.get("key").and_then(Value::as_str).unwrap_or("");
    let value = entry.get("value").and_then(Value::as_str).unwrap_or("");
    let fields = match string_value(Some(value))? {
        Some(_) => HashMap::from([("version".to_owned(), value.to_owned())]),
        None => match inline_table(value) {
            Some(fields) => fields,
            None => return Ok(None),
        },
    };
    dependency_from(
        key,
        &fields,
        section,
        entry.get("line").and_then(Value::as_f64).unwrap_or(0.0),
    )
}

fn collect_key_value(
    entry: &Value,
    detail: &mut IndexMap<String, DetailTable>,
    declarations: &mut Vec<Value>,
) -> CoreResult<()> {
    let table = entry.get("table").and_then(Value::as_str).unwrap_or("");
    if is_package_table(table) {
        if let Some(edition) = edition_declaration(entry)? {
            declarations.push(edition);
        }
        return Ok(());
    }
    if let Some(own) = detail.get_mut(table) {
        own.fields.insert(
            entry
                .get("key")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            entry
                .get("value")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
        );
        return Ok(());
    }
    let Some(found) = section_of(table)? else {
        return Ok(());
    };
    if found.name.is_some() {
        return Ok(());
    }
    let key = entry.get("key").and_then(Value::as_str).unwrap_or("");
    if key.contains('.') {
        add_dotted_field(entry, &found.section, detail)?;
        return Ok(());
    }
    if let Some(declaration) = inline_declaration(entry, &found.section)? {
        declarations.push(declaration);
    }
    Ok(())
}

pub fn parse_cargo_toml(contents: &str) -> CoreResult<Vec<Value>> {
    let Some(lines) = read_toml_lines(contents)? else {
        return Ok(Vec::new());
    };
    let mut declarations = Vec::new();
    let mut detail: IndexMap<String, DetailTable> = IndexMap::new();
    for entry in lines {
        if let Some(header) = entry.get("header").and_then(Value::as_str) {
            start_detail_table(&entry, header, &mut detail)?;
        } else if is_key_value(&entry) {
            collect_key_value(&entry, &mut detail, &mut declarations)?;
        }
    }
    for own in detail.values() {
        if let Some(declaration) = dependency_from(&own.name, &own.fields, &own.section, own.line)?
        {
            declarations.push(declaration);
        }
    }
    declarations.sort_by(|left, right| {
        let left_line = left.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        let right_line = right.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        left_line
            .partial_cmp(&right_line)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(declarations)
}
