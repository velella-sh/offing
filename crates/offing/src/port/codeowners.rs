//! Port of `src/codeowners.ts`.

use std::collections::{HashMap, HashSet};

use regex::Regex;
use serde_json::{Map, Value};

use crate::port::collation::locale_compare;
use crate::port::required::{CoreResult, JsError};

pub const CODEOWNERS_LOCATIONS: [&str; 3] = [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS"];
pub const GITLAB_CODEOWNERS_LOCATIONS: [&str; 3] =
    ["CODEOWNERS", "docs/CODEOWNERS", ".gitlab/CODEOWNERS"];

#[derive(Clone, Debug)]
pub struct CodeownersRule {
    pub pattern: String,
    pub owners: Vec<String>,
    pub matches: Regex,
    pub section: Option<String>,
}

fn escape_reg_exp_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if ".+^${}()|[]\\".contains(character) {
            out.push('\\');
        }
        out.push(character);
    }
    out
}

/// ```typescript
/// patternToRegExp(pattern: string): RegExp
/// ```
pub fn pattern_to_reg_exp_source(pattern: &str) -> CoreResult<String> {
    let directory = pattern.ends_with('/');
    let body = if directory {
        &pattern[..pattern.len() - 1]
    } else {
        pattern
    };
    let anchored = body.starts_with('/') || body.contains('/');
    let trimmed = body.strip_prefix('/').unwrap_or(body);
    let segments: Vec<&str> = trimmed.split('/').collect();
    let mut source = String::new();
    for (index, segment) in segments.iter().enumerate() {
        let last = index == segments.len() - 1;
        if *segment == "**" {
            source.push_str(if last { ".*" } else { "(?:.*/)?" });
            continue;
        }
        for character in segment.chars() {
            match character {
                '*' => source.push_str("[^/]*"),
                '?' => source.push_str("[^/]"),
                other => source.push_str(&escape_reg_exp_text(&other.to_string())),
            }
        }
        if !last {
            source.push('/');
        }
    }
    let last_segment = segments.last().copied().unwrap_or("");
    let covers = if directory {
        "/.*"
    } else if last_segment.contains('*') || last_segment.contains('?') {
        ""
    } else {
        "(?:/.*)?"
    };
    Ok(format!(
        "^{}{}{}$",
        if anchored { "" } else { "(?:.*/)?" },
        source,
        covers
    ))
}

fn pattern_regex(pattern: &str) -> CoreResult<Regex> {
    let source = pattern_to_reg_exp_source(pattern)?;
    Regex::new(&source).map_err(|error| JsError::error(error.to_string()))
}

fn strip_comment(line: &str) -> &str {
    let characters: Vec<(usize, char)> = line.char_indices().collect();
    let mut previous: Option<char> = None;
    for (index, character) in characters {
        if character == '#' && (index == 0 || previous.is_some_and(is_js_space)) {
            return &line[..index];
        }
        previous = Some(character);
    }
    line
}

fn is_js_space(character: char) -> bool {
    character.is_whitespace()
        || matches!(
            character,
            '\u{feff}'
                | '\u{00a0}'
                | '\u{1680}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
        )
}

fn trim_js(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

/// ```typescript
/// parseCodeowners(text: string, host: "github" | "gitlab" = "github"): CodeownersRule[]
/// ```
pub fn parse_codeowners(text: &str, host: Option<&str>) -> CoreResult<Vec<CodeownersRule>> {
    let gitlab = host == Some("gitlab");
    let mut rules: Vec<CodeownersRule> = Vec::new();
    let mut defaults: HashMap<String, Vec<String>> = HashMap::new();
    let mut section: Option<String> = None;
    let heading_re = Regex::new(r"^\^?\[([^\]]+)\](?:\[\d+\])?(?:\s+(.+))?$")
        .map_err(|error| JsError::error(error.to_string()))?;
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    for raw in normalized.split('\n') {
        let line = trim_js(strip_comment(raw));
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') || line.starts_with("^[") {
            if gitlab
                && let Some(captures) = heading_re.captures(line)
                && let Some(name) = captures.get(1)
            {
                let key = trim_js(name.as_str()).to_lowercase();
                section = Some(key.clone());
                if let Some(values) = captures.get(2) {
                    let owners: Vec<String> = values
                        .as_str()
                        .split(is_js_space)
                        .filter(|part| !part.is_empty())
                        .map(str::to_owned)
                        .collect();
                    defaults.insert(key, owners);
                }
            }
            continue;
        }
        let mut parts = line.split(is_js_space).filter(|part| !part.is_empty());
        let Some(pattern) = parts.next() else {
            continue;
        };
        let owners: Vec<String> = parts.map(str::to_owned).collect();
        rules.push(CodeownersRule {
            pattern: pattern.to_owned(),
            owners,
            matches: pattern_regex(pattern)?,
            section: section.clone(),
        });
    }
    Ok(rules
        .into_iter()
        .map(|mut rule| {
            if let Some(section) = &rule.section
                && rule.owners.is_empty()
            {
                rule.owners = defaults.get(section).cloned().unwrap_or_default();
            }
            rule
        })
        .collect())
}

fn normalize_owner_path(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    if let Some(rest) = normalized.strip_prefix("./") {
        rest.to_owned()
    } else if let Some(rest) = normalized.strip_prefix('/') {
        rest.to_owned()
    } else {
        normalized
    }
}

