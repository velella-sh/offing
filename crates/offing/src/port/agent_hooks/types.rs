//! Port of `src/agent-hooks/types.ts`.

use crate::port::offing_error::{PortResult, js_resolve};
use crate::port::paths::relative_posix;
use crate::types::Finding;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fmt;

/// What a host's hook payload says the agent just changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookEdit {
    /// Absolute repository root the host runs in.
    pub root: String,
    /// Repository-relative paths, forward slashes, of the files the agent wrote or edited.
    pub files: Vec<String>,
}

/// What the hook prints and how it exits, in the host's own protocol.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HookResponse {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

/// A finding with the optional fix hints the hooks render beside it.
///
/// The Rust `Finding` contract has no `suggestedVersion` or `fixCommand` fields yet; this package-local
/// shape keeps the hook formatting exact and gives the command module one conversion target for JSON
/// findings carrying `FixHint` fields.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HookFinding {
    #[serde(flatten)]
    pub finding: Finding,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix_command: Option<String>,
}

impl HookFinding {
    pub fn new(finding: Finding) -> Self {
        Self {
            finding,
            suggested_version: None,
            fix_command: None,
        }
    }

    pub fn with_hints(
        finding: Finding,
        suggested_version: Option<String>,
        fix_command: Option<String>,
    ) -> Self {
        Self {
            finding,
            suggested_version,
            fix_command,
        }
    }

    /// Converts one scanned JSON finding (with optional `suggestedVersion`/`fixCommand`) for a hook response.
    pub fn from_value(value: &Value) -> Option<Self> {
        serde_json::from_value(value.clone()).ok()
    }

    pub fn from_values(values: &[Value]) -> Option<Vec<Self>> {
        values.iter().map(Self::from_value).collect()
    }

    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

impl From<Finding> for HookFinding {
    fn from(finding: Finding) -> Self {
        Self::new(finding)
    }
}

/// The setup options shared by every host hook and installer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupOptions {
    pub root: String,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub remove: bool,
}

/// One agent host's adapter: payload parsing and response formatting.
#[derive(Clone, Copy)]
pub struct HostAdapter {
    pub id: &'static str,
    pub parse: fn(&Value, &Value) -> Option<HookEdit>,
    pub respond: fn(&[HookFinding]) -> HookResponse,
}

impl fmt::Debug for HostAdapter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HostAdapter")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

pub type SetupFn = fn(&SetupOptions) -> PortResult<String>;

/// One agent host in the registry/menu.
#[derive(Clone)]
pub struct HostHook {
    pub adapter: HostAdapter,
    pub stability: String,
    pub markers: Vec<String>,
    pub binaries: Vec<String>,
    pub setup: SetupFn,
}

impl fmt::Debug for HostHook {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HostHook")
            .field("adapter", &self.adapter)
            .field("stability", &self.stability)
            .field("markers", &self.markers)
            .field("binaries", &self.binaries)
            .finish_non_exhaustive()
    }
}

pub(crate) fn object(value: &Value) -> Option<&Map<String, Value>> {
    value.as_object()
}

pub(crate) fn env_str<'a>(env: &'a Value, key: &str) -> Option<&'a str> {
    env.get(key).and_then(Value::as_str)
}

pub(crate) fn relative_path(root: &str, target: &str) -> String {
    relative_posix(root, target).unwrap_or_default()
}

/// The repository-relative path when `file_path` resolves inside `root`, else `None`.
pub(crate) fn path_in_root(root: &str, file_path: &str) -> Option<String> {
    let target = js_resolve(&[root, file_path]);
    let file = relative_path(root, &target);
    if file.is_empty() || file == ".." || file.starts_with("../") {
        None
    } else {
        Some(file)
    }
}
