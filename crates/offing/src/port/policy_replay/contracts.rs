//! Port of `src/policy-replay/contracts.ts`.
//!
//! TypeScript only exports types from that module. Rust needs concrete values for JSON
//! round-trips, so the same shapes live here as serializable contracts.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::types::Severity;

fn serialize_js_number<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    velella_ebb::validate::js::number(*value).serialize(serializer)
}

fn serialize_js_number_option<S: Serializer>(
    value: &Option<f64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(value) => serialize_js_number(value, serializer),
        None => serializer.serialize_none(),
    }
}

fn deserialize_js_number_option<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<f64>, D::Error> {
    Option::<f64>::deserialize(deserializer)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReplayProvider {
    Github,
    Gitlab,
}

impl ReplayProvider {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Github => "github",
            Self::Gitlab => "gitlab",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "github" => Some(Self::Github),
            "gitlab" => Some(Self::Gitlab),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ReplaySelection {
    Local {
        tip: String,
        last: u64,
    },
    Remote {
        provider: ReplayProvider,
        repository: String,
        last: u64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayRevisions {
    pub base: String,
    pub head: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ReplayUnit {
    Commit { head: String },
    PullRequest { number: u64 },
    MergeRequest { number: u64 },
}

impl ReplayUnit {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Commit { .. } => "commit",
            Self::PullRequest { .. } => "pull-request",
            Self::MergeRequest { .. } => "merge-request",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReplaySampleState {
    Ready,
    Unknown,
    Excluded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReplaySampleReason {
    RootCommit,
    MissingHistory,
    MissingBase,
    MissingHead,
    DuplicateRequest,
}

impl ReplaySampleReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RootCommit => "root-commit",
            Self::MissingHistory => "missing-history",
            Self::MissingBase => "missing-base",
            Self::MissingHead => "missing-head",
            Self::DuplicateRequest => "duplicate-request",
        }
    }
}

/// One replay sample. The optional fields keep the same property order as the
/// TypeScript union: ready samples carry revisions; unknown and excluded ones carry a reason.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplaySample {
    pub id: String,
    pub unit: ReplayUnit,
    pub state: ReplaySampleState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<ReplaySampleReason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revisions: Option<ReplayRevisions>,
}

impl ReplaySample {
    pub fn ready(id: impl Into<String>, unit: ReplayUnit, revisions: ReplayRevisions) -> Self {
        Self {
            id: id.into(),
            unit,
            state: ReplaySampleState::Ready,
            reason: None,
            revisions: Some(revisions),
        }
    }

    pub fn unknown(id: impl Into<String>, unit: ReplayUnit, reason: ReplaySampleReason) -> Self {
        Self {
            id: id.into(),
            unit,
            state: ReplaySampleState::Unknown,
            reason: Some(reason),
            revisions: None,
        }
    }

    pub fn excluded(id: impl Into<String>, unit: ReplayUnit, reason: ReplaySampleReason) -> Self {
        Self {
            id: id.into(),
            unit,
            state: ReplaySampleState::Excluded,
            reason: Some(reason),
            revisions: None,
        }
    }

    pub fn is_ready(&self) -> bool {
        self.state == ReplaySampleState::Ready && self.revisions.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReplayPolicyMode {
    Observe,
    Enforce,
    Protect,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayPolicy {
    pub id: String,
    pub mode: ReplayPolicyMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<Severity>,
}

impl ReplayPolicy {
    pub fn mode_str(&self) -> &'static str {
        match self.mode {
            ReplayPolicyMode::Observe => "observe",
            ReplayPolicyMode::Enforce => "enforce",
            ReplayPolicyMode::Protect => "protect",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayProvenance {
    pub evaluated_at: String,
    pub engine_version: String,
    pub ebb_data_version: String,
    pub scan_config_digest: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline_digest: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_digest: Option<String>,
    pub selection: ReplaySelection,
}

impl ReplayProvenance {
    /// Reads provenance from a JSON value, preserving omitted optional digests.
    pub fn from_value(value: &Value) -> Option<Self> {
        serde_json::from_value(value.clone()).ok()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayPolicyCount {
    pub policy: ReplayPolicy,
    pub blocked: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayCounts {
    pub evaluated: u64,
    pub unknown: u64,
    pub excluded: u64,
    pub no_data: u64,
    pub unsupported: u64,
    pub errors: u64,
    pub pending: u64,
    pub policies: Vec<ReplayPolicyCount>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayRunner {
    pub platform: String,
    pub arch: String,
    pub node: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayTiming {
    pub scanned: u64,
    pub cache_hits: u64,
    #[serde(
        serialize_with = "serialize_js_number_option",
        deserialize_with = "deserialize_js_number_option"
    )]
    pub median_ms: Option<f64>,
    #[serde(
        serialize_with = "serialize_js_number_option",
        deserialize_with = "deserialize_js_number_option"
    )]
    pub p95_ms: Option<f64>,
    pub runner: ReplayRunner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReplayStopReason {
    Complete,
    TimeBudget,
}

impl ReplayStopReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::TimeBudget => "time-budget",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayBenchmark {
    pub provenance: ReplayProvenance,
    pub counts: ReplayCounts,
    pub timing: ReplayTiming,
    pub stop_reason: ReplayStopReason,
}

/// The proposal owns its artifact format and can omit evidence when no replay was supplied.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayProposalEvidence {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replay_benchmark: Option<ReplayBenchmark>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn samples_keep_their_union_shape_in_json() {
        let ready = ReplaySample::ready(
            "b",
            ReplayUnit::Commit { head: "b".into() },
            ReplayRevisions {
                base: "a".into(),
                head: "b".into(),
            },
        );
        assert_eq!(
            serde_json::to_value(&ready).unwrap(),
            json!({
                "id": "b",
                "unit": {"kind": "commit", "head": "b"},
                "state": "ready",
                "revisions": {"base": "a", "head": "b"}
            })
        );
        let unknown = ReplaySample::unknown(
            "b",
            ReplayUnit::PullRequest { number: 3 },
            ReplaySampleReason::MissingBase,
        );
        assert_eq!(
            serde_json::to_value(&unknown).unwrap(),
            json!({
                "id": "b",
                "unit": {"kind": "pull-request", "number": 3},
                "state": "unknown",
                "reason": "missing-base"
            })
        );
        let excluded = ReplaySample::excluded(
            "r",
            ReplayUnit::MergeRequest { number: 7 },
            ReplaySampleReason::DuplicateRequest,
        );
        assert_eq!(
            serde_json::to_value(&excluded).unwrap(),
            json!({
                "id": "r",
                "unit": {"kind": "merge-request", "number": 7},
                "state": "excluded",
                "reason": "duplicate-request"
            })
        );
    }

    #[test]
    fn proposal_evidence_omits_and_round_trips_benchmark() {
        let empty = ReplayProposalEvidence::default();
        assert_eq!(serde_json::to_value(&empty).unwrap(), json!({}));

        let benchmark = ReplayBenchmark {
            provenance: ReplayProvenance {
                evaluated_at: "2026-12-28T00:00:00Z".into(),
                engine_version: "0.1.9".into(),
                ebb_data_version: "ebb".into(),
                scan_config_digest: "cfg".into(),
                baseline_digest: None,
                policy_digest: None,
                selection: ReplaySelection::Local {
                    tip: "b".into(),
                    last: 5,
                },
            },
            counts: ReplayCounts {
                evaluated: 1,
                unknown: 0,
                excluded: 0,
                no_data: 0,
                unsupported: 0,
                errors: 0,
                pending: 0,
                policies: vec![ReplayPolicyCount {
                    policy: ReplayPolicy {
                        id: "observe".into(),
                        mode: ReplayPolicyMode::Observe,
                        threshold: None,
                    },
                    blocked: 0,
                }],
            },
            timing: ReplayTiming {
                scanned: 1,
                cache_hits: 0,
                median_ms: Some(12.5),
                p95_ms: None,
                runner: ReplayRunner {
                    platform: "linux".into(),
                    arch: "x64".into(),
                    node: "v24".into(),
                },
            },
            stop_reason: ReplayStopReason::Complete,
        };
        let value = serde_json::to_value(ReplayProposalEvidence {
            replay_benchmark: Some(benchmark),
        })
        .unwrap();
        assert_eq!(value["replayBenchmark"]["timing"]["medianMs"], json!(12.5));
        assert_eq!(value["replayBenchmark"]["timing"]["p95Ms"], Value::Null);
        assert_eq!(value["replayBenchmark"]["stopReason"], json!("complete"));
        assert_eq!(
            value["replayBenchmark"]["provenance"]["selection"]["kind"],
            json!("local")
        );
    }
}
