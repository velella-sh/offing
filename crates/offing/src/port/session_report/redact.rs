//! Port of `src/session-report/redact.ts`.

use crate::port::agent_memory::events::digest;

pub fn session_label(session_id: &str) -> String {
    digest(&[session_id]).chars().take(12).collect()
}

/// Keeps a rule ID or data version only when it has the shape of a public one. Anything that could be a path, an
/// address, or a name becomes a digest, which still counts as its own value.
pub fn public_token(value: &str) -> String {
    let bytes = value.as_bytes();
    let valid_length = (1..=200).contains(&bytes.len());
    let valid_first = bytes
        .first()
        .is_some_and(|byte| byte.is_ascii_alphanumeric());
    let valid_rest = bytes
        .iter()
        .skip(1)
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'+' | b'-'));
    if valid_length && valid_first && valid_rest {
        value.to_owned()
    } else {
        format!("redacted-{}", session_label(value))
    }
}
