//! Port of `src/fix/codemods/shared/python-classifiers.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde_json::Value;

use crate::port::detectors::python::classifiers::{
    parsed_classifier_lists, python_classifier_version,
};
use crate::port::detectors::special_support::js_space_pattern;
use crate::port::fix::codemods::shared::edits::{Edit, apply_edits, slice_utf16, utf16_len};
use crate::port::required::js_trim;
use crate::types::Finding;

static SUMMARY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Trove classifier ([0-9]+\.[0-9]+) includes Python ").unwrap());
static COMMENT: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"^[ \t]*,?[ \t]+(?=#)").unwrap());
static BLANK_SUFFIX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^{}*,?{}*$",
        js_space_pattern(r"\s"),
        js_space_pattern(r"\s")
    ))
    .unwrap()
});

#[derive(Clone, Debug)]
struct ClassifierEntry {
    text: String,
    start: usize,
    end: usize,
    comma: Option<usize>,
    line: f64,
}

fn entries_from_value(value: &Value) -> Vec<ClassifierEntry> {
    value
        .get("entries")
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .filter_map(|entry| {
                    Some(ClassifierEntry {
                        text: entry.get("text")?.as_str()?.to_owned(),
                        start: entry.get("start")?.as_u64()? as usize,
                        end: entry.get("end")?.as_u64()? as usize,
                        comma: entry
                            .get("comma")
                            .and_then(Value::as_u64)
                            .map(|v| v as usize),
                        line: entry.get("line")?.as_f64()?,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn all_entries(text: &str) -> Vec<ClassifierEntry> {
    parsed_classifier_lists(text)
        .iter()
        .flat_map(entries_from_value)
        .collect()
}

pub fn is_classifier_finding(finding: &Finding) -> bool {
    SUMMARY.is_match(&finding.summary)
}

fn last_index_of_newline(text: &str, before: usize) -> Option<usize> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let limit = before.saturating_sub(1).min(units.len());
    let mut index = limit;
    loop {
        if units.get(index) == Some(&(b'\n' as u16)) {
            return Some(index);
        }
        if index == 0 {
            return None;
        }
        index -= 1;
    }
}

fn index_of_newline(text: &str, from: usize) -> Option<usize> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let start = from.min(units.len());
    units[start..]
        .iter()
        .position(|unit| *unit == b'\n' as u16)
        .map(|index| start + index)
}

fn remove_classifier(text: &str, entry: &ClassifierEntry) -> Vec<Edit> {
    let start_of_line = last_index_of_newline(text, entry.start).map_or(0, |index| index + 1);
    let end_index = index_of_newline(text, entry.end);
    let suffix = match end_index {
        Some(index) => slice_utf16(text, entry.end, index),
        None => slice_utf16(text, entry.end, utf16_len(text).saturating_sub(1)),
    };
    if js_trim(&slice_utf16(text, start_of_line, entry.start)).is_empty() {
        if BLANK_SUFFIX.is_match(&suffix) {
            return vec![Edit::new(
                start_of_line,
                end_index.map_or(0, |index| index + 1),
                "",
            )];
        }
        if let Ok(Some(comment)) = COMMENT.find(&suffix) {
            return vec![Edit::new(
                entry.start,
                entry.end + utf16_len(comment.as_str()),
                "",
            )];
        }
    }
    let mut edits = vec![Edit::new(entry.start, entry.end, "")];
    if let Some(comma) = entry.comma {
        edits.push(Edit::new(comma, comma + 1, ""));
    }
    edits
}

/// Removes selected Trove classifier entries, refusing when the edit would change other classifiers.
pub fn rewrite_python_classifiers(
    text: &str,
    findings: &[Finding],
    refuse: &mut dyn FnMut(&Finding, &str),
) -> String {
    if findings.is_empty() {
        return text.to_owned();
    }
    let entries = all_entries(text);
    let mut selected: HashSet<usize> = HashSet::new();
    let mut selected_order: Vec<usize> = Vec::new();
    for finding in findings {
        let version = SUMMARY
            .captures(&finding.summary)
            .and_then(|captured| captured.get(1))
            .map(|m| m.as_str());
        let candidates: Vec<usize> = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                Some(entry.line) == finding.location.line
                    && python_classifier_version(&entry.text).as_deref() == version
            })
            .map(|(index, _)| index)
            .collect();
        if candidates.is_empty() {
            refuse(
                finding,
                "The Trove classifier is not an unambiguous literal list entry.",
            );
        }
        for candidate in candidates {
            if selected.insert(candidate) {
                selected_order.push(candidate);
            }
        }
    }
    let edits: Vec<Edit> = selected_order
        .iter()
        .flat_map(|index| remove_classifier(text, &entries[*index]))
        .collect();
    let updated = apply_edits(text, &edits);
    let retained: Vec<&str> = entries
        .iter()
        .enumerate()
        .filter(|(index, _)| !selected.contains(index))
        .map(|(_, entry)| entry.text.as_str())
        .collect();
    let actual: Vec<String> = all_entries(&updated)
        .into_iter()
        .map(|entry| entry.text)
        .collect();
    if actual.len() == retained.len()
        && actual
            .iter()
            .zip(retained.iter())
            .all(|(value, expected)| value == expected)
    {
        return updated;
    }
    for finding in findings {
        refuse(finding, "The edit would change other Trove classifiers.");
    }
    text.to_owned()
}
