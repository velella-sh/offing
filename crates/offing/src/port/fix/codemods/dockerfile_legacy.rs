//! Port of `src/fix/codemods/dockerfile-legacy.ts`.

use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Value, json};

use crate::port::collation::locale_compare;
use crate::port::detectors::special_support::{JS_SPACE_INNER, js_space_pattern};
use crate::port::fix::codemods::shared::edits::{TrackedPatch, diff_for};
use crate::port::fix::codemods::shared::source::{basename, read_repository_file};
use crate::port::required::{CoreResult, js_trim};
use crate::port::usage::support::is_js_whitespace;
use crate::types::{FilePatch, Finding, ScanResult};

const DOCKERFILE_PATTERN: &str =
    r"^(?:Dockerfile|Containerfile)(?:\.[A-Za-z0-9_.-]+)?$|\.(?:Dockerfile|Containerfile)$";
const MAINTAINER_RULE: &str = "container.dockerfile.maintainer";
const LEGACY_ENV_RULE: &str = "container.dockerfile.legacy-env-format";
const ONBUILD_REASON: &str =
    "The instruction is inside an ONBUILD trigger, which this codemod does not rewrite.";
const CONTINUATION_REASON: &str =
    "The instruction continues on another line, which this codemod does not rewrite.";
const HEREDOC_REASON: &str = "The value contains a heredoc, which this codemod does not rewrite.";
const QUOTE_REASON: &str =
    "The value contains a quote, which this codemod does not rewrite safely.";
const BACKSLASH_REASON: &str =
    "The value contains a backslash, which this codemod does not rewrite safely.";

static DOCKERFILE: LazyLock<Regex> = LazyLock::new(|| Regex::new(DOCKERFILE_PATTERN).unwrap());
static ONBUILD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)^{}*ONBUILD(?-u:\b)",
        js_space_pattern(r"\s")
    ))
    .unwrap()
});
static CONTINUATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"\\{}*$", js_space_pattern(r"\s"))).unwrap());
static HEREDOC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"<<-?{}*['"]?[A-Za-z_]"#,
        js_space_pattern(r"\s")
    ))
    .unwrap()
});
static MAINTAINER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)^({}*)MAINTAINER{}+((?s:.*))$",
        js_space_pattern(r"\s"),
        js_space_pattern(r"\s")
    ))
    .unwrap()
});
static ENV: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)^({}*)ENV{}+([^{JS_SPACE_INNER}]+)(?:{}+((?s:.*)))?$",
        js_space_pattern(r"\s"),
        js_space_pattern(r"\s"),
        js_space_pattern(r"\s")
    ))
    .unwrap()
});

#[derive(Clone, Debug)]
pub struct Target {
    rule_id: String,
    findings: Vec<Finding>,
}

pub fn line_ending(line: &str) -> String {
    if line.ends_with('\r') {
        "\r".to_owned()
    } else {
        String::new()
    }
}

fn collapse_whitespace(value: &str) -> String {
    let mut out = String::new();
    let mut in_space = false;
    for character in value.chars() {
        if is_js_whitespace(character) {
            if !in_space {
                out.push(' ');
                in_space = true;
            }
        } else {
            out.push(character);
            in_space = false;
        }
    }
    out
}

/// ```typescript
/// parseMaintainer(line: string): { indent: string; value: string } | { reason: string }
/// ```
pub fn parse_maintainer(line: &str) -> Value {
    let Some(matched) = MAINTAINER.captures(line) else {
        return json!({"reason": "The line is not a MAINTAINER instruction."});
    };
    let value = js_trim(matched.get(2).map(|m| m.as_str()).unwrap_or("")).to_owned();
    if value.is_empty() {
        return json!({"reason": "The MAINTAINER instruction has no author text to rewrite."});
    }
    json!({
        "indent": matched.get(1).map(|m| m.as_str()).unwrap_or(""),
        "value": value,
    })
}

/// ```typescript
/// parseLegacyEnv(line: string): { indent: string; key: string; value: string } | { reason: string }
/// ```
pub fn parse_legacy_env(line: &str) -> Value {
    let Some(matched) = ENV.captures(line) else {
        return json!({"reason": "The line is not an ENV instruction."});
    };
    let key = matched.get(2).map(|m| m.as_str()).unwrap_or("");
    if key.contains('=') {
        return json!({"reason": "The ENV instruction already uses the key=value form."});
    }
    let raw_value = matched.get(3).map(|m| m.as_str()).unwrap_or("");
    let value = collapse_whitespace(js_trim(raw_value));
    if value.is_empty() {
        return json!({"reason": "The ENV instruction has no value to rewrite."});
    }
    json!({
        "indent": matched.get(1).map(|m| m.as_str()).unwrap_or(""),
        "key": key,
        "value": value,
    })
}

