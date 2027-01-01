//! Port of `src/fleet-policy/reference.ts`.

use serde::{Deserialize, Serialize};

use crate::port::required::{CoreResult, JsError};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyReference {
    pub provider: String,
    pub repository: String,
    pub path: String,
    #[serde(rename = "ref")]
    pub ref_name: String,
    pub source: String,
}

fn config_error(message: String) -> JsError {
    JsError::new("ConfigError", message).with_code("invalid-config")
}

/// ```typescript
/// isPolicyCommit(value: string): boolean
/// ```
pub fn is_policy_commit(value: &str) -> bool {
    let bytes = value.as_bytes();
    (bytes.len() == 40 || bytes.len() == 64)
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte))
}

fn valid_segment(segment: &str) -> bool {
    if segment.is_empty() || segment == "." || segment == ".." {
        return false;
    }
    segment
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-'))
}

/// ```typescript
/// parsePolicyReference(source: string): PolicyReference | undefined
/// ```
pub fn parse_policy_reference(source: &str) -> CoreResult<Option<PolicyReference>> {
    let pattern = regex::Regex::new(r"^(github|gitlab):([^@]+)(?:@([^@]+))?$")
        .map_err(|error| JsError::error(error.to_string()))?;
    let Some(captures) = pattern.captures(source) else {
        if source.starts_with("github:") || source.starts_with("gitlab:") {
            return Err(config_error(format!(
                "Invalid remote policy reference {source}."
            )));
        }
        return Ok(None);
    };
    let provider = captures.get(1).map(|value| value.as_str()).unwrap_or("");
    let location = captures.get(2).map(|value| value.as_str()).unwrap_or("");
    let reference = captures
        .get(3)
        .map(|value| value.as_str())
        .unwrap_or("HEAD");
    let parts: Vec<&str> = location.split('/').collect();
    if parts.len() < 2
        || !parts.iter().all(|part| valid_segment(part))
        || !reference.split('/').all(valid_segment)
    {
        return Err(config_error(format!(
            "Invalid remote policy reference {source}."
        )));
    }
    let (repository, path) = if provider == "github" {
        let repository = format!("{}/{}", parts[0], parts[1]);
        let path = parts[2..].join("/");
        (
            repository,
            if path.is_empty() {
                ".offing-policy.json".into()
            } else {
                path
            },
        )
    } else {
        (parts.join("/"), ".offing-policy.json".into())
    };
    Ok(Some(PolicyReference {
        provider: provider.to_owned(),
        repository,
        path,
        ref_name: reference.to_owned(),
        source: source.to_owned(),
    }))
}
