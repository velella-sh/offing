//! Port of `src/fleet/rollout/inventory.ts`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use indexmap::IndexMap;
use serde_json::{Map, Value};

use crate::port::collation::locale_compare;
use crate::port::fleet::host::{FleetHost, FleetHostError, FleetRepository, FleetSelection};
use crate::port::fleet::index::{FleetInput, fleet_inputs, fleet_skip_reason};
use crate::port::fleet::remote::valid_commit;
use crate::port::fleet::rollout::topology::{
    CallLocation, Installation, TopologyReader, WorkflowLocation, WorkflowTree,
    parse_rollout_workflow, resolve_topology, workflow_key, workflow_path,
};
use crate::port::required::{CoreResult, JsError};

const WORKFLOW_DIRECTORY: &str = ".github/workflows";
const WORKFLOW_SIZE_LIMIT: u64 = 1024 * 1024;

fn selection() -> FleetSelection {
    FleetSelection::new(
        vec![
            "/.github/workflows/*.yml".into(),
            "/.github/workflows/*.yaml".into(),
        ],
        workflow_path,
    )
}

fn parse_tree(directory: &str) -> CoreResult<WorkflowTree> {
    let folder = Path::new(directory).join(WORKFLOW_DIRECTORY);
    let entries = match std::fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(WorkflowTree::new());
        }
        Err(error) => return Err(JsError::error(error.to_string())),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| JsError::error(error.to_string()))?;
        files.push(entry);
    }
    files.sort_by(|left, right| {
        locale_compare(
            &left.file_name().to_string_lossy(),
            &right.file_name().to_string_lossy(),
        )
    });
    let mut tree = WorkflowTree::new();
    for entry in files {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{WORKFLOW_DIRECTORY}/{name}");
        let file_type = entry
            .file_type()
            .map_err(|error| JsError::error(error.to_string()))?;
        if !file_type.is_file() || !workflow_path(&path) {
            continue;
        }
        let full_path = folder.join(&name);
        let size = std::fs::metadata(&full_path)
            .map_err(|error| JsError::error(error.to_string()))?
            .len();
        let parsed = if size <= WORKFLOW_SIZE_LIMIT {
            let bytes =
                std::fs::read(&full_path).map_err(|error| JsError::error(error.to_string()))?;
            let text = String::from_utf8_lossy(&bytes).into_owned();
            parse_rollout_workflow(&text)
        } else {
            None
        };
        tree.insert(path, parsed);
    }
    Ok(tree)
}

fn temporary_directory(prefix: &str) -> CoreResult<String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!("{prefix}{}-{count}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&path).map_err(|error| JsError::error(error.to_string()))?;
    Ok(path.to_string_lossy().into_owned())
}

fn fetch_tree(
    host: Arc<dyn FleetHost>,
    input: &FleetInput,
    commit: &str,
) -> CoreResult<Option<WorkflowTree>> {
    let directory = temporary_directory("offing-rollout-")?;
    let fetched = host.fetch_files_at_commit(&input.repo, commit, &directory, &selection());
    let result = match fetched {
        Err(_) => Ok(None),
        Ok(_) => parse_tree(&directory).map(Some),
    };
    let _ = std::fs::remove_dir_all(&directory);
    result
}

struct CachedTreeReader {
    host: Arc<dyn FleetHost>,
    repos: HashMap<String, FleetInput>,
    cache: RefCell<HashMap<String, CoreResult<Option<WorkflowTree>>>>,
}

impl CachedTreeReader {
    fn new(host: Arc<dyn FleetHost>, repos: &IndexMap<String, FleetInput>) -> Self {
        Self {
            host,
            repos: repos.clone().into_iter().collect(),
            cache: RefCell::new(HashMap::new()),
        }
    }
}

struct InventoryReader {
    trees: CachedTreeReader,
    host: Arc<dyn FleetHost>,
    ref_cache: RefCell<HashMap<String, Option<String>>>,
}

impl TopologyReader for InventoryReader {
    fn read(&self, location: &WorkflowLocation) -> CoreResult<Option<WorkflowTree>> {
        let key = format!("{}@{}", location.repository, location.commit);
        if let Some(cached) = self.trees.cache.borrow().get(&key) {
            return cached.clone();
        }
        let input = self
            .trees
            .repos
            .get(&location.repository)
            .cloned()
            .unwrap_or_else(|| FleetInput {
                repo: FleetRepository {
                    name: location.repository.clone(),
                    default_branch: None,
                    archived: false,
                    fork: false,
                    disabled: false,
                    topics: Vec::new(),
                },
                pin: Some(location.commit.clone()),
            });
        let pending = fetch_tree(self.trees.host.clone(), &input, &location.commit);
        self.trees.cache.borrow_mut().insert(key, pending.clone());
        pending
    }

