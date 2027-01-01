//! Port of `src/agent-hooks/index.ts`.

use crate::port::agent_hooks::types::{HookEdit, HookResponse};
use crate::port::collation::locale_compare;
use crate::types::Finding;
use std::collections::HashSet;

/// Keeps the findings located in the files the agent just changed, in a stable order.
pub fn findings_for_edit(findings: &[Finding], edit: &HookEdit) -> Vec<Finding> {
    let files: HashSet<&str> = edit.files.iter().map(String::as_str).collect();
    let mut matched: Vec<Finding> = findings
        .iter()
        .filter(|finding| files.contains(finding.location.path.as_str()))
        .cloned()
        .collect();
    matched.sort_by(|left, right| {
        locale_compare(&left.location.path, &right.location.path)
            .then_with(|| {
                left.location
                    .line
                    .unwrap_or(0.0)
                    .partial_cmp(&right.location.line.unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| locale_compare(&left.id, &right.id))
    });
    matched
}

/// A hook must never break the agent's session: any internal error becomes a silent, successful response.
pub const FAIL_OPEN: HookResponse = HookResponse {
    stdout: String::new(),
    stderr: String::new(),
    exit_code: 0,
};

pub fn fail_open() -> HookResponse {
    FAIL_OPEN
}
