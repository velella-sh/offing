//! Port of `src/session-report/contracts.ts`.

use serde::{Deserialize, Serialize};

/// Identifies the schema a session report conforms to (`schemas/session-report.v1.schema.json`).
pub const SESSION_REPORT_SCHEMA_VERSION: &str = "offing.session-report.v1";

/// One lifecycle rule the session's checks named.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionRule {
    pub rule_id: String,
    /// Distinct changes in which the rule was rejected.
    pub rejections: usize,
    /// `fixed` only when a later scan of the same session passed and named this rule.
    pub status: String,
    /// The project's memory now suggests this rule as an agent instruction.
    pub suggested: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionCoverage {
    pub events: usize,
    pub duplicates: usize,
    /// Changes that named no rule; they prove nothing about an earlier rejection.
    pub unattributed: usize,
    /// Records of this project that could not be read; they cannot be assigned to a session.
    pub malformed: usize,
}

/// Changes by outcome.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionChecks {
    pub passed: usize,
    pub rejected: usize,
    pub no_data: usize,
    pub unsupported: usize,
    pub error: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionCounts {
    pub preventions: usize,
    pub suggestions: usize,
    pub confirmed_fixes: usize,
    pub remaining: usize,
}

/// One session's outcomes. It holds no path, name, source text, transcript, or token count.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionReport {
    pub schema_version: String,
    /// A short digest of the session ID, so a shared report does not carry the host's identifier.
    pub session: String,
    /// `open` means no session end was recorded, so later changes may be missing.
    pub status: String,
    pub coverage: SessionCoverage,
    pub checks: SessionChecks,
    pub counts: SessionCounts,
    pub rules: Vec<SessionRule>,
    pub data_versions: Vec<String>,
}
