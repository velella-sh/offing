//! Port of `src/agent-memory/replay.ts`.

use crate::port::offing_error::PortResult;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::store::{StoreOptions, append_event};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayCounts {
    pub added: usize,
    pub duplicate: usize,
    pub disabled: usize,
    pub invalid: usize,
}

impl ReplayCounts {
    fn bump(&mut self, outcome: &str) {
        match outcome {
            "added" => self.added += 1,
            "duplicate" => self.duplicate += 1,
            "disabled" => self.disabled += 1,
            "invalid" => self.invalid += 1,
            _ => {}
        }
    }
}

/// Replays a recorded event stream into one project's store and counts what happened to each event.
pub fn replay_events(
    root: &str,
    events: &[Value],
    options: &StoreOptions,
) -> PortResult<ReplayCounts> {
    let mut counts = ReplayCounts::default();
    for event in events {
        let outcome = append_event(root, event, options)?;
        counts.bump(&outcome);
    }
    Ok(counts)
}
