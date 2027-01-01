//! Port of `src/fix/codemods/packages/python.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde_json::{Map, Value};

use crate::port::detectors::python::parse_pyproject::collect_pyproject_dependencies;
use crate::port::detectors::python::script_block::{script_block, script_toml};
use crate::port::detectors::python::shared::{
    normalize_package_name, parse_requirement, parse_toml_document,
};
use crate::port::detectors::python::types::{Dependencies, ResolvedVersions};
use crate::port::fix::codemods::packages::ranges::python_range;
use crate::port::fix::codemods::shared::edits::{
    Edit, apply_edits, slice_utf16, utf16_len, utf16_offset,
};
use crate::port::required::{CoreResult, JsError};

const STYLE_REFUSAL: &str =
    "The successor version range cannot be represented in the existing Python version style.";

static REQUIREMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([ \t]*)([A-Za-z0-9_.-]+)([ \t]*)([^;#]*?)([ \t]*(?:[;#].*)?)$").unwrap()
});
static REQUIREMENTS_UNSAFE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?im)^[ \t]*(?:#.*(?:pip-compile|auto.generated)|-(?:[rc][ \t]|-(?:requirement|constraint)(?-u:\b)))|--hash(?-u:\b)|\\\r?$",
    )
    .unwrap()
});
static LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^\r\n]+").unwrap());
static STRING_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""([^"\r\n]*)"|'([^'\r\n]*)'"#).unwrap());
static POETRY_PROPERTY: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(
        r#"(?m)^([ \t]*)(["']?)([A-Za-z0-9_.-]+)\2([ \t]*=[ \t]*)(["'])([^"'\r\n]*)\5[ \t]*(?:#.*)?\r?$"#,
    )
    .unwrap()
});

fn requirement_rename(value: &str, from: &str, to: &str, vers: &str) -> CoreResult<Option<String>> {
    let Some(matched) = REQUIREMENT.captures(value) else {
        return Ok(None);
    };
    let Some(name) = matched.get(2).map(|m| m.as_str()) else {
        return Ok(None);
    };
    if normalize_package_name(name) != from {
        return Ok(None);
    }
    let original_range = matched.get(4).map(|m| m.as_str()).unwrap_or("");
    let Some(next) = python_range(original_range, vers, false)? else {
        return Ok(None);
    };
    Ok(Some(format!(
        "{}{}{}{}{}",
        matched.get(1).map(|m| m.as_str()).unwrap_or(""),
        to,
        matched.get(3).map(|m| m.as_str()).unwrap_or(""),
        next,
        matched.get(5).map(|m| m.as_str()).unwrap_or("")
    )))
}

/// Rewrites a requirements file line that names `from` to `to`.
pub fn requirements_manifest_edit(
    source: &str,
    from: &str,
    to: &str,
    vers: &str,
) -> CoreResult<Result<Vec<Edit>, String>> {
    if REQUIREMENTS_UNSAFE.is_match(source) {
        return Ok(Err(
            "The requirements file uses pip-generated, included, constrained, or hashed dependencies."
                .to_owned(),
        ));
    }
    let lines: Vec<(usize, String)> = LINE
        .find_iter(source)
        .map(|matched| {
            (
                utf16_offset(source, matched.start()),
                matched.as_str().to_owned(),
            )
        })
        .collect();
    let named = |line: &str| parse_requirement(line).map(|(name, _)| name);
    if lines
        .iter()
        .any(|(_, line)| named(line).as_deref() == Some(to))
    {
        return Ok(Err("The successor is already declared.".to_owned()));
    }
    let originals: Vec<&(usize, String)> = lines
        .iter()
        .filter(|(_, line)| named(line).as_deref() == Some(from))
        .collect();
    let Some(old) = originals.first() else {
        return Ok(Err(
            "The old package does not have one unambiguous requirements declaration.".to_owned(),
        ));
    };
    if originals.len() != 1 {
        return Ok(Err(
            "The old package does not have one unambiguous requirements declaration.".to_owned(),
        ));
    }
    let Some(replacement) = requirement_rename(&old.1, from, to, vers)? else {
        return Ok(Err(STYLE_REFUSAL.to_owned()));
    };
    Ok(Ok(vec![Edit::new(
        old.0,
        old.0 + utf16_len(&old.1),
        replacement,
    )]))
}

fn dependencies(source: &str) -> Option<Dependencies> {
    let document = parse_toml_document(source)?;
    let mut found = Dependencies::new();
    collect_pyproject_dependencies(
        "pyproject.toml",
        source,
        &document,
        &mut found,
        &mut ResolvedVersions::new(),
    );
    Some(found)
}

