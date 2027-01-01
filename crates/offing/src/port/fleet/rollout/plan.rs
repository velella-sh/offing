//! Port of `src/fleet/rollout/plan.ts`.

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};

use crate::port::fleet::host::FleetHostError;
use crate::port::fleet::remote::{valid_commit, valid_repository_path};
use crate::port::fleet::rollout::topology::workflow_path;
use crate::port::required::CoreResult;

fn string_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn safe_integer(value: Option<&Value>) -> Option<f64> {
    let number = value.and_then(Value::as_f64)?;
    (number.is_finite() && number.fract() == 0.0 && number.abs() <= 9_007_199_254_740_991.0)
        .then_some(number)
}

fn validate_plan(options: &Value) -> Result<(usize, usize, f64, Option<Value>), FleetHostError> {
    let pilot = safe_integer(options.get("pilotSize"));
    let wave = safe_integer(options.get("waveSize"));
    let (Some(pilot), Some(wave)) = (pilot, wave) else {
        return Err(FleetHostError::new(
            "Rollout pilot and wave sizes must be positive integers.",
        ));
    };
    if pilot < 1.0 || wave < 1.0 {
        return Err(FleetHostError::new(
            "Rollout pilot and wave sizes must be positive integers.",
        ));
    }
    let max_failures = safe_integer(options.get("maxFailures"));
    let Some(max_failures) = max_failures else {
        return Err(FleetHostError::new(
            "Rollout failure limit must be a non-negative integer.",
        ));
    };
    if max_failures < 0.0 {
        return Err(FleetHostError::new(
            "Rollout failure limit must be a non-negative integer.",
        ));
    }
    let template = options
        .get("template")
        .filter(|value| crate::port::offing_error::js_truthy(value))
        .cloned();
    if let Some(template) = &template {
        let repository = string_field(template, "repository");
        let path = string_field(template, "path");
        let commit = string_field(template, "commit");
        if !valid_repository_path(repository) || !workflow_path(path) || !valid_commit(commit) {
            return Err(FleetHostError::new(
                "Rollout template must name a reusable workflow at an immutable commit.",
            ));
        }
    }
    Ok((pilot as usize, wave as usize, max_failures, template))
}

fn request_for(row: &Value, template: Option<&Value>) -> Option<Value> {
    let status = string_field(row, "status");
    let commit = row.get("commit").and_then(Value::as_str).unwrap_or("");
    if commit.is_empty() || matches!(status, "unsupported" | "inaccessible" | "error" | "skipped") {
        return None;
    }
    let mut request = Map::new();
    request.insert(
        "repository".into(),
        row.get("repository").cloned().unwrap_or(Value::Null),
    );
    request.insert("base".into(), Value::String(commit.to_owned()));
    request.insert("installation".into(), Value::String(status.to_owned()));
    if let Some(template) = template {
        request.insert("template".into(), template.clone());
    }
    Some(Value::Object(request))
}

fn prepare<F>(request: &Value, propose: &mut F) -> CoreResult<Value>
where
    F: FnMut(&Value) -> CoreResult<Value>,
{
    let repository = request.get("repository").cloned().unwrap_or(Value::Null);
    let base = request.get("base").cloned().unwrap_or(Value::Null);
    let template = request.get("template").cloned();
    let proposal = match propose(request) {
        Ok(proposal) => proposal,
        Err(_) => serde_json::json!({
            "status": "error",
            "reason": "Could not produce the repository proposal.",
        }),
    };
    let outcome = if string_field(&proposal, "status") == "ready"
        && proposal.get("base").and_then(Value::as_str) != base.as_str()
    {
        serde_json::json!({
            "status": "review",
            "reason": "Proposal base differs from the inventoried commit.",
        })
    } else {
        proposal
    };
    let mut planned = Map::new();
    planned.insert("repository".into(), repository);
    planned.insert("base".into(), base);
    if let Some(template) = template {
        planned.insert("template".into(), template);
    }
    planned.insert("proposal".into(), outcome);
    Ok(Value::Object(planned))
}

fn group_waves(ready: &[Value], pilot: usize, wave: usize) -> Vec<Value> {
    let mut waves = Vec::new();
    let mut offset = 0usize;
    while offset < ready.len() {
        let size = if offset == 0 { pilot } else { wave };
        let repositories: Vec<Value> = ready.iter().skip(offset).take(size).cloned().collect();
        waves.push(serde_json::json!({
            "number": waves.len() + 1,
            "repositories": repositories,
        }));
        offset += size;
    }
    waves
}

/// ```typescript
/// planRollout(inventory, options: PlanOptions, propose: ProposeRepository): Promise<...>
/// ```
pub fn plan_rollout<F>(
    inventory: &Value,
    options: &Value,
    mut propose: F,
) -> Result<Value, FleetHostError>
where
    F: FnMut(&Value) -> CoreResult<Value>,
{
    let (pilot, wave, max_failures, template) = validate_plan(options)?;
    let rows = inventory
        .get("repositories")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut proposals = Vec::new();
    let mut unplanned = Vec::new();
    for row in &rows {
        let Some(request) = request_for(row, template.as_ref()) else {
            unplanned.push(row.clone());
            continue;
        };
        let planned =
            prepare(&request, &mut propose).map_err(|error| FleetHostError::new(error.message))?;
        proposals.push(planned);
    }
    let ready: Vec<Value> = proposals
        .iter()
        .filter(|planned| {
            planned
                .get("proposal")
                .is_some_and(|proposal| string_field(proposal, "status") == "ready")
        })
        .cloned()
        .collect();
    Ok(serde_json::json!({
        "proposals": proposals,
        "unplanned": unplanned,
        "waves": group_waves(&ready, pilot, wave),
        "stop": { "maxFailures": velella_ebb::validate::js::number(max_failures) },
    }))
}

/// ```typescript
/// checkWave(wave: RolloutWave, heads: ReadonlyMap<string, string>, failures: readonly string[], { maxFailures }: RolloutStopConditions): WaveResult
/// ```
pub fn check_wave(
    wave: &Value,
    heads: &HashMap<String, String>,
    failures: &[String],
    max_failures: f64,
) -> CoreResult<Value> {
    let repositories = wave
        .get("repositories")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let stale: Vec<String> = repositories
        .iter()
        .filter_map(|repository| {
            let name = string_field(repository, "repository");
            let base = string_field(repository, "base");
            (heads.get(name).map(String::as_str) != Some(base)).then(|| name.to_owned())
        })
        .collect();
    if !stale.is_empty() {
        return Ok(serde_json::json!({
            "status": "stopped",
            "reason": "stale-base",
            "repositories": stale,
        }));
    }
    let mut unique: Vec<String> = failures
        .iter()
        .cloned()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    unique.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    if unique.len() as f64 > max_failures {
        return Ok(serde_json::json!({
            "status": "stopped",
            "reason": "failure-limit",
            "repositories": unique,
        }));
    }
    Ok(serde_json::json!({ "status": "ready" }))
}
