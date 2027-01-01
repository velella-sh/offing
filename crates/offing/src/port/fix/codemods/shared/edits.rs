//! Port of `src/fix/codemods/shared/edits.ts`.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use serde::{Deserialize, Serialize};

use crate::port::agent_instructions::render_diff;
use crate::types::FilePatch;

/// One replacement of a source range, by UTF-16 character offsets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub replacement: String,
}

impl Edit {
    pub fn new(start: usize, end: usize, replacement: impl Into<String>) -> Self {
        Self {
            start,
            end,
            replacement: replacement.into(),
        }
    }
}

/// A patch together with the fixer that produced it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixerPatch {
    pub path: String,
    pub diff: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<String>>,
    pub fixer: String,
}

impl FixerPatch {
    pub fn patch(&self) -> FilePatch {
        FilePatch {
            path: self.path.clone(),
            diff: self.diff.clone(),
            warnings: self.warnings.clone(),
        }
    }
}

/// JavaScript string length in UTF-16 code units.
pub fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// JavaScript's `String.prototype.slice` over UTF-16 code units.
pub fn slice_utf16(text: &str, start: usize, end: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let start = start.min(units.len());
    let end = end.min(units.len());
    if start >= end {
        return String::new();
    }
    String::from_utf16_lossy(&units[start..end])
}

/// JavaScript's `text.slice(0, -1)`.
pub fn drop_last_unit(text: &str) -> String {
    let mut units: Vec<u16> = text.encode_utf16().collect();
    units.pop();
    String::from_utf16_lossy(&units)
}

/// The byte offset of a UTF-16 code-unit offset, when it lies on a character boundary.
pub fn byte_offset(text: &str, utf16: usize) -> Option<usize> {
    let mut units = 0usize;
    for (byte, character) in text.char_indices() {
        if units == utf16 {
            return Some(byte);
        }
        units += character.len_utf16();
        if units > utf16 {
            return None;
        }
    }
    (units == utf16).then_some(text.len())
}

/// The UTF-16 offset of a byte offset, clamped to a character boundary.
pub fn utf16_offset(text: &str, byte: usize) -> usize {
    let end = byte.min(text.len());
    let mut offset = 0usize;
    for (index, character) in text.char_indices() {
        if index >= end {
            break;
        }
        offset += character.len_utf16();
    }
    offset
}

/// Applies edits from the end of the file backwards so earlier offsets stay valid; same-start edits apply shortest first.
pub fn apply_edits(source: &str, edits: &[Edit]) -> String {
    let mut sorted: Vec<&Edit> = edits.iter().collect();
    sorted.sort_by(|left, right| right.start.cmp(&left.start).then(left.end.cmp(&right.end)));
    let mut units: Vec<u16> = source.encode_utf16().collect();
    for edit in sorted {
        let start = edit.start.min(units.len());
        let end = edit.end.min(units.len());
        let replacement: Vec<u16> = edit.replacement.encode_utf16().collect();
        if end >= start {
            units.splice(start..end, replacement);
        } else {
            let tail = units[end..].to_vec();
            units.truncate(start);
            units.extend(replacement);
            units.extend(tail);
        }
    }
    String::from_utf16_lossy(&units)
}

/// The patch that turns `before` into `after`, or `None` when the text is unchanged.
pub fn diff_for(path: &str, before: &str, after: &str) -> Option<FilePatch> {
    if after == before {
        return None;
    }
    // renderDiff treats the text after the last newline as a line; dropping the newline keeps git apply from seeing a phantom one.
    Some(FilePatch {
        path: path.to_owned(),
        diff: render_diff(path, &drop_last_unit(before), &drop_last_unit(after)),
        warnings: None,
    })
}

#[derive(Clone, Debug)]
struct PatchSource {
    before: String,
    edits: Vec<Edit>,
    combine: bool,
}

static SOURCES: LazyLock<Mutex<HashMap<(String, String), PatchSource>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn source_key(path: &str, diff: &str) -> (String, String) {
    (path.to_owned(), diff.to_owned())
}

/// The patch for a file whose edits changed it, with its exact edited spans available to the planner.
pub fn patch_for(path: &str, before: &str, edits: &[Edit], combine: bool) -> Option<FilePatch> {
    let patch = if edits.is_empty() {
        None
    } else {
        diff_for(path, before, &apply_edits(before, edits))
    };
    if let Some(patch) = &patch {
        remember_patch_edits(patch, before, edits, combine);
    }
    patch
}

/// Stores the exact spans behind a patch object; Rust values have no WeakMap identity, so the path and diff key it.
pub fn remember_patch_edits(patch: &FilePatch, before: &str, edits: &[Edit], combine: bool) {
    SOURCES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(
            source_key(&patch.path, &patch.diff),
            PatchSource {
                before: before.to_owned(),
                edits: edits.to_vec(),
                combine,
            },
        );
}

