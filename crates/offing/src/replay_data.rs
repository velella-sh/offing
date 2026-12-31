//! Ebb data for a build made explicitly for the v0.1.9 CLI recording.

use serde::Deserialize;
use serde_json::Value;
use std::{collections::HashMap, sync::Arc};
use velella_ebb::{
    data::loader::DataLoader,
    errors::{EbbError, EbbErrorCode},
};

const BASELINE: &str = "52da4272b3bb7ca75d0ce2c981af70c2c40c07d2";
pub const EBB_VERSION: &str = "0.3.4";

#[cfg(offing_replay_data)]
const EMBEDDED: Option<&[u8]> = Some(include_bytes!(concat!(env!("OUT_DIR"), "/ebb-replay.json")));
#[cfg(not(offing_replay_data))]
const EMBEDDED: Option<&[u8]> = None;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayDataInfo {
    pub source: String,
    pub version: String,
    pub reviewed_through: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    baseline: String,
    info: ReplayDataInfo,
    registry_owners: HashMap<String, Vec<String>>,
    files: HashMap<String, Value>,
}

pub struct ReplayData {
    pub info: ReplayDataInfo,
    registry_owners: HashMap<String, Vec<String>>,
    files: HashMap<String, Arc<Value>>,
}

impl DataLoader for ReplayData {
    fn read(&self, path: &str) -> Result<Arc<Value>, EbbError> {
        let resolved = if path.contains('/') {
            path.to_owned()
        } else {
            format!(
                "registry/{}",
                if path.ends_with(".json") {
                    path.to_owned()
                } else {
                    format!("{path}.json")
                }
            )
        };
        self.files.get(&resolved).cloned().ok_or_else(|| {
            EbbError::new(
                EbbErrorCode::DataUnavailable,
                format!("No baseline data at {path}"),
            )
        })
    }

    fn registry_owners(&self, identity: &str) -> Option<Vec<String>> {
        self.registry_owners.get(identity).cloned()
    }

    fn has_registry_owners(&self) -> bool {
        true
    }

    fn snapshot(&self) -> Option<(String, String, Option<String>)> {
        Some((self.info.source.clone(), self.info.version.clone(), None))
    }
}

/// Normal builds return `None`. Replay builds carry the baseline loader and metadata together.
pub fn embedded() -> Result<Option<ReplayData>, String> {
    let Some(bytes) = EMBEDDED else {
        return Ok(None);
    };
    let snapshot: Snapshot = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    if snapshot.baseline != BASELINE
        || snapshot.info.version != EBB_VERSION
        || snapshot.info.source != "bundled"
        || !snapshot.files.contains_key("registry/nodejs.json")
    {
        return Err("expected the bundled Ebb 0.3.4 data from the Offing v0.1.9 lockfile".into());
    }
    Ok(Some(ReplayData {
        info: snapshot.info,
        registry_owners: snapshot.registry_owners,
        files: snapshot
            .files
            .into_iter()
            .map(|(key, value)| (key, Arc::new(value)))
            .collect(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_data_matches_build_mode() {
        let data = embedded().expect("a replay build must contain valid baseline data");
        assert_eq!(data.is_some(), cfg!(offing_replay_data));
        if let Some(data) = data {
            assert_eq!(data.info.version, EBB_VERSION);
            assert_eq!(
                data.read("nodejs").unwrap()["schemaVersion"],
                "ebb.registry.v2"
            );
            assert!(data.read("registry/not-a-registry.json").is_err());
        }
    }
}
