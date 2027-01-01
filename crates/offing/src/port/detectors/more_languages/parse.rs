//! Port of `src/detectors/more-languages/parse.ts`.

use crate::port::detectors::special_support::{
    JS_SPACE_CLASS, JS_SPACE_INNER, js_space_pattern, js_trim, js_trim_start, split_crlf_lines,
};
use crate::port::required::CoreResult;
use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
const MAXIMUM_LINE_LENGTH: usize = 4096;

static LUA_DEPENDENCY: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(&js_space_pattern(
        r#"(["'])lua\s*((?:~>|[<>=~]=?)?\s*\d[^"']*)\1"#,
    ))
    .expect("lua dependency")
});
static LUA_COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^([^"']*)--.*$"#).expect("lua comment"));
static PERL_REQUIREMENT: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(&js_space_pattern(
        r#"^\s*requires\s*\(?\s*(["'])perl\1\s*(?:,|=>)\s*(["']?)([^"';)#]+)\2"#,
    ))
    .expect("perl requirement")
});
static CLAUSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(r"^\s*([<>=!]*)\s*(.*?)\s*$")).expect("perl clause")
});
static DECIMAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([0-9]+)\.([0-9]{1,6})$").expect("decimal"));
static GHC_PIN: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(&js_space_pattern(
        r#"^(?:compiler|resolver|snapshot)\s*:\s*(["']?)ghc-([0-9]+\.[0-9]+\.[0-9]+)\1\s*(?:#.*)?$"#,
    ))
    .expect("ghc pin")
});
static TESTED_WITH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(r"(?i)^\s*tested-with\s*:")).expect("tested-with")
});
static CABAL_SPLIT: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(&js_space_pattern(
        r",?\s*(?=\b[A-Za-z][A-Za-z0-9_-]*\s*(?:[<>=^{]))",
    ))
    .expect("cabal split")
});
static GHC_ENTRY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)^GHC{JS_SPACE_CLASS}*(.*?)[{JS_SPACE_INNER},]*$"
    ))
    .expect("ghc entry")
});
static CABAL_SET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(r"(?:==|\^>=)\s*\{([^}]*)\}")).expect("cabal set")
});
static JULIA_CLAUSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(
        r"^\s*([\^~=]?)\s*([0-9]+(?:\.[0-9]+){0,2})\s*$",
    ))
    .expect("julia clause")
});
static JULIA_PROJECT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(r#"^julia\s*=\s*"([^"]*)""#)).expect("julia project")
});
static JULIA_MANIFEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&js_space_pattern(
        r#"^julia_version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)""#,
    ))
    .expect("julia manifest")
});

fn lines(contents: &str) -> Vec<String> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    split_crlf_lines(contents)
        .into_iter()
        .map(|line| {
            if line.encode_utf16().count() > MAXIMUM_LINE_LENGTH {
                String::new()
            } else {
                line
            }
        })
        .collect()
}

pub fn parse_rockspec(contents: &str) -> CoreResult<Vec<Value>> {
    let mut found = Vec::new();
    for (index, line) in lines(contents).into_iter().enumerate() {
        let stripped = LUA_COMMENT.replace(&line, "$1");
        if let Ok(Some(captures)) = LUA_DEPENDENCY.captures(&stripped)
            && let Some(value) = captures.get(2)
        {
            found.push(json!({"value": js_trim(value.as_str()), "line": (index + 1) as f64}));
        }
    }
    Ok(found)
}

fn perl_clause(clause: &str) -> String {
    let (operator, number) = CLAUSE
        .captures(clause)
        .map(|found| {
            (
                found.get(1).map_or("", |m| m.as_str()),
                found.get(2).map_or("", |m| m.as_str()),
            )
        })
        .unwrap_or(("", ""));
    let dotted = DECIMAL.captures(number).and_then(|decimal| {
        let major = decimal.get(1)?.as_str();
        let minor = decimal.get(2)?.as_str();
        let digits = format!("{minor:0<6}");
        let first = digits[0..3].parse::<u32>().ok()?;
        let second = digits[3..6].parse::<u32>().ok()?;
        Some(format!("{major}.{first}.{second}"))
    });
    let dotted = dotted.unwrap_or_else(|| number.to_owned());
    let operator = if operator.is_empty() { ">=" } else { operator };
    format!("{operator} {dotted}")
}

