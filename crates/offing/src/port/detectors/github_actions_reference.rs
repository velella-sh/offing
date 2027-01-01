//! Port of `src/detectors/github-actions-reference.ts`.

use std::collections::HashMap;
use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde::{Deserialize, Serialize};

pub static VERSION_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^v?(\d+)(?:\.\d+){0,2}$").expect("version regex"));
pub static SHA_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-fA-F0-9]{40}$").expect("sha regex"));

static COMMENT_VERSION: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(
        r"^#\s*(?:(v?\d+(?:\.\d+){0,2})(?![.\d])|(?:tag=|version:\s*)(v?\d+(?:\.\d+){0,2})(?![.\d]))",
    )
    .expect("comment version regex")
});
static CONFLICTING_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bv\d+(?:\.\d+){0,2}\b").expect("conflicting version regex"));

/// The version a trailing comment declares, or None when it is missing or ambiguous.
pub fn comment_version(comment: Option<&str>) -> Option<String> {
    let comment = comment?;
    if comment.is_empty() {
        return None;
    }
    let captures = COMMENT_VERSION.captures(comment).ok()??;
    let whole = captures.get(0)?;
    let version = captures
        .get(1)
        .or_else(|| captures.get(2))?
        .as_str()
        .to_owned();
    let rest = &comment[whole.end()..];
    if CONFLICTING_VERSION.is_match(rest) {
        None
    } else {
        Some(version)
    }
}

/// The same trailing comment with its declared version replaced.
pub fn with_comment_version(comment: &str, version: &str) -> String {
    let Ok(Some(captures)) = COMMENT_VERSION.captures(comment) else {
        return comment.to_owned();
    };
    let Some(whole) = captures.get(0) else {
        return comment.to_owned();
    };
    let Some(old) = captures.get(1).or_else(|| captures.get(2)) else {
        return comment.to_owned();
    };
    format!(
        "{}{}{}",
        &comment[..old.start()],
        version,
        &comment[whole.end()..]
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResolvedSource {
    Tag,
    Comment,
    Map,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedReference {
    pub version: String,
    pub source: ResolvedSource,
}

/// Resolves an action reference to the version it pins.
pub fn resolve_reference(
    ts_ref: &str,
    comment: Option<&str>,
    versions: Option<&HashMap<String, String>>,
) -> Option<ResolvedReference> {
    if SHA_PATTERN.is_match(ts_ref) {
        if let Some(version) = comment_version(comment) {
            return Some(ResolvedReference {
                version,
                source: ResolvedSource::Comment,
            });
        }
        if comment.is_some_and(|value| !value.is_empty()) {
            return None;
        }
        let mapped = versions?.get(&ts_ref.to_lowercase())?;
        return Some(ResolvedReference {
            version: mapped.clone(),
            source: ResolvedSource::Map,
        });
    }
    if VERSION_PATTERN.is_match(ts_ref) {
        return Some(ResolvedReference {
            version: ts_ref.to_owned(),
            source: ResolvedSource::Tag,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_replaces_comment_versions() {
        assert_eq!(comment_version(Some("# v4.1.1")).as_deref(), Some("v4.1.1"));
        assert_eq!(
            comment_version(Some("# tag=v4.1.1")).as_deref(),
            Some("v4.1.1")
        );
        assert_eq!(comment_version(Some("# v4..1")), None);
        assert_eq!(comment_version(Some("# v3 -> v4")), None);
        assert_eq!(
            with_comment_version("# v3.6.0 pinned", "v4.2.2"),
            "# v4.2.2 pinned"
        );
    }
}
