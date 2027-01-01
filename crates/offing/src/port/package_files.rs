//! Port of `src/package-files.ts`.

use std::path::{Component, Path, PathBuf};

use serde_json::{Map, Value};

use crate::port::required::{CoreResult, JsError, js_number};

/// The most bytes of one repository file this module reads.
pub const MAXIMUM_READ_BYTES: usize = 1024 * 1024;

/// The deepest object or array nesting this module parses from repository JSON.
pub const MAXIMUM_JSON_DEPTH: usize = 64;

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let high = char::from(bytes[index + 1]).to_digit(16);
            let low = char::from(bytes[index + 2]).to_digit(16);
            if let (Some(high), Some(low)) = (high, low) {
                out.push((high * 16 + low) as u8);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn file_url_to_path(module_url: &str) -> CoreResult<String> {
    let rest = module_url
        .strip_prefix("file://")
        .ok_or_else(|| JsError::type_error(format!("Invalid URL: {module_url}")))?;
    let path = if let Some(after) = rest.strip_prefix("localhost") {
        after.to_owned()
    } else if rest.starts_with('/') {
        rest.to_owned()
    } else if let Some(index) = rest.find('/') {
        rest[index..].to_owned()
    } else {
        format!("/{rest}")
    };
    Ok(percent_decode(&path))
}

fn resolve_path(directory: &str, path: &str) -> String {
    let joined: PathBuf = if Path::new(path).is_absolute() {
        PathBuf::from(path)
    } else {
        Path::new(directory).join(path)
    };
    let mut absolute = false;
    let mut prefix = String::new();
    let mut parts: Vec<String> = Vec::new();
    for component in joined.components() {
        match component {
            Component::Prefix(value) => prefix.push_str(&value.as_os_str().to_string_lossy()),
            Component::RootDir => absolute = true,
            Component::CurDir => {}
            Component::ParentDir => {
                if let Some(last) = parts.last() {
                    if last != ".." {
                        parts.pop();
                    } else if !absolute {
                        parts.push("..".into());
                    }
                } else if !absolute {
                    parts.push("..".into());
                }
            }
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
        }
    }
    if absolute {
        format!("{prefix}/{}", parts.join("/"))
    } else if parts.is_empty() {
        ".".to_owned()
    } else {
        format!("{prefix}{}", parts.join("/"))
    }
}

fn dirname(path: &str) -> String {
    match Path::new(path).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_string_lossy().into_owned(),
        Some(_) => ".".to_owned(),
        None => path.to_owned(),
    }
}

fn find_package_file_impl(path: &str, module_url: &str) -> CoreResult<String> {
    let mut directory = dirname(&file_url_to_path(module_url)?);
    loop {
        let candidate = resolve_path(&directory, path);
        match std::fs::metadata(&candidate) {
            Ok(_) => return Ok(candidate),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(JsError::error(error.to_string())),
        }
        let parent = dirname(&directory);
        if parent == directory {
            return Err(JsError::error(format!(
                "Offing package file not found: {path}"
            )));
        }
        directory = parent;
    }
}

/// ```typescript
/// findPackageFile(path: string, moduleUrl: string): Promise<string>
/// ```
pub fn find_package_file(path: &str, module_url: &str) -> CoreResult<String> {
    find_package_file_impl(path, module_url)
}

/// ```typescript
/// findPackageFileSync(path: string, moduleUrl: string): string
/// ```
pub fn find_package_file_sync(path: &str, module_url: &str) -> CoreResult<String> {
    find_package_file_impl(path, module_url)
}

/// ```typescript
/// readBoundedFile(path: string): Promise<BoundedReadResult | undefined>
/// ```
pub fn read_bounded_file(path: &str) -> CoreResult<Option<Value>> {
    let size = match std::fs::metadata(path) {
        Ok(metadata) => metadata.len(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(JsError::error(error.to_string())),
    };
    if size > MAXIMUM_READ_BYTES as u64 {
        let skipped = Map::from_iter([
            ("reason".into(), Value::String("file-too-large".into())),
            (
                "detail".into(),
                Value::String(format!(
                    "file is {size} bytes, above the {MAXIMUM_READ_BYTES}-byte limit"
                )),
            ),
        ]);
        return Ok(Some(Value::Object(Map::from_iter([(
            "skipped".into(),
            Value::Object(skipped),
        )]))));
    }
    let bytes = std::fs::read(path).map_err(|error| JsError::error(error.to_string()))?;
    let contents = String::from_utf8_lossy(&bytes).into_owned();
    Ok(Some(Value::Object(Map::from_iter([(
        "contents".into(),
        Value::String(contents),
    )]))))
}

/// ```typescript
/// jsonNestingDepth(contents: string): number
/// ```
pub fn json_nesting_depth(contents: &str) -> CoreResult<f64> {
    let mut depth = 0i64;
    let mut maximum = 0i64;
    let mut in_string = false;
    let mut chars = contents.chars();
    while let Some(character) = chars.next() {
        if in_string {
            if character == '\\' {
                chars.next();
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        match character {
            '"' => in_string = true,
            '{' | '[' => {
                depth += 1;
                maximum = maximum.max(depth);
            }
            '}' | ']' => depth -= 1,
            _ => {}
        }
    }
    Ok(maximum as f64)
}

/// ```typescript
/// parseBoundedJson(contents: string): BoundedParseResult | undefined
/// ```
pub fn parse_bounded_json(contents: &str) -> CoreResult<Option<Value>> {
    let depth = json_nesting_depth(contents)?;
    if depth > MAXIMUM_JSON_DEPTH as f64 {
        let skipped = Map::from_iter([
            ("reason".into(), Value::String("nesting-too-deep".into())),
            (
                "detail".into(),
                Value::String(format!(
                    "JSON nesting is {} levels deep, above the {MAXIMUM_JSON_DEPTH}-level limit",
                    js_number(depth)
                )),
            ),
        ]);
        return Ok(Some(Value::Object(Map::from_iter([(
            "skipped".into(),
            Value::Object(skipped),
        )]))));
    }
    match velella_ebb::validate::js::parse(contents) {
        Ok(value) => Ok(Some(Value::Object(Map::from_iter([(
            "value".into(),
            value,
        )])))),
        Err(_) => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn bounded_json_checks_depth_and_reports_limits() {
        let parsed = parse_bounded_json("{\"a\": [1, {\"b\": 2}]}").unwrap();
        assert_eq!(parsed, Some(json!({"value": {"a": [1, {"b": 2}]}})));
        assert!(parse_bounded_json("{bad").unwrap().is_none());
        let deep = format!("{}{}", "[".repeat(65), "]".repeat(65));
        let skipped = parse_bounded_json(&deep).unwrap().unwrap();
        assert_eq!(skipped["skipped"]["reason"], "nesting-too-deep");
        assert_eq!(
            skipped["skipped"]["detail"],
            "JSON nesting is 65 levels deep, above the 64-level limit"
        );
    }
}