    fn resolve_ref(&self, repository: &str, reference: &str) -> Option<Option<String>> {
        let key = format!("{repository}@{reference}");
        if let Some(cached) = self.ref_cache.borrow().get(&key) {
            return Some(cached.clone());
        }
        let support = self.host.resolve_workflow_ref(repository, reference)?;
        let resolved = match support {
            Ok(commit) if valid_commit(&commit) => Some(commit),
            _ => None,
        };
        self.ref_cache.borrow_mut().insert(key, resolved.clone());
        Some(resolved)
    }
}

fn installation_status(installations: &[Installation], expected_pin: Option<&str>) -> &'static str {
    if installations.is_empty() {
        return "absent";
    }
    let pins: HashSet<&str> = installations
        .iter()
        .map(|installation| installation.action_pin.as_str())
        .collect();
    if installations
        .iter()
        .any(|installation| installation.moving_reference)
    {
        return "divergent";
    }
    if pins.len() > 1 || expected_pin.is_some_and(|pin| !pins.contains(pin)) {
        return "divergent";
    }
    if installations
        .iter()
        .any(|installation| installation.via.is_empty())
    {
        "direct"
    } else {
        "shared"
    }
}

struct InventoryRow {
    repository: String,
    commit: Option<String>,
    status: &'static str,
    skip_reason: Option<String>,
    installations: Vec<Installation>,
    issues: Vec<String>,
}

struct RowContext<'a> {
    host: Arc<dyn FleetHost>,
    options: &'a Value,
}

fn inventory_row(
    context: &RowContext<'_>,
    input: &FleetInput,
    reader: &InventoryReader,
    max_depth: f64,
) -> InventoryRow {
    let repository = input.repo.name.clone();
    let empty = || InventoryRow {
        repository: repository.clone(),
        commit: None,
        status: "error",
        skip_reason: None,
        installations: Vec::new(),
        issues: Vec::new(),
    };
    if let Some(skip_reason) = fleet_skip_reason(&input.repo, context.options, input.pin.is_some())
    {
        return InventoryRow {
            repository,
            commit: None,
            status: "skipped",
            skip_reason: Some(skip_reason),
            installations: Vec::new(),
            issues: Vec::new(),
        };
    }
    let commit = match &input.pin {
        Some(pin) => Some(pin.clone()),
        None => context.host.read_default_branch_head(&input.repo).ok(),
    };
    let Some(commit) = commit else {
        return InventoryRow {
            status: "inaccessible",
            issues: vec!["inaccessible".into()],
            ..empty()
        };
    };
    if !valid_commit(&commit) {
        return InventoryRow {
            status: "error",
            issues: vec!["invalid-commit".into()],
            ..empty()
        };
    }
    let root = WorkflowLocation {
        repository: repository.clone(),
        commit: commit.clone(),
        path: String::new(),
    };
    let tree = match reader.read(&root) {
        Ok(Some(tree)) => tree,
        Ok(None) => {
            return InventoryRow {
                commit: Some(commit),
                status: "inaccessible",
                issues: vec!["inaccessible".into()],
                ..empty()
            };
        }
        Err(_) => {
            return InventoryRow {
                commit: Some(commit),
                status: "error",
                issues: vec!["snapshot-error".into()],
                ..empty()
            };
        }
    };
    match resolve_topology(&root, &tree, reader, max_depth) {
        Ok(topology) => {
            let issues: Vec<String> = topology.issues.iter().cloned().collect();
            let status = if topology.issues.contains("inaccessible") {
                "inaccessible"
            } else if !topology.issues.is_empty() {
                "unsupported"
            } else {
                installation_status(
                    &topology.installations,
                    context
                        .options
                        .get("expectedActionPin")
                        .and_then(Value::as_str),
                )
            };
            InventoryRow {
                repository,
                commit: Some(commit),
                status,
                skip_reason: None,
                installations: topology.installations,
                issues,
            }
        }
        Err(_) => InventoryRow {
            commit: Some(commit),
            status: "error",
            issues: vec!["snapshot-error".into()],
            ..empty()
        },
    }
}

struct SharedTemplate {
    location: WorkflowLocation,
    callers: Vec<String>,
}

fn shared_templates(rows: &[InventoryRow]) -> Vec<SharedTemplate> {
    let mut entries: IndexMap<String, (WorkflowLocation, Vec<String>)> = IndexMap::new();
    for row in rows {
        for installation in &row.installations {
            if installation.via.is_empty() {
                continue;
            }
            let mut chain: Vec<CallLocation> = installation.via[1..].to_vec();
            chain.push(installation.source.clone());
            for location in chain {
                let workflow_location = WorkflowLocation {
                    repository: location.repository.clone(),
                    commit: location.commit.clone(),
                    path: location.path.clone(),
                };
                let key = workflow_key(&workflow_location);
                let entry = entries
                    .entry(key)
                    .or_insert_with(|| (workflow_location, Vec::new()));
                if !entry.1.contains(&row.repository) {
                    entry.1.push(row.repository.clone());
                }
            }
        }
    }
    let mut templates: Vec<(String, SharedTemplate)> = entries
        .into_iter()
        .map(|(key, (location, callers))| (key, SharedTemplate { location, callers }))
        .collect();
    templates.sort_by(|left, right| locale_compare(&left.0, &right.0));
    templates
        .into_iter()
        .map(|(_, template)| template)
        .collect()
}