pub fn parse_cpanfile(contents: &str) -> CoreResult<Vec<Value>> {
    let mut found = Vec::new();
    for (index, line) in lines(contents).into_iter().enumerate() {
        if let Ok(Some(captures)) = PERL_REQUIREMENT.captures(&line)
            && let Some(requirement) = captures.get(3)
        {
            let value = requirement
                .as_str()
                .split(',')
                .map(perl_clause)
                .collect::<Vec<_>>()
                .join(", ");
            found.push(json!({"value": value, "line": (index + 1) as f64}));
        }
    }
    Ok(found)
}

pub fn parse_stack_yaml(contents: &str) -> CoreResult<Vec<Value>> {
    let mut pins: Vec<(String, f64, bool)> = Vec::new();
    for (index, line) in lines(contents).into_iter().enumerate() {
        if let Ok(Some(captures)) = GHC_PIN.captures(&line)
            && let Some(value) = captures.get(2)
        {
            pins.push((
                value.as_str().to_owned(),
                (index + 1) as f64,
                line.starts_with("compiler"),
            ));
        }
    }
    if let Some(pin) = pins.iter().find(|pin| pin.2).or_else(|| pins.first()) {
        return Ok(vec![json!({"value": pin.0, "line": pin.1})]);
    }
    Ok(Vec::new())
}

pub fn parse_cabal(contents: &str) -> CoreResult<Vec<Value>> {
    let all = lines(contents);
    let Some(start) = all.iter().position(|line| TESTED_WITH.is_match(line)) else {
        return Ok(Vec::new());
    };
    let indent =
        |line: &str| line.encode_utf16().count() - js_trim_start(line).encode_utf16().count();
    let start_indent = indent(&all[start]);
    let mut field = all[start]
        .split_once(':')
        .map(|(_, rest)| rest.to_owned())
        .unwrap_or_default();
    for line in &all[start + 1..] {
        if js_trim(line).is_empty() || indent(line) <= start_indent {
            break;
        }
        if !js_trim_start(line).starts_with("--") {
            field.push(' ');
            field.push_str(line);
        }
    }
    let groups: Vec<String> = CABAL_SPLIT
        .split(&field)
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let captures = GHC_ENTRY.captures(js_trim(entry))?;
            let value = captures.get(1)?.as_str();
            let expanded = CABAL_SET.replace_all(value, |caps: &regex::Captures| {
                let set = caps.get(1).map_or("", |m| m.as_str());
                set.split(',')
                    .map(|item| format!("=={}", js_trim(item)))
                    .collect::<Vec<_>>()
                    .join(" || ")
            });
            Some(expanded.replace("&&", " "))
        })
        .collect();
    if groups.is_empty() {
        Ok(Vec::new())
    } else {
        Ok(vec![
            json!({"value": groups.join(" || "), "line": (start + 1) as f64}),
        ])
    }
}

fn julia_clause(clause: &str) -> String {
    let Some(captures) = JULIA_CLAUSE.captures(clause) else {
        return "unreadable".to_owned();
    };
    let operator = captures.get(1).map_or("", |m| m.as_str());
    let number = captures.get(2).map_or("", |m| m.as_str());
    if number.is_empty() {
        return "unreadable".to_owned();
    }
    if operator == "=" {
        return number.to_owned();
    }
    if operator != "~" {
        return format!("^{number}");
    }
    let mut parts = number.split('.');
    match (parts.next(), parts.next()) {
        (Some(major), Some(minor)) => format!("~> {major}.{minor}"),
        _ => format!("^{number}"),
    }
}

pub fn parse_julia_project(contents: &str) -> CoreResult<Vec<Value>> {
    let mut section = String::new();
    for (index, line) in lines(contents).into_iter().enumerate() {
        if line.starts_with('[') {
            section = js_trim(&line).to_owned();
        }
        if section != "[compat]" {
            continue;
        }
        if let Some(captures) = JULIA_PROJECT.captures(&line)
            && let Some(value) = captures.get(1)
        {
            let joined = value
                .as_str()
                .split(',')
                .map(julia_clause)
                .collect::<Vec<_>>()
                .join(" || ");
            return Ok(vec![json!({"value": joined, "line": (index + 1) as f64})]);
        }
    }
    Ok(Vec::new())
}

pub fn parse_julia_manifest(contents: &str) -> CoreResult<Vec<Value>> {
    for (index, line) in lines(contents).into_iter().enumerate() {
        if let Some(captures) = JULIA_MANIFEST.captures(&line)
            && let Some(value) = captures.get(1)
        {
            return Ok(vec![
                json!({"value": value.as_str(), "line": (index + 1) as f64}),
            ]);
        }
    }
    Ok(Vec::new())
}