pub fn label_patch(patch: &FilePatch, fixer: &str) -> FixerPatch {
    let labeled = FixerPatch {
        path: patch.path.clone(),
        diff: patch.diff.clone(),
        warnings: patch.warnings.clone(),
        fixer: fixer.to_owned(),
    };
    let source = SOURCES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&source_key(&patch.path, &patch.diff))
        .cloned();
    if let Some(source) = source {
        SOURCES
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(source_key(&labeled.path, &labeled.diff), source);
    }
    labeled
}

fn combine_group(path: &str, group: &[FixerPatch]) -> Vec<FixerPatch> {
    let sources: Vec<Option<PatchSource>> = group
        .iter()
        .map(|patch| {
            SOURCES
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .get(&source_key(&patch.path, &patch.diff))
                .cloned()
        })
        .collect();
    if sources.iter().any(Option::is_none) || group.len() < 2 {
        return group.to_vec();
    }
    let source: Vec<PatchSource> = sources.into_iter().flatten().collect();
    let first = &source[0];
    let fixer = &group[0].fixer;
    if source.iter().any(|item| item.before != first.before)
        || !source.iter().any(|item| item.combine)
    {
        return group.to_vec();
    }
    let mut changes: Vec<&Edit> = source.iter().flat_map(|item| item.edits.iter()).collect();
    changes.sort_by(|left, right| left.start.cmp(&right.start).then(left.end.cmp(&right.end)));
    let units: Vec<u16> = first.before.encode_utf16().collect();
    let mut after: Vec<u16> = Vec::new();
    let mut cursor = 0usize;
    for edit in changes {
        if cursor > edit.start {
            return group.to_vec();
        }
        let start = edit.start.min(units.len());
        let end = edit.end.min(units.len());
        let cursor_end = cursor.min(units.len());
        if start >= cursor_end {
            after.extend(&units[cursor_end..start]);
        }
        after.extend(edit.replacement.encode_utf16());
        cursor = end;
    }
    let cursor = cursor.min(units.len());
    after.extend(&units[cursor..]);
    let after = String::from_utf16_lossy(&after);
    let Some(patch) = diff_for(path, &first.before, &after) else {
        return group.to_vec();
    };
    let warnings: Vec<String> = group
        .iter()
        .flat_map(|item| item.warnings.clone().unwrap_or_default())
        .collect();
    vec![FixerPatch {
        path: patch.path,
        diff: patch.diff,
        warnings: (!warnings.is_empty()).then_some(warnings),
        fixer: fixer.clone(),
    }]
}

/// Coalesce the marked migrations on a shared file before their unified-diff context can overlap.
pub fn compose_patches(patches: &[FixerPatch]) -> Vec<FixerPatch> {
    let mut order: Vec<String> = Vec::new();
    let mut groups: HashMap<String, Vec<FixerPatch>> = HashMap::new();
    for patch in patches {
        if !groups.contains_key(&patch.path) {
            order.push(patch.path.clone());
        }
        groups
            .entry(patch.path.clone())
            .or_default()
            .push(patch.clone());
    }
    order
        .into_iter()
        .flat_map(|path| {
            let group = groups.remove(&path).unwrap_or_default();
            combine_group(&path, &group)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn edits_apply_back_to_front_and_preserve_utf16_offsets() {
        let source = "a😀b\nc";
        let edits = vec![
            Edit::new(1, 3, "X"),
            Edit::new(0, 1, "Z"),
            Edit::new(5, 6, "Y"),
        ];
        assert_eq!(utf16_len(source), 6);
        assert_eq!(apply_edits(source, &edits), "ZXb\nY");
        assert_eq!(byte_offset("a😀b", 1), Some(1));
        assert_eq!(byte_offset("a😀b", 2), None);
        assert_eq!(slice_utf16(source, 0, 3), "a😀");
    }

    #[test]
    fn patch_diff_strips_only_the_final_newline() {
        let patch = diff_for("a.py", "one\n", "two\n").unwrap();
        assert_eq!(patch.path, "a.py");
        assert_eq!(
            patch.diff,
            "--- a/a.py\n+++ b/a.py\n@@ -1,1 +1,1 @@\n-one\n+two"
        );
        assert!(diff_for("a.py", "same\n", "same\n").is_none());
    }

    #[test]
    fn compose_merges_same_file_edits_and_keeps_warnings() {
        let before = "a\nb\nc\n";
        let first = patch_for("f", before, &[Edit::new(0, 1, "A")], true).unwrap();
        let second = patch_for("f", before, &[Edit::new(2, 3, "B")], true).unwrap();
        let patches = vec![
            FixerPatch {
                fixer: "one".into(),
                warnings: Some(vec!["w1".into()]),
                ..label_patch(&first, "one")
            },
            FixerPatch {
                fixer: "two".into(),
                warnings: Some(vec!["w2".into()]),
                ..label_patch(&second, "two")
            },
        ];
        let composed = compose_patches(&patches);
        assert_eq!(composed.len(), 1);
        assert_eq!(composed[0].fixer, "one");
        assert_eq!(composed[0].warnings, Some(vec!["w1".into(), "w2".into()]));
        assert_eq!(
            composed[0].diff,
            "--- a/f\n+++ b/f\n@@ -1,3 +1,3 @@\n-a\n-b\n+A\n+B\n c"
        );
        let _ = json!({});
    }
}
