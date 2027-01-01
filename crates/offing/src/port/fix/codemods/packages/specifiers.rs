//! Port of `src/fix/codemods/packages/specifiers.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde_json::Value;
use velella_ebb::vers::Comparator;

use crate::port::detectors::npm::specifiers::import_specifiers_with;
use crate::port::detectors::package_support::MaskingBoundary;
use crate::port::fix::codemods::packages::ebb_error;
use crate::port::fix::codemods::packages::ranges::npm_range;
use crate::port::fix::codemods::shared::edits::{Edit, utf16_len};
use crate::port::required::CoreResult;
use crate::port::usage::masking::{MaskState, mask_code_line};
use crate::types::{Finding, SourceLanguage};

struct NativeMasking;

impl MaskingBoundary for NativeMasking {
    fn mask_code_line(
        &self,
        line: &str,
        language: SourceLanguage,
        state: &mut Value,
    ) -> CoreResult<String> {
        let mut typed = serde_json::from_value::<MaskState>(state.clone()).unwrap_or_default();
        let masked = mask_code_line(line, &language, &mut typed);
        *state = serde_json::to_value(typed).unwrap_or(Value::Null);
        Ok(masked)
    }
}

static TYPESCRIPT_PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\.[cm]?tsx?$").unwrap());
static RANGE_STYLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[~^][0-9]+(?:\.[0-9]+){0,2}$").unwrap());

/// An `npm:` specifier carries its own version, so the manifest planner rewrites it whole.
pub fn is_specifier_finding(finding: &Finding) -> bool {
    finding
        .usages
        .as_ref()
        .and_then(|usages| usages.first())
        .is_some_and(|usage| usage.symbol.starts_with("npm:"))
}

fn specifier_range(original: &str, vers: &str) -> CoreResult<Option<String>> {
    let range = velella_ebb::vers::parse_vers(vers).map_err(ebb_error)?;
    let floor = range.constraints.first();
    let others = range.constraints.len().saturating_sub(1);
    if RANGE_STYLE.is_match(original)
        && floor.is_some_and(|constraint| constraint.comparator == Comparator::GreaterOrEqual)
        && others == 0
    {
        let style = original.chars().next().unwrap_or('^');
        return Ok(Some(format!(
            "{style}{}",
            floor
                .map(|constraint| constraint.version.as_str())
                .unwrap_or("")
        )));
    }
    if original.starts_with(['<', '>']) {
        return Ok(None);
    }
    npm_range(original, vers)
}

/// Renames every `npm:from@range` in a script to the successor, keeping the version style of each one.
pub fn specifier_edit(
    source: &str,
    from: &str,
    to: &str,
    vers: &str,
    path: &str,
) -> CoreResult<Result<Vec<Edit>, String>> {
    let language = if TYPESCRIPT_PATH.is_match(path) {
        SourceLanguage::Typescript
    } else {
        SourceLanguage::Javascript
    };
    let found = import_specifiers_with(source, language, &NativeMasking)?;
    let matching: Vec<_> = found
        .literal
        .into_iter()
        .filter(|specifier| specifier.registry == "npm" && specifier.name == from)
        .collect();
    if matching.is_empty() {
        return Ok(Err(
            "The import specifier did not match the rename.".to_owned()
        ));
    }
    let mut edits = Vec::new();
    for specifier in matching {
        if !specifier.subpath.is_empty() {
            return Ok(Err(
                "The import is a subpath of the deprecated package, not the package itself."
                    .to_owned(),
            ));
        }
        let Some(next) = specifier_range(&specifier.range, vers)? else {
            return Ok(Err(
                "The successor version range cannot be represented in the existing npm version style."
                    .to_owned(),
            ));
        };
        let start = specifier.start as usize;
        edits.push(Edit::new(
            start,
            start + utf16_len(&specifier.text),
            format!("npm:{to}@{next}"),
        ));
    }
    Ok(Ok(edits))
}

#[allow(dead_code)]
fn unused_import(_: &FancyRegex) {}
