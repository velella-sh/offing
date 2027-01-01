//! Package-local shapes from `src/detectors/python/types.ts`.

use indexmap::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub type ResolvedVersions = IndexMap<String, IndexSet<String>>;
pub type Dependencies = IndexMap<String, DirectDependency>;
pub type UnknownRecord = serde_json::Map<String, Value>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotebookLocation {
    pub json_pointer: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell_line: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Declaration {
    pub path: String,
    pub line: f64,
    pub value: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notebook: Option<NotebookLocation>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectDependency {
    pub name: String,
    pub path: String,
    pub line: f64,
    pub constraint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notebook: Option<NotebookLocation>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectScan {
    pub directory: String,
    pub declarations: Vec<Declaration>,
    pub dependencies: Dependencies,
    pub resolved: ResolvedVersions,
}

impl ProjectScan {
    pub fn new(directory: &str) -> Self {
        Self {
            directory: directory.to_owned(),
            declarations: Vec::new(),
            dependencies: IndexMap::new(),
            resolved: IndexMap::new(),
        }
    }
}