fn is_reason(value: &Value) -> Option<String> {
    value
        .get("reason")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// Rewrites one deprecated instruction, or says why quoting it would change its value.
pub fn rewrite(line: &str, rule_id: &str) -> Value {
    if ONBUILD.is_match(line) {
        return json!({"reason": ONBUILD_REASON});
    }
    if CONTINUATION.is_match(line) {
        return json!({"reason": CONTINUATION_REASON});
    }
    if rule_id == MAINTAINER_RULE {
        let parsed = parse_maintainer(line);
        if let Some(reason) = is_reason(&parsed) {
            return json!({"reason": reason});
        }
        let indent = parsed.get("indent").and_then(Value::as_str).unwrap_or("");
        let value = parsed.get("value").and_then(Value::as_str).unwrap_or("");
        if HEREDOC.is_match(value) {
            return json!({"reason": HEREDOC_REASON});
        }
        if value.contains('"') {
            return json!({"reason": QUOTE_REASON});
        }
        if value.contains('\\') {
            return json!({"reason": BACKSLASH_REASON});
        }
        return json!({
            "text": format!(
                "{indent}LABEL org.opencontainers.image.authors=\"{value}\"{}",
                line_ending(line)
            )
        });
    }
    let parsed = parse_legacy_env(line);
    if let Some(reason) = is_reason(&parsed) {
        return json!({"reason": reason});
    }
    let indent = parsed.get("indent").and_then(Value::as_str).unwrap_or("");
    let key = parsed.get("key").and_then(Value::as_str).unwrap_or("");
    let value = parsed.get("value").and_then(Value::as_str).unwrap_or("");
    if HEREDOC.is_match(value) {
        return json!({"reason": HEREDOC_REASON});
    }
    if value.contains('"') {
        return json!({"reason": QUOTE_REASON});
    }
    if value.contains('\\') {
        return json!({"reason": BACKSLASH_REASON});
    }
    json!({
        "text": format!("{indent}ENV {key}=\"{value}\"{}", line_ending(line))
    })
}

/// The Dockerfiles that carry a legacy instruction finding, each with its findings by line.
pub fn legacy_targets(
    findings: &[Finding],
    refuse: &mut dyn FnMut(&Finding, &str),
) -> IndexMap<String, IndexMap<usize, Target>> {
    let mut targets: IndexMap<String, IndexMap<usize, Target>> = IndexMap::new();
    for finding in findings {
        if finding.detector != "container"
            || !DOCKERFILE.is_match(&basename(&finding.location.path))
        {
            continue;
        }
        if finding.rule_id != MAINTAINER_RULE && finding.rule_id != LEGACY_ENV_RULE {
            continue;
        }
        let Some(line) = finding.location.line else {
            refuse(finding, "The finding names no line to rewrite.");
            continue;
        };
        let line = line as usize;
        let lines = targets.entry(finding.location.path.clone()).or_default();
        let target = lines.entry(line).or_insert_with(|| Target {
            rule_id: finding.rule_id.clone(),
            findings: Vec::new(),
        });
        target.findings.push(finding.clone());
    }
    targets
}

fn decline(lines: &IndexMap<usize, Target>, refuse: &mut dyn FnMut(&Finding, &str), reason: &str) {
    for target in lines.values() {
        for finding in &target.findings {
            refuse(finding, reason);
        }
    }
}

/// The rewritten Dockerfile patch, or `None` when no instruction changes.
pub fn plan_file(
    root: &str,
    path: &str,
    lines: &IndexMap<usize, Target>,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> Option<FilePatch> {
    let before = match read_repository_file(root, path, "Dockerfile") {
        Ok(text) => text,
        Err(reason) => {
            decline(lines, refuse, &reason);
            return None;
        }
    };
    let original: Vec<&str> = before.split('\n').collect();
    let (text, refusals) = rewrite_instructions(&original, lines);
    let patch = diff_for(path, &before, &text);
    let updated: Vec<&str> = text.split('\n').collect();
    for (line, target) in lines {
        let index = line.wrapping_sub(1);
        let original_line = original.get(index).copied();
        let updated_line = updated.get(index).copied();
        if updated_line == original_line {
            let reason = refusals.get(line).cloned().unwrap_or_else(|| {
                "The line no longer carries the deprecated instruction.".to_owned()
            });
            for finding in &target.findings {
                refuse(finding, &reason);
            }
        }
    }
    patch
}

/// The file with each targeted instruction rewritten, and the reason each one left alone was declined.
pub fn rewrite_instructions(
    original: &[&str],
    lines: &IndexMap<usize, Target>,
) -> (String, IndexMap<usize, String>) {
    let mut refusals: IndexMap<usize, String> = IndexMap::new();
    let rewritten: Vec<String> = original
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let Some(target) = lines.get(&(index + 1)) else {
                return (*line).to_owned();
            };
            let value = rewrite(line, &target.rule_id);
            if let Some(reason) = is_reason(&value) {
                refusals.insert(index + 1, reason);
                return (*line).to_owned();
            }
            value
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or(line)
                .to_owned()
        })
        .collect();
    (rewritten.join("\n"), refusals)
}

/// Plans the Dockerfile legacy rewrites for the findings in `result`.
pub fn plan(result: &ScanResult) -> CoreResult<Vec<FilePatch>> {
    Ok(plan_with_refuse(result, &mut |_, _| {})?
        .into_iter()
        .map(TrackedPatch::into_patch)
        .collect())
}

pub fn plan_with_refuse(
    result: &ScanResult,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> CoreResult<Vec<TrackedPatch>> {
    let targets = legacy_targets(&result.findings, refuse);
    let mut paths: Vec<&String> = targets.keys().collect();
    paths.sort_by(|left, right| locale_compare(left, right));
    let mut patches = Vec::new();
    for path in paths {
        let lines = &targets[path];
        if let Some(patch) = plan_file(&result.root, path, lines, refuse) {
            patches.push(TrackedPatch::from(patch));
        }
    }
    Ok(patches)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_instructions_and_keeps_crlf() {
        assert_eq!(
            rewrite("MAINTAINER Dev Team", MAINTAINER_RULE)["text"],
            json!("LABEL org.opencontainers.image.authors=\"Dev Team\"")
        );
        assert_eq!(
            rewrite("ENV A one   two\r", LEGACY_ENV_RULE)["text"],
            json!("ENV A=\"one two\"\r")
        );
        assert_eq!(
            rewrite("ENV A=one", LEGACY_ENV_RULE)["reason"],
            json!("The ENV instruction already uses the key=value form.")
        );
        assert_eq!(
            rewrite("ONBUILD ENV A one", LEGACY_ENV_RULE)["reason"],
            json!(ONBUILD_REASON)
        );
    }
}
