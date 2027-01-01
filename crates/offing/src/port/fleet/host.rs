//! Port of `src/fleet/host.ts`.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FleetRepository {
    pub name: String,
    pub default_branch: Option<String>,
    pub archived: bool,
    pub fork: bool,
    pub disabled: bool,
    pub topics: Vec<String>,
}

#[derive(Clone)]
pub struct FleetSelection {
    pub patterns: Vec<String>,
    includes: Arc<dyn Fn(&str) -> bool + Send + Sync>,
}

impl std::fmt::Debug for FleetSelection {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FleetSelection")
            .field("patterns", &self.patterns)
            .finish()
    }
}

impl FleetSelection {
    pub fn new(
        patterns: Vec<String>,
        includes: impl Fn(&str) -> bool + Send + Sync + 'static,
    ) -> Self {
        Self {
            patterns,
            includes: Arc::new(includes),
        }
    }

    pub fn includes(&self, path: &str) -> bool {
        (self.includes)(path)
    }
}

pub trait FleetHost: Send + Sync {
    fn origin(&self) -> &str;
    fn list_repositories(&self, namespace: &str) -> Result<Vec<FleetRepository>, FleetHostError>;
    fn read_repository(&self, _name: &str) -> Option<Result<FleetRepository, FleetHostError>> {
        None
    }
    fn read_default_branch_head(
        &self,
        repository: &FleetRepository,
    ) -> Result<String, FleetHostError>;
    fn resolve_workflow_ref(
        &self,
        _repository: &str,
        _reference: &str,
    ) -> Option<Result<String, FleetHostError>> {
        None
    }
    fn fetch_files_at_commit(
        &self,
        repository: &FleetRepository,
        commit: &str,
        directory: &str,
        selection: &FleetSelection,
    ) -> Result<f64, FleetHostError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FleetHostError {
    pub message: String,
}

impl FleetHostError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for FleetHostError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for FleetHostError {}
