//! Port of `src/detectors/container/parse-image.ts`.

use crate::port::required::CoreResult;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

static DIGEST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^sha256:[0-9a-f]{64}$").expect("valid digest regex"));
static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_][A-Za-z0-9_.-]{0,127}$").expect("valid tag regex"));
static REPOSITORY_PART: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[a-z0-9]+(?:(?:[._]|__|-+)[a-z0-9]+)*$").expect("valid repository regex")
});

struct DigestSplit {
    rest: String,
    digest: Option<String>,
}

struct TagSplit {
    rest: String,
    tag: Option<String>,
}

/// ```typescript
/// isInterpolated(value: string): boolean
/// ```
pub fn is_interpolated(value: &str) -> CoreResult<bool> {
    Ok(value.contains('$'))
}

fn split_digest_value(value: &str) -> Option<DigestSplit> {
    let Some(at) = value.find('@') else {
        return Some(DigestSplit {
            rest: value.to_owned(),
            digest: None,
        });
    };
    let digest = &value[at + 1..];
    if !DIGEST.is_match(digest) {
        return None;
    }
    Some(DigestSplit {
        rest: value[..at].to_owned(),
        digest: Some(digest.to_owned()),
    })
}

/// ```typescript
/// splitDigest(value: string): { rest: string; digest?: string } | undefined
/// ```
pub fn split_digest(value: &str) -> CoreResult<Option<Value>> {
    let Some(split) = split_digest_value(value) else {
        return Ok(None);
    };
    let mut map = Map::new();
    map.insert("rest".to_owned(), Value::String(split.rest));
    if let Some(digest) = split.digest {
        map.insert("digest".to_owned(), Value::String(digest));
    }
    Ok(Some(Value::Object(map)))
}

fn split_tag_value(value: &str) -> Option<TagSplit> {
    let Some(colon) = value.rfind(':') else {
        return Some(TagSplit {
            rest: value.to_owned(),
            tag: None,
        });
    };
    if let Some(slash) = value.rfind('/')
        && colon <= slash
    {
        return Some(TagSplit {
            rest: value.to_owned(),
            tag: None,
        });
    }
    let tag = &value[colon + 1..];
    if !TAG.is_match(tag) {
        return None;
    }
    Some(TagSplit {
        rest: value[..colon].to_owned(),
        tag: Some(tag.to_owned()),
    })
}

/// ```typescript
/// splitTag(value: string): { rest: string; tag?: string } | undefined
/// ```
pub fn split_tag(value: &str) -> CoreResult<Option<Value>> {
    let Some(split) = split_tag_value(value) else {
        return Ok(None);
    };
    let mut map = Map::new();
    map.insert("rest".to_owned(), Value::String(split.rest));
    if let Some(tag) = split.tag {
        map.insert("tag".to_owned(), Value::String(tag));
    }
    Ok(Some(Value::Object(map)))
}

fn split_repository_value(reference: &str) -> Option<(String, Vec<String>)> {
    let mut parts: Vec<String> = reference.split('/').map(str::to_owned).collect();
    let mut registry = "docker.io".to_owned();
    let first = parts.first().cloned().unwrap_or_default();
    if parts.len() > 1 && (first.contains('.') || first.contains(':') || first == "localhost") {
        registry = first.to_lowercase();
        parts.remove(0);
    }
    if registry == "index.docker.io" || registry == "registry-1.docker.io" {
        registry = "docker.io".to_owned();
    }
    if parts.is_empty() || !parts.iter().all(|part| REPOSITORY_PART.is_match(part)) {
        return None;
    }
    if registry == "docker.io" && parts.len() == 1 {
        parts.insert(0, "library".to_owned());
    }
    Some((registry, parts))
}

/// ```typescript
/// splitRepository(reference: string): { registry: string; parts: string[] } | undefined
/// ```
pub fn split_repository(reference: &str) -> CoreResult<Option<Value>> {
    let Some((registry, parts)) = split_repository_value(reference) else {
        return Ok(None);
    };
    Ok(Some(json!({
        "registry": registry,
        "parts": parts,
    })))
}

/// ```typescript
/// parseImageReference(value: string): ImageReference | undefined
/// ```
pub fn parse_image_reference(value: &str) -> CoreResult<Option<Value>> {
    if value.is_empty() || value.encode_utf16().count() > 512 || is_interpolated(value)? {
        return Ok(None);
    }
    let Some(digest_split) = split_digest_value(value) else {
        return Ok(None);
    };
    let Some(tag_split) = split_tag_value(&digest_split.rest) else {
        return Ok(None);
    };
    if tag_split.rest.is_empty() {
        return Ok(None);
    }
    let Some((registry, parts)) = split_repository_value(&tag_split.rest) else {
        return Ok(None);
    };
    let mut map = Map::new();
    map.insert("registry".to_owned(), Value::String(registry));
    map.insert("repository".to_owned(), Value::String(parts.join("/")));
    if let Some(tag) = tag_split.tag {
        map.insert("tag".to_owned(), Value::String(tag));
    }
    if let Some(digest) = digest_split.digest {
        map.insert("digest".to_owned(), Value::String(digest));
    }
    Ok(Some(Value::Object(map)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_image_references() {
        let digest = format!("sha256:{}", "a".repeat(64));
        assert_eq!(
            parse_image_reference("node").unwrap(),
            Some(json!({"registry": "docker.io", "repository": "library/node"}))
        );
        assert_eq!(
            parse_image_reference("docker.io/library/node:16").unwrap(),
            Some(json!({"registry": "docker.io", "repository": "library/node", "tag": "16"}))
        );
        assert_eq!(
            parse_image_reference(&format!("ghcr.io/org/app:1.2@{digest}")).unwrap(),
            Some(
                json!({"registry": "ghcr.io", "repository": "org/app", "tag": "1.2", "digest": digest})
            )
        );
        assert_eq!(
            parse_image_reference("localhost:5000/app:2").unwrap(),
            Some(json!({"registry": "localhost:5000", "repository": "app", "tag": "2"}))
        );
        for bad in [
            "",
            "RUN",
            "node:",
            "node@sha256:abc",
            "node:${V}",
            "a//b",
            "-x",
        ] {
            assert_eq!(parse_image_reference(bad).unwrap(), None, "{bad}");
        }
    }

    #[test]
    fn normalizes_docker_hub_aliases() {
        assert_eq!(
            parse_image_reference("index.docker.io/node").unwrap(),
            Some(json!({"registry": "docker.io", "repository": "library/node"}))
        );
        assert_eq!(
            parse_image_reference("registry-1.docker.io/org/app").unwrap(),
            Some(json!({"registry": "docker.io", "repository": "org/app"}))
        );
    }

    #[test]
    fn splits_digest_and_tag_parts() {
        assert_eq!(
            split_digest("node:16").unwrap(),
            Some(json!({"rest": "node:16"}))
        );
        let digest = format!("sha256:{}", "a".repeat(64));
        assert_eq!(
            split_digest(&format!("node@{digest}")).unwrap(),
            Some(json!({"rest": "node", "digest": digest}))
        );
        assert_eq!(split_digest("node@sha256:abc").unwrap(), None);
        assert_eq!(
            split_tag("registry:5000/app").unwrap(),
            Some(json!({"rest": "registry:5000/app"}))
        );
        assert_eq!(
            split_tag("node:16").unwrap(),
            Some(json!({"rest": "node", "tag": "16"}))
        );
    }
}
