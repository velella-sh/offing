//! Port of `src/detectors/terraform/parse-version-files.ts`.

use crate::port::required::{CoreResult, js_trim};
use crate::port::version_files::tool_versions::parse_tool_version_entries;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const MAXIMUM_INPUT_BYTES: usize = 64 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 1024;
pub const TERRAFORM_VERSION: &str = r"^[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$";

static TERRAFORM_VERSION_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(TERRAFORM_VERSION).expect("valid terraform version regex"));

fn split_legacy_newlines(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'\r' {
            lines.push(text[start..index].to_owned());
            if index + 1 < bytes.len() && bytes[index + 1] == b'\n' {
                index += 2;
            } else {
                index += 1;
            }
            start = index;
        } else if bytes[index] == b'\n' {
            lines.push(text[start..index].to_owned());
            index += 1;
            start = index;
        } else {
            index += 1;
        }
    }
    lines.push(text[start..].to_owned());
    lines
}

/// ```typescript
/// lines(contents: string): string[] | undefined
/// ```
pub fn lines(contents: &str) -> CoreResult<Option<Vec<String>>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(None);
    }
    let text = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let lines = split_legacy_newlines(text)
        .into_iter()
        .map(|line| {
            if line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
                "\0".to_owned()
            } else {
                line
            }
        })
        .collect();
    Ok(Some(lines))
}

/// ```typescript
/// withoutComment(line: string): string
/// ```
pub fn without_comment(line: &str) -> CoreResult<String> {
    let text = match line.find('#') {
        Some(hash) => &line[..hash],
        None => line,
    };
    Ok(js_trim(text).to_owned())
}

/// ```typescript
/// parseTerraformVersionFile(contents: string): TerraformCliDeclaration[]
/// ```
pub fn parse_terraform_version_file(contents: &str) -> CoreResult<Vec<Value>> {
    let Some(all) = lines(contents)? else {
        return Ok(Vec::new());
    };
    let mut entries: Vec<(String, usize)> = Vec::new();
    for (index, raw) in all.iter().enumerate() {
        let text = without_comment(raw)?;
        if !text.is_empty() {
            entries.push((text, index + 1));
        }
    }
    if entries.len() != 1 {
        return Ok(Vec::new());
    }
    let (text, line) = &entries[0];
    if !TERRAFORM_VERSION_RE.is_match(text) {
        return Ok(Vec::new());
    }
    Ok(vec![json!({
        "value": text,
        "line": line,
    })])
}

/// ```typescript
/// parseToolVersionsTerraform(contents: string): TerraformCliDeclaration[]
/// ```
pub fn parse_tool_versions_terraform(contents: &str) -> CoreResult<Vec<Value>> {
    let options = json!({
        "maxBytes": MAXIMUM_INPUT_BYTES,
        "maxLine": MAXIMUM_LINE_LENGTH,
        "legacyNewlines": true,
    });
    let entries = parse_tool_version_entries(contents, Some(&options))?;
    let entry = entries
        .into_iter()
        .find(|entry| entry.get("tool").and_then(Value::as_str) == Some("terraform"));
    let Some(entry) = entry else {
        return Ok(Vec::new());
    };
    let version = entry
        .get("versions")
        .and_then(Value::as_array)
        .and_then(|versions| versions.first())
        .and_then(Value::as_str)
        .map(str::to_owned);
    let Some(version) = version else {
        return Ok(Vec::new());
    };
    if !TERRAFORM_VERSION_RE.is_match(&version) {
        return Ok(Vec::new());
    }
    let line = entry.get("line").cloned().unwrap_or_else(|| Value::from(0));
    Ok(vec![json!({
        "value": version,
        "line": line,
    })])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_terraform_version_files() {
        assert_eq!(
            parse_terraform_version_file("0.12.31\n").unwrap(),
            vec![json!({"value": "0.12.31", "line": 1})]
        );
        assert_eq!(
            parse_terraform_version_file(include_str!(
                "../../../../../../tests/fixtures/terraform/positive/.terraform-version"
            ))
            .unwrap(),
            vec![json!({"value": "0.12.31", "line": 1})]
        );
        assert_eq!(
            parse_terraform_version_file("").unwrap(),
            Vec::<Value>::new()
        );
        assert_eq!(
            parse_terraform_version_file("# nothing\n\n").unwrap(),
            Vec::<Value>::new()
        );
        assert_eq!(
            parse_terraform_version_file("1.9.8\n1.8.0\n").unwrap(),
            Vec::<Value>::new()
        );
    }

    #[test]
    fn rejects_dynamic_and_partial_versions() {
        for value in [
            "latest",
            "latest:^1.8",
            "min-required",
            "system",
            "ref:main",
            "path:/opt/tf",
            "1.9",
            "v1.9.8",
            "1.9.x",
            "~> 1.9.0",
            "1.9.8 1.8.0",
        ] {
            assert_eq!(
                parse_terraform_version_file(&format!("{value}\n")).unwrap(),
                Vec::<Value>::new(),
                "{value}"
            );
            if !value.contains(' ') {
                assert_eq!(
                    parse_tool_versions_terraform(&format!("terraform {value}\n")).unwrap(),
                    Vec::<Value>::new(),
                    "{value}"
                );
            }
        }
    }

    #[test]
    fn accepts_comments_bom_crlf_and_prereleases() {
        assert_eq!(
            parse_terraform_version_file("\u{feff}# pinned\r\n\r\n1.10.0-rc1 # candidate\r\n")
                .unwrap(),
            vec![json!({"value": "1.10.0-rc1", "line": 3})]
        );
        assert_eq!(
            parse_tool_versions_terraform(
                "nodejs 22.11.0\r\n  terraform   1.9.8   1.8.0  # primary\r\n"
            )
            .unwrap(),
            vec![json!({"value": "1.9.8", "line": 2})]
        );
        assert_eq!(
            parse_tool_versions_terraform("terraform 1.9.8\nterraform 1.8.0\n").unwrap(),
            vec![json!({"value": "1.9.8", "line": 1})]
        );
    }

    #[test]
    fn bounds_oversized_input_and_lines() {
        let oversized = format!("{}\n1.9.8\n", "#".repeat(MAXIMUM_INPUT_BYTES + 1));
        assert!(parse_terraform_version_file(&oversized).unwrap().is_empty());
        let oversized = format!("{}\nterraform 1.9.8\n", "#".repeat(MAXIMUM_INPUT_BYTES + 1));
        assert!(
            parse_tool_versions_terraform(&oversized)
                .unwrap()
                .is_empty()
        );
        let long = format!("terraform 1.9.8 {}\n", "x".repeat(2000));
        assert!(parse_tool_versions_terraform(&long).unwrap().is_empty());
    }
}