fn project_candidates(source: &str, from: &str, to: &str, vers: &str) -> CoreResult<Vec<Edit>> {
    let mut edits = Vec::new();
    for captured in STRING_TOKEN.captures_iter(source) {
        let Some(whole) = captured.get(0) else {
            continue;
        };
        let Some(value) = captured
            .get(1)
            .map(|m| m.as_str())
            .or_else(|| captured.get(2).map(|m| m.as_str()))
        else {
            continue;
        };
        if let Some(replacement) = requirement_rename(value, from, to, vers)? {
            let start = utf16_offset(source, whole.start());
            edits.push(Edit::new(
                start + 1,
                start + utf16_len(whole.as_str()) - 1,
                replacement,
            ));
        }
    }
    Ok(edits)
}

fn poetry_candidates(source: &str, from: &str, to: &str, vers: &str) -> CoreResult<Vec<Edit>> {
    let mut edits = Vec::new();
    for matched in POETRY_PROPERTY.captures_iter(source) {
        let matched = matched.map_err(|error| JsError::error(error.to_string()))?;
        let Some(full) = matched.get(0) else {
            continue;
        };
        let indent = matched.get(1).map(|m| m.as_str()).unwrap_or("");
        let key_quote = matched.get(2).map(|m| m.as_str()).unwrap_or("");
        let Some(name) = matched.get(3).map(|m| m.as_str()) else {
            continue;
        };
        let equals = matched.get(4).map(|m| m.as_str()).unwrap_or("");
        let quote = matched.get(5).map(|m| m.as_str()).unwrap_or("");
        let version = matched.get(6).map(|m| m.as_str()).unwrap_or("");
        if normalize_package_name(name) != from {
            continue;
        }
        let Some(next) = python_range(version, vers, true)? else {
            continue;
        };
        let start = utf16_offset(source, full.start());
        let prefix = format!("{indent}{key_quote}{name}{key_quote}{equals}{quote}{version}");
        edits.push(Edit::new(
            start,
            start + utf16_len(&prefix),
            format!("{indent}{key_quote}{to}{key_quote}{equals}{quote}{next}"),
        ));
    }
    Ok(edits)
}

pub fn pyproject_manifest_edit(
    source: &str,
    from: &str,
    to: &str,
    vers: &str,
) -> CoreResult<Result<Vec<Edit>, String>> {
    let Some(before) = dependencies(source) else {
        return Ok(Err(
            "The pyproject.toml package declaration is missing or invalid.".to_owned(),
        ));
    };
    if !before.contains_key(from) {
        return Ok(Err(
            "The pyproject.toml package declaration is missing or invalid.".to_owned(),
        ));
    }
    if before.contains_key(to) {
        return Ok(Err("The successor is already declared.".to_owned()));
    }
    let mut candidates = project_candidates(source, from, to, vers)?;
    candidates.extend(poetry_candidates(source, from, to, vers)?);
    let mut verified = Vec::new();
    for edit in candidates {
        let after = dependencies(&apply_edits(source, std::slice::from_ref(&edit)));
        let valid = after.is_some_and(|after| {
            after.contains_key(to) && !after.contains_key(from) && after.len() == before.len()
        });
        if valid {
            verified.push(edit);
        }
    }
    if verified.len() == 1 {
        Ok(Ok(verified))
    } else {
        Ok(Err(STYLE_REFUSAL.to_owned()))
    }
}

fn script_dependencies(source: &str) -> Option<Dependencies> {
    let block = script_block(source)?;
    let toml = script_toml(&block);
    let project = parse_toml_document(&toml)?;
    let mut document = Map::new();
    document.insert("project".to_owned(), project);
    let document = Value::Object(document);
    let mut found = Dependencies::new();
    collect_pyproject_dependencies(
        "script.py",
        &toml,
        &document,
        &mut found,
        &mut ResolvedVersions::new(),
    );
    Some(found)
}

/// The same swap inside a PEP 723 block, leaving every string outside it alone.
pub fn script_manifest_edit(
    source: &str,
    from: &str,
    to: &str,
    vers: &str,
) -> CoreResult<Result<Vec<Edit>, String>> {
    let Some(before) = script_dependencies(source) else {
        return Ok(Err(
            "The script metadata does not declare the package.".to_owned()
        ));
    };
    if !before.contains_key(from) {
        return Ok(Err(
            "The script metadata does not declare the package.".to_owned()
        ));
    }
    if before.contains_key(to) {
        return Ok(Err("The successor is already declared.".to_owned()));
    }
    let rows: std::collections::HashSet<usize> = script_block(source)
        .unwrap_or_default()
        .into_iter()
        .map(|line| line.index)
        .collect();
    let mut verified = Vec::new();
    for edit in project_candidates(source, from, to, vers)? {
        let prefix = slice_utf16(source, 0, edit.start);
        let row = prefix.matches('\n').count();
        if !rows.contains(&row) {
            continue;
        }
        let after = script_dependencies(&apply_edits(source, std::slice::from_ref(&edit)));
        let valid = after.is_some_and(|after| {
            after.contains_key(to) && !after.contains_key(from) && after.len() == before.len()
        });
        if valid {
            verified.push(edit);
        }
    }
    if verified.len() == 1 {
        Ok(Ok(verified))
    } else {
        Ok(Err(STYLE_REFUSAL.to_owned()))
    }
}
