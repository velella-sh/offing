//! Port of `src/detectors/ci-images/reference.ts`.

use serde::{Deserialize, Serialize};

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CiReference {
    pub value: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CiUnclassifiedReference {
    pub value: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CiParseResult {
    pub declarations: Vec<CiReference>,
    pub unclassified: Vec<CiUnclassifiedReference>,
}

impl CiParseResult {
    pub fn empty() -> Self {
        Self {
            declarations: Vec::new(),
            unclassified: Vec::new(),
        }
    }
}

pub fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Sort references into the judgeable ones and the ones no version can be read from, in line order.
pub fn classify_references(references: &[CiReference]) -> CiParseResult {
    let mut result = CiParseResult::empty();
    let mut ordered: Vec<&CiReference> = references.iter().collect();
    ordered.sort_by_key(|reference| reference.line);
    for reference in ordered {
        let value = reference.image.as_deref().unwrap_or(&reference.value);
        if utf16_len(value) > MAXIMUM_LINE_LENGTH {
            continue;
        }
        if value.contains('$') || value.contains("<<") {
            result.unclassified.push(CiUnclassifiedReference {
                value: reference.value.clone(),
                line: reference.line,
                image: reference.image.clone(),
                reason: "dynamic".to_owned(),
            });
        } else if value == "latest" || value.ends_with("-latest") || value.ends_with(":latest") {
            result.unclassified.push(CiUnclassifiedReference {
                value: reference.value.clone(),
                line: reference.line,
                image: reference.image.clone(),
                reason: "floating".to_owned(),
            });
        } else {
            result.declarations.push(reference.clone());
        }
    }
    result
}