/// ```typescript
/// ownersOf(rules: readonly CodeownersRule[], path: string): string[]
/// ```
pub fn owners_of(rules: &[CodeownersRule], path: &str) -> CoreResult<Vec<String>> {
    let normalized = normalize_owner_path(path);
    let mut by_section: Vec<(Option<String>, Vec<String>)> = Vec::new();
    for rule in rules {
        if rule.matches.is_match(&normalized) {
            let section_key = rule.section.clone();
            if let Some(entry) = by_section.iter_mut().find(|(key, _)| *key == section_key) {
                entry.1 = rule.owners.clone();
            } else {
                by_section.push((section_key, rule.owners.clone()));
            }
        }
    }
    let mut seen = HashSet::new();
    let mut owners = Vec::new();
    for (_, values) in by_section {
        for owner in values {
            if seen.insert(owner.clone()) {
                owners.push(owner);
            }
        }
    }
    Ok(owners)
}

/// ```typescript
/// groupByOwner(result: Pick<ScanResult, "root" | "findings">, rules: readonly CodeownersRule[], codeowners: string | null): OwnerGroups
/// ```
pub fn group_by_owner(
    result: &Value,
    rules: &[CodeownersRule],
    codeowners: Option<&str>,
) -> CoreResult<Value> {
    let findings = result
        .get("findings")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let root = result
        .get("root")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let mut groups: Vec<(String, Vec<Value>)> = Vec::new();
    let mut unowned: Vec<Value> = Vec::new();
    for finding in findings {
        let path = finding
            .get("location")
            .and_then(|location| location.get("path"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let owners = owners_of(rules, path)?;
        if owners.is_empty() {
            unowned.push(finding.clone());
        }
        for owner in owners {
            if let Some((_, list)) = groups.iter_mut().find(|(name, _)| *name == owner) {
                list.push(finding.clone());
            } else {
                groups.push((owner, vec![finding.clone()]));
            }
        }
    }
    groups.sort_by(
        |(left_owner, left_findings), (right_owner, right_findings)| {
            right_findings
                .len()
                .cmp(&left_findings.len())
                .then_with(|| locale_compare(left_owner, right_owner))
        },
    );
    let owners: Vec<Value> = groups
        .into_iter()
        .map(|(owner, findings)| {
            Value::Object(Map::from_iter([
                ("owner".into(), Value::String(owner)),
                ("findings".into(), Value::Array(findings)),
            ]))
        })
        .collect();
    Ok(serde_json::json!({
        "schemaVersion": "offing.owners.v1",
        "root": root,
        "codeowners": codeowners,
        "owners": owners,
        "unowned": unowned,
    }))
}

/// ```typescript
/// groupScanByOwner(result: Pick<ScanResult, "root" | "findings">): Promise<OwnerGroups>
/// ```
pub fn group_scan_by_owner(result: &Value) -> CoreResult<Value> {
    let root = result.get("root").and_then(Value::as_str).unwrap_or("");
    for location in CODEOWNERS_LOCATIONS {
        let path = std::path::Path::new(root).join(location);
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let rules = parse_codeowners(&text, None)?;
        return group_by_owner(result, &rules, Some(location));
    }
    group_by_owner(result, &[], None)
}

/// ```typescript
/// renderOwnerGroupsText(groups: OwnerGroups): string
/// ```
pub fn render_owner_groups_text(groups: &Value) -> CoreResult<String> {
    let root = groups.get("root").and_then(Value::as_str).unwrap_or("");
    let codeowners = groups
        .get("codeowners")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    let owners = groups
        .get("owners")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let unowned = groups
        .get("unowned")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut unique = HashSet::new();
    for group in &owners {
        if let Some(findings) = group.get("findings").and_then(Value::as_array) {
            for finding in findings {
                unique.insert(finding_identity(finding));
            }
        }
    }
    for finding in &unowned {
        unique.insert(finding_identity(finding));
    }
    let total = unique.len();
    let mut lines = vec![
        "Offing scan by owner".to_owned(),
        format!("Repository: {root}"),
        format!("Findings: {total}"),
        if let Some(codeowners) = codeowners {
            format!("CODEOWNERS: {codeowners}")
        } else {
            "CODEOWNERS: none found; every finding is unowned".into()
        },
    ];
    let mut section = |title: &str, findings: &[Value]| {
        lines.push(String::new());
        lines.push(format!("{title} ({})", findings.len()));
        for finding in findings {
            let severity = finding
                .get("severity")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_uppercase();
            let title = finding.get("title").and_then(Value::as_str).unwrap_or("");
            lines.push(format!("  {severity} {title}"));
            let path = finding
                .get("location")
                .and_then(|location| location.get("path"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let line = finding
                .get("location")
                .and_then(|location| location.get("line"))
                .and_then(Value::as_f64)
                .filter(|line| *line != 0.0 && !line.is_nan())
                .map(|line| format!(":{}", crate::port::required::js_number(line)))
                .unwrap_or_default();
            lines.push(format!("    {path}{line}"));
        }
    };
    for group in &owners {
        let owner = group.get("owner").and_then(Value::as_str).unwrap_or("");
        let findings = group
            .get("findings")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        section(owner, &findings);
    }
    if !unowned.is_empty() {
        section("Unowned", &unowned);
    }
    Ok(lines.join("\n"))
}

fn finding_identity(finding: &Value) -> String {
    finding
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| finding.to_string())
}