fn coverage(rows: &[InventoryRow]) -> Value {
    let installed = rows
        .iter()
        .filter(|row| matches!(row.status, "direct" | "shared" | "divergent"))
        .count();
    let known = installed + rows.iter().filter(|row| row.status == "absent").count();
    let unknown = rows.iter().filter(|row| row.status != "skipped").count() - known;
    serde_json::json!({
        "installed": installed,
        "known": known,
        "unknown": unknown,
    })
}

fn row_value(row: &InventoryRow) -> Value {
    let mut object = Map::new();
    let early = matches!(row.status, "skipped" | "inaccessible" | "error");
    object.insert("repository".into(), Value::String(row.repository.clone()));
    if early {
        object.insert(
            "installations".into(),
            serde_json::to_value(&row.installations).unwrap_or(Value::Array(Vec::new())),
        );
        object.insert(
            "issues".into(),
            Value::Array(row.issues.iter().cloned().map(Value::String).collect()),
        );
        object.insert(
            "commit".into(),
            row.commit.clone().map(Value::String).unwrap_or(Value::Null),
        );
        object.insert("status".into(), Value::String(row.status.into()));
        if let Some(reason) = &row.skip_reason {
            object.insert("skipReason".into(), Value::String(reason.clone()));
        }
    } else {
        object.insert(
            "commit".into(),
            row.commit.clone().map(Value::String).unwrap_or(Value::Null),
        );
        object.insert("status".into(), Value::String(row.status.into()));
        object.insert(
            "installations".into(),
            serde_json::to_value(&row.installations).unwrap_or(Value::Array(Vec::new())),
        );
        object.insert(
            "issues".into(),
            Value::Array(row.issues.iter().cloned().map(Value::String).collect()),
        );
    }
    Value::Object(object)
}

fn pins_from_options(options: &Value) -> Option<Vec<(String, Option<String>, String)>> {
    let pins = options.get("pins")?.as_array()?;
    Some(
        pins.iter()
            .map(|pin| {
                let text = |key: &str| {
                    pin.get(key)
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned()
                };
                (
                    text("repository"),
                    pin.get("branch").and_then(Value::as_str).map(str::to_owned),
                    text("commit"),
                )
            })
            .collect(),
    )
}

/// ```typescript
/// inventoryRollout(host: FleetHost, namespace: string, options: InventoryOptions = {}): Promise<...>
/// ```
pub fn inventory_rollout(
    host: Arc<dyn FleetHost>,
    namespace: &str,
    options: &Value,
) -> Result<Value, FleetHostError> {
    let jobs = match options.get("jobs") {
        None | Some(Value::Null) => 4.0,
        Some(Value::Number(number)) => number.as_f64().unwrap_or(f64::NAN),
        Some(_) => f64::NAN,
    };
    if !jobs.is_finite() || jobs.fract() != 0.0 || jobs < 1.0 || jobs > 16.0 {
        return Err(FleetHostError::new(
            "Fleet concurrency must be an integer between 1 and 16.",
        ));
    }
    let pins = pins_from_options(options);
    let inputs = fleet_inputs(host.as_ref(), namespace, pins.as_deref())?;
    let mut unique: IndexMap<String, FleetInput> = IndexMap::new();
    for mut input in inputs {
        let key = input.repo.name.to_lowercase();
        if !unique.contains_key(&key) {
            input.repo.name = key.clone();
            unique.insert(key, input);
        }
    }
    let mut sorted: Vec<FleetInput> = unique.into_values().collect();
    sorted.sort_by(|left, right| locale_compare(&left.repo.name, &right.repo.name));
    let index: IndexMap<String, FleetInput> = sorted
        .iter()
        .cloned()
        .map(|input| (input.repo.name.clone(), input))
        .collect();
    let reader = InventoryReader {
        trees: CachedTreeReader::new(host.clone(), &index),
        host: host.clone(),
        ref_cache: RefCell::new(HashMap::new()),
    };
    let context = RowContext {
        host: host.clone(),
        options,
    };
    let max_depth = options
        .get("maxDepth")
        .and_then(Value::as_f64)
        .unwrap_or(9.0);
    let rows: Vec<InventoryRow> = sorted
        .iter()
        .map(|input| inventory_row(&context, input, &reader, max_depth))
        .collect();
    let templates: Vec<Value> = shared_templates(&rows)
        .into_iter()
        .map(|template| {
            serde_json::json!({
                "repository": template.location.repository,
                "path": template.location.path,
                "commit": template.location.commit,
                "callers": template.callers,
            })
        })
        .collect();
    Ok(serde_json::json!({
        "repositories": rows.iter().map(row_value).collect::<Vec<_>>(),
        "coverage": coverage(&rows),
        "templates": templates,
    }))
}
