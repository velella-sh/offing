//! Port of `src/campaign/publication.ts`.

use std::sync::Arc;

use serde_json::{Map, Value};

use crate::port::campaign::document::{campaign_branch, invalid_campaign};
use crate::port::campaign::forge::{
    CampaignForge, ForgeRequest, Lifecycle, RequestIdentity, open_forge,
};
use crate::port::campaign::host_config::{
    ApprovedTargets, HostPermissions, HostTarget, approved_targets, process_environment,
};
use crate::port::campaign::host_git::create_campaign_branch;
use crate::port::campaign::host_http::{HostHttpOptions, NowFn, system_now};
use crate::port::campaign::proof::{CampaignProof, read_campaign_proof};
use crate::port::campaign::run::{Save, control_campaign, gap, iso_string, transition};
use crate::port::fleet::http::WaitFn;
use crate::port::fleet_forecast::model::repository_key;
use crate::port::proof::document::digest;
use crate::port::required::{CoreResult, JsError, js_number};

pub type PushFn = dyn Fn(&HostTarget, &str, &str, &str, &str) -> CoreResult<()> + Send + Sync;

#[derive(Clone, Default)]
pub struct PublicationOptions {
    pub env: Option<Value>,
    pub request: Option<Arc<crate::port::campaign::host_http::CampaignTransport>>,
    pub wait: Option<Arc<WaitFn>>,
    pub now: Option<Arc<NowFn>>,
    pub push: Option<Arc<PushFn>>,
}

impl PublicationOptions {
    fn http_options(&self) -> HostHttpOptions {
        HostHttpOptions {
            request: self.request.clone(),
            wait: self.wait.clone(),
            now: self.now.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub body: String,
    pub publication: Value,
}

fn js_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn row_at(state: &Value, index: usize) -> CoreResult<&Value> {
    state
        .get("repositories")
        .and_then(Value::as_array)
        .and_then(|rows| rows.get(index))
        .ok_or_else(|| JsError::error("missing campaign repository"))
}

fn row_at_mut(state: &mut Value, index: usize) -> CoreResult<&mut Value> {
    state
        .get_mut("repositories")
        .and_then(Value::as_array_mut)
        .and_then(|rows| rows.get_mut(index))
        .ok_or_else(|| JsError::error("missing campaign repository"))
}

fn escape_bundle(bundle: &str) -> String {
    let mut escaped = String::with_capacity(bundle.len());
    for character in bundle.chars() {
        match character {
            '<' | '>' | '`' | '\u{2028}' | '\u{2029}' => {
                escaped.push_str(&format!("\\u{:04x}", character as u32));
            }
            other => escaped.push(other),
        }
    }
    escaped
}

/// ```typescript
/// draft(state: CampaignState, row: CampaignRepository, target: HostTarget, proof: Awaited<ReturnType<typeof readCampaignProof>>)
/// ```
pub fn draft(
    state: &Value,
    row: &Value,
    target: &HostTarget,
    proof: &CampaignProof,
) -> CoreResult<Draft> {
    let id = state.get("id").and_then(Value::as_str).unwrap_or("");
    let branch = campaign_branch(id, row);
    let key = branch.strip_prefix("offing-campaign/").unwrap_or_else(|| {
        let skip = "offing-campaign/".chars().count();
        branch
            .char_indices()
            .nth(skip)
            .map(|(index, _)| &branch[index..])
            .unwrap_or("")
    });
    let escaped = escape_bundle(&proof.bundle);
    let commit = row.get("commit").and_then(Value::as_str).unwrap_or("");
    let body = format!(
        "## Verified Offing migration\n\nBase commit: `{commit}`. Verified head: `{}`.\n\nProof bundle SHA-256: `{}`. Parse the JSON and save each value as its named file to verify the proof locally.\n\n<!-- offing-campaign:{key} -->\n\n```json\n{escaped}\n```",
        proof.head, proof.sha256
    );
    if body.len() > 60 * 1024 {
        return Err(invalid_campaign(
            "Campaign proof body exceeds the host publishing limit.",
        ));
    }
    let mut publication = Map::new();
    publication.insert("branch".into(), Value::String(branch));
    publication.insert(
        "baseBranch".into(),
        Value::String(target.base_branch.clone()),
    );
    publication.insert("head".into(), Value::String(proof.head.clone()));
    publication.insert(
        "actorId".into(),
        velella_ebb::validate::js::number(target.actor_id),
    );
    publication.insert("bodySha256".into(), Value::String(digest(&body)));
    publication.insert("proofSha256".into(), Value::String(proof.sha256.clone()));
    Ok(Draft {
        body,
        publication: Value::Object(publication),
    })
}

/// ```typescript
/// scope(row: CampaignRepository, target: HostTarget)
/// ```
pub fn scope(row: &Value, target: &HostTarget) -> CoreResult<Option<Value>> {
    let Some(publication) = row.get("publication").filter(|value| js_truthy(value)) else {
        return Ok(None);
    };
    let base_matches =
        publication.get("baseBranch").and_then(Value::as_str) == Some(target.base_branch.as_str());
    let actor_matches = publication.get("actorId").and_then(Value::as_f64) == Some(target.actor_id);
    if !base_matches || !actor_matches {
        return Err(invalid_campaign(
            "Campaign host permission changed after publication started.",
        ));
    }
    Ok(Some(publication.clone()))
}

/// ```typescript
/// exactRequest(row: CampaignRepository, publication: CampaignPublication, number: number, forge: Forge, save: Save, now: () => number)
/// ```
pub fn exact_request(
    state: &mut Value,
    index: usize,
    number: f64,
    forge: &CampaignForge,
    save: &Save<'_>,
    now: &NowFn,
) -> CoreResult<ForgeRequest> {
    let publication = row_at(state, index)?
        .get("publication")
        .cloned()
        .unwrap_or(Value::Null);
    let found = forge.request(number, &RequestIdentity::from_value(&publication))?;
    let row = row_at_mut(state, index)?;
    if let Some(publication) = row.get_mut("publication").and_then(Value::as_object_mut) {
        publication.insert("number".into(), velella_ebb::validate::js::number(number));
    }
    if row.get("status").and_then(Value::as_str) == Some("verified") {
        transition(row, "review", now)?;
    }
    if row.get("status").and_then(Value::as_str) == Some("review")
        && found.status != Lifecycle::Review
    {
        transition(row, found.status.as_str(), now)?;
    }
    save(state)?;
    Ok(found)
}

/// ```typescript
/// requireCurrentPin(row: CampaignRepository, target: HostTarget, forge: Forge)
/// ```
pub fn require_current_pin(
    row: &Value,
    target: &HostTarget,
    forge: &CampaignForge,
) -> CoreResult<()> {
    let base = forge.branch(&target.base_branch)?;
    if base.as_deref() != row.get("commit").and_then(Value::as_str) {
        return Err(invalid_campaign(
            "Campaign default branch differs from the approved pin.",
        ));
    }
    Ok(())
}

/// ```typescript
/// validateDraft(previous: CampaignPublication | undefined, next: CampaignPublication, body: string, target: HostTarget)
/// ```
pub fn validate_draft(
    previous: Option<&Value>,
    next: &Value,
    body: &str,
    target: &HostTarget,
) -> CoreResult<()> {
    if let Some(previous) = previous {
        for key in ["bodySha256", "proofSha256", "branch", "head"] {
            if previous.get(key) != next.get(key) {
                return Err(invalid_campaign(
                    "Campaign proof differs from the saved publication attempt.",
                ));
            }
        }
    }
    if body.contains(&target.token) {
        return Err(invalid_campaign("Campaign proof contains protected data."));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn ensure_branch(
    state: &mut Value,
    index: usize,
    previous: Option<&Value>,
    publication: &Value,
    checkout: &str,
    target: &HostTarget,
    forge: &CampaignForge,
    save: &Save<'_>,
    push: &Arc<PushFn>,
) -> CoreResult<()> {
    {
        let row = row_at(state, index)?;
        require_current_pin(row, target, forge)?;
    }
    let branch_name = publication
        .get("branch")
        .and_then(Value::as_str)
        .unwrap_or("");
    let existing = if previous.is_none() {
        forge.find(branch_name)?
    } else {
        None
    };
    if existing.is_some() {
        return Err(invalid_campaign(
            "Campaign branch already has an unrecorded review request.",
        ));
    }
    let branch = forge.branch(branch_name)?;
    if let Some(found) = &branch {
        let expected = publication.get("head").and_then(Value::as_str);
        if previous.is_none() || expected != Some(found.as_str()) {
            return Err(invalid_campaign(
                "Campaign branch already exists outside the saved publication attempt.",
            ));
        }
    }
    if previous.is_none() {
        let row = row_at_mut(state, index)?;
        let object = row
            .as_object_mut()
            .ok_or_else(|| JsError::type_error("campaign repository must be an object"))?;
        object.insert("publication".into(), publication.clone());
        save(state)?;
    }
    if branch.is_none() {
        let commit = row_at(state, index)?
            .get("commit")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let head = publication
            .get("head")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        push(target, checkout, &commit, &head, branch_name)?;
    }
    {
        let row = row_at(state, index)?;
        require_current_pin(row, target, forge)?;
    }
    let pushed = forge.branch(branch_name)?;
    if pushed.as_deref() != publication.get("head").and_then(Value::as_str) {
        return Err(invalid_campaign(
            "Campaign branch did not resolve to its verified head.",
        ));
    }
    Ok(())
}

fn default_push(
    target: &HostTarget,
    checkout: &str,
    base: &str,
    head: &str,
    branch: &str,
) -> CoreResult<()> {
    create_campaign_branch(&target.to_value(), checkout, base, head, branch)
}

/// ```typescript
/// publishRow(state: CampaignState, row: CampaignRepository, target: HostTarget, save: Save, options: PublicationOptions, now: () => number)
/// ```
pub fn publish_row(
    state: &mut Value,
    index: usize,
    target: &HostTarget,
    save: &Save<'_>,
    options: &PublicationOptions,
    now: &NowFn,
) -> CoreResult<()> {
    let forge = open_forge(target, options.http_options())?;
    let previous = scope(row_at(state, index)?, target)?;
    if let Some(previous_value) = &previous {
        let existing = match previous_value.get("number").and_then(Value::as_f64) {
            Some(number) => Some(number),
            None => {
                let branch = previous_value
                    .get("branch")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                forge.find(branch)?
            }
        };
        if let Some(number) = existing {
            exact_request(state, index, number, &forge, save, now)?;
            return Ok(());
        }
    }
    let env = options.env.clone().unwrap_or_else(process_environment);
    let proof = {
        let row = row_at(state, index)?;
        read_campaign_proof(row, &env)?
    };
    let Draft { body, publication } = {
        let row = row_at(state, index)?;
        draft(state, row, target, &proof)?
    };
    validate_draft(previous.as_ref(), &publication, &body, target)?;
    let push: Arc<PushFn> = options
        .push
        .clone()
        .unwrap_or_else(|| Arc::new(default_push));
    ensure_branch(
        state,
        index,
        previous.as_ref(),
        &publication,
        &proof.checkout,
        target,
        &forge,
        save,
        &push,
    )?;
    let record = row_at(state, index)?
        .get("publication")
        .cloned()
        .unwrap_or_else(|| publication.clone());
    let number = forge.create(
        &RequestIdentity::from_value(&record),
        "Offing verified migration",
        &body,
    )?;
    {
        let row = row_at_mut(state, index)?;
        let object = row
            .get_mut("publication")
            .and_then(Value::as_object_mut)
            .ok_or_else(|| JsError::error("missing campaign publication"))?;
        object.insert("number".into(), velella_ebb::validate::js::number(number));
    }
    save(state)?;
    exact_request(state, index, number, &forge, save, now)?;
    Ok(())
}

fn observe(
    state: &mut Value,
    index: usize,
    target: &HostTarget,
    save: &Save<'_>,
    options: &PublicationOptions,
    now: &NowFn,
    close: bool,
) -> CoreResult<()> {
    let Some(publication) = scope(row_at(state, index)?, target)? else {
        return Ok(());
    };
    let forge = open_forge(target, options.http_options())?;
    let number = match publication.get("number").and_then(Value::as_f64) {
        Some(number) => Some(number),
        None => {
            let branch = publication
                .get("branch")
                .and_then(Value::as_str)
                .unwrap_or("");
            forge.find(branch)?
        }
    };
    let Some(number) = number else {
        if close && row_at(state, index)?.get("status").and_then(Value::as_str) == Some("verified")
        {
            let row = row_at_mut(state, index)?;
            transition(row, "cancelled", now)?;
            save(state)?;
        }
        return Ok(());
    };
    let mut result = exact_request(state, index, number, &forge, save, now)?;
    if close && result.status == Lifecycle::Review {
        forge.close(number)?;
        result = exact_request(state, index, number, &forge, save, now)?;
    }
    if !close {
        let publication = row_at(state, index)?
            .get("publication")
            .cloned()
            .unwrap_or(publication);
        let head = publication
            .get("head")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let signals = forge.signals(number, &head, &result.found)?;
        let mut observed = signals.as_object().cloned().unwrap_or_default();
        observed.insert("at".into(), Value::String(iso_string((now)())?));
        let row = row_at_mut(state, index)?;
        let publication = row
            .get_mut("publication")
            .and_then(Value::as_object_mut)
            .ok_or_else(|| JsError::error("missing campaign publication"))?;
        publication.insert("observed".into(), Value::Object(observed));
        save(state)?;
    }
    Ok(())
}

fn rollout_reason(rollout: &Value) -> String {
    match rollout.get("reason") {
        Some(value) if !value.is_null() => crate::port::required::js_string(Some(value)),
        _ => format!(
            "Campaign {}.",
            crate::port::required::js_string(rollout.get("state"))
        ),
    }
}

/// ```typescript
/// publishBatches(state: CampaignState, targets: ReturnType<typeof approvedTargets>, save: Save, oneBatch: boolean, options: PublicationOptions, now: () => number)
/// ```
pub fn publish_batches(
    state: &mut Value,
    targets: &ApprovedTargets,
    save: &Save<'_>,
    one_batch: bool,
    options: &PublicationOptions,
    now: &NowFn,
) -> CoreResult<String> {
    if let Some(rollout) = state.get("rollout").filter(|value| js_truthy(value)) {
        return Ok(rollout_reason(rollout));
    }
    let count = state
        .get("repositories")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let mut batch: Option<f64> = None;
    for index in 0..count {
        let row = row_at(state, index)?.clone();
        let host = row.get("host").and_then(Value::as_str).unwrap_or("");
        let name = row.get("name").and_then(Value::as_str).unwrap_or("");
        let key = repository_key(host, name);
        let Some(target) = targets.get(&key) else {
            continue;
        };
        if row.get("status").and_then(Value::as_str) != Some("verified") {
            continue;
        }
        let row_batch = row.get("batch").and_then(Value::as_f64).unwrap_or(f64::NAN);
        let checked = match state.get("checkedBatch") {
            Some(Value::Number(number)) => number.as_f64().unwrap_or(0.0),
            _ => 0.0,
        };
        if row_batch > checked {
            continue;
        }
        if batch != Some(row_batch) {
            if one_batch && let Some(batch) = batch {
                return Ok(format!("Published batch {}.", js_number(batch)));
            }
            if let Some(due) = gap(state, row_batch, (now)()) {
                return Ok(format!(
                    "Batch {} can publish after {}.",
                    js_number(row_batch),
                    due
                ));
            }
            batch = Some(row_batch);
        }
        // Sequential creation keeps a host's write budget independent of replay concurrency.
        publish_row(state, index, target, save, options, now)?;
    }
    Ok(match batch {
        Some(batch) => format!("Published batch {}.", js_number(batch)),
        None => "No verified campaign repositories are ready to publish.".to_owned(),
    })
}

/// ```typescript
/// managePublication(action: "publish" | "refresh" | "cancel", state: CampaignState, permissions: HostPermissions, save: Save, oneBatch: boolean, options: PublicationOptions = {}): Promise<string | undefined>
/// ```
pub fn manage_publication(
    action: &str,
    state: &mut Value,
    permissions: &HostPermissions,
    save: &Save<'_>,
    one_batch: bool,
    options: &PublicationOptions,
) -> CoreResult<Option<String>> {
    let now: Arc<NowFn> = options.now.clone().unwrap_or_else(|| Arc::new(system_now));
    let now_ref: &NowFn = now.as_ref();
    let env = options.env.clone().unwrap_or_else(process_environment);
    let targets = approved_targets(state, permissions, &env)?;
    if action == "cancel"
        && state
            .get("rollout")
            .and_then(|rollout| rollout.get("state"))
            .and_then(Value::as_str)
            != Some("cancelled")
    {
        control_campaign(state, "cancel", None, now_ref)?;
        save(state)?;
    }
    if action == "publish" {
        return publish_batches(state, &targets, save, one_batch, options, now_ref).map(Some);
    }
    for (key, target) in &targets {
        let index = state
            .get("repositories")
            .and_then(Value::as_array)
            .and_then(|rows| {
                rows.iter().position(|row| {
                    repository_key(
                        row.get("host").and_then(Value::as_str).unwrap_or(""),
                        row.get("name").and_then(Value::as_str).unwrap_or(""),
                    ) == *key
                })
            });
        let Some(index) = index else {
            continue;
        };
        let has_publication = row_at(state, index)?
            .get("publication")
            .is_some_and(js_truthy);
        if has_publication {
            observe(
                state,
                index,
                target,
                save,
                options,
                now_ref,
                action == "cancel",
            )?;
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use serde_json::json;

    use super::*;
    use crate::port::campaign::host_config::{HostPermissions, Permission, repository_origin};
    use crate::port::campaign::host_http::{CampaignTransport, encode_uri_component};
    use crate::port::campaign::proof::save_campaign_proof;
    use crate::port::fleet::http::HttpResponse;
    use crate::port::proof::document::{PROOF_FILE, log_name};

    fn target() -> HostTarget {
        HostTarget {
            repo: "example/service".into(),
            base_branch: "main".into(),
            gitlab: false,
            origin: repository_origin("https://github.com").unwrap(),
            token: "synthetic-token".into(),
            actor_id: 86.0,
        }
    }

    fn json_response(value: Value) -> HttpResponse {
        HttpResponse::new(200).body(velella_ebb::validate::js::stringify(&value, 0).into_bytes())
    }

    #[test]
    fn draft_escapes_bundle_and_pins_publication_fields() {
        let state = json!({"id": "node-upgrade"});
        let row = json!({
            "host": "https://github.com",
            "name": "example/service",
            "commit": "a".repeat(40)
        });
        let proof = CampaignProof {
            head: "b".repeat(40),
            sha256: "c".repeat(64),
            bundle: "{\"x\":\"<`>\u{2028}\u{2029}\"}".into(),
            checkout: "/tmp/checkout".into(),
        };
        let draft = draft(&state, &row, &target(), &proof).unwrap();
        assert!(draft.body.contains("\\u003c\\u0060\\u003e\\u2028\\u2029"));
        assert!(draft.body.contains("<!-- offing-campaign:"));
        assert_eq!(draft.publication["bodySha256"], json!(digest(&draft.body)));
        assert_eq!(draft.publication["proofSha256"], json!("c".repeat(64)));
        assert_eq!(draft.publication["baseBranch"], json!("main"));
        assert_eq!(draft.publication["actorId"], json!(86));
        let branch = draft.publication["branch"].as_str().unwrap();
        assert!(branch.starts_with("offing-campaign/"));
        assert_eq!(branch.chars().count(), "offing-campaign/".len() + 32);
    }

    #[test]
    fn scope_and_draft_validation_reject_changed_permissions_and_tokens() {
        let row = json!({
            "publication": {
                "branch": "offing-campaign/x",
                "baseBranch": "dev",
                "head": "b".repeat(40),
                "actorId": 86
            }
        });
        let error = scope(&row, &target()).unwrap_err();
        assert_eq!(
            error.message,
            "Campaign host permission changed after publication started."
        );
        let previous = json!({
            "branch": "offing-campaign/x",
            "head": "b".repeat(40),
            "bodySha256": "1".repeat(64),
            "proofSha256": "2".repeat(64)
        });
        let mut next = previous.clone();
        next["bodySha256"] = json!("3".repeat(64));
        let error = validate_draft(Some(&previous), &next, "body", &target()).unwrap_err();
        assert_eq!(
            error.message,
            "Campaign proof differs from the saved publication attempt."
        );
        let error = validate_draft(
            Some(&previous),
            &previous,
            "contains synthetic-token here",
            &target(),
        )
        .unwrap_err();
        assert_eq!(error.message, "Campaign proof contains protected data.");
    }

    fn sample_proof(base: &str, head: &str, stdout: &str) -> Value {
        json!({
            "schemaVersion": "offing.proof.v1",
            "outcome": "done",
            "range": {"base": base, "head": head},
            "verify": {
                "schemaVersion": "offing.verify-result.v1",
                "before": {"commit": base, "offingVersion": "0.1.9", "ebbDataVersion": "1"},
                "after": {"commit": head, "offingVersion": "0.1.9", "ebbDataVersion": "1"},
                "counts": {"resolved": 0, "remaining": 0, "introduced": 0},
                "resolved": [],
                "remaining": [],
                "introduced": [],
                "verdict": "passed",
                "commands": []
            },
            "testRuns": [{
                "schemaVersion": "offing.test-run.v1",
                "command": ["node", "test.js"],
                "attempts": [{
                    "exitCode": 0,
                    "durationMs": 1,
                    "status": "passed",
                    "totals": null,
                    "failures": [],
                    "logs": {
                        "stdout": {"sha256": digest(stdout), "tail": ""},
                        "stderr": {"sha256": digest(""), "tail": ""}
                    }
                }],
                "flaky": []
            }],
            "agentRuns": [],
            "diff": {"added": 0, "changed": 0, "deleted": 0},
            "budget": {"elapsedMs": 1, "costUsd": null},
            "tools": {"offing": "0.1.9", "git": "git version 2"}
        })
    }

    #[test]
    fn publish_and_refresh_drive_the_forge_through_injected_http() {
        let base = "a".repeat(40);
        let head = "b".repeat(40);
        let run_id = format!("pub{:03}", std::process::id() % 1000);
        let run_dir = std::env::temp_dir().join(format!("offing-autopilot-{run_id}"));
        let _ = std::fs::remove_dir_all(&run_dir);
        std::fs::create_dir_all(&run_dir).unwrap();
        let stdout = "tests passed";
        let proof_text =
            velella_ebb::validate::js::stringify(&sample_proof(&base, &head, stdout), 0);
        let files = vec![
            (PROOF_FILE.to_owned(), proof_text),
            (log_name(&digest(stdout)), stdout.to_owned()),
            (log_name(&digest("")), String::new()),
        ];
        let row = json!({
            "host": "https://github.com",
            "name": "example/service",
            "commit": base,
            "batch": 1,
            "status": "verified",
            "transitions": [],
            "run": run_id
        });
        save_campaign_proof(&run_dir.to_string_lossy(), &row, &files).unwrap();
        let mut state = json!({
            "schemaVersion": "offing.campaign-state.v1",
            "id": "node-upgrade",
            "asOf": "2026-11-27",
            "batching": {"size": 1, "concurrency": 1, "minGapMinutes": 0, "maxFailureRate": 0},
            "repositories": [row],
            "omissions": [],
            "checkedBatch": 1
        });
        let permissions = HostPermissions {
            campaign: "node-upgrade".into(),
            repositories: vec![Permission {
                host: "https://github.com".into(),
                name: "example/service".into(),
                base_branch: "main".into(),
                token_env: "OFFING_CAMPAIGN_TOKEN_GITHUB".into(),
                actor_id: 86.0,
            }],
        };
        let branch = campaign_branch("node-upgrade", &row);
        let pushed = Arc::new(Mutex::new(false));
        let created_body = Arc::new(Mutex::new(String::new()));
        let pushed_flag = pushed.clone();
        let body_slot = created_body.clone();
        let branch_for_transport = branch.clone();
        let head_for_transport = head.clone();
        let base_for_transport = base.clone();
        let transport: Arc<CampaignTransport> = Arc::new(move |url, request| {
            let parsed = url::Url::parse(url).unwrap();
            let path = parsed.path();
            if path == "/repos/example/service" {
                return Ok(json_response(json!({
                    "id": 7,
                    "full_name": "example/service",
                    "default_branch": "main",
                    "archived": false
                })));
            }
            if path == "/user" {
                return Ok(json_response(json!({"id": 86})));
            }
            if path == "/repos/example/service/branches/main" {
                return Ok(json_response(json!({
                    "name": "main",
                    "commit": {"sha": base_for_transport.clone()}
                })));
            }
            if path
                == format!(
                    "/repos/example/service/branches/{}",
                    encode_uri_component(&branch_for_transport)
                )
            {
                if !*pushed_flag.lock().unwrap() {
                    return Ok(HttpResponse::new(404));
                }
                return Ok(json_response(json!({
                    "name": branch_for_transport.clone(),
                    "commit": {"sha": head_for_transport.clone()}
                })));
            }
            if path == "/repos/example/service/pulls" && request.method == "GET" {
                return Ok(json_response(json!([])));
            }
            if path == "/repos/example/service/pulls" && request.method == "POST" {
                let fields: Value =
                    velella_ebb::validate::js::parse(request.body.as_deref().unwrap()).unwrap();
                assert_eq!(fields["title"], json!("Offing verified migration"));
                *body_slot.lock().unwrap() = fields["body"].as_str().unwrap().to_owned();
                return Ok(json_response(json!({"number": 18})));
            }
            if path == "/repos/example/service/pulls/18" && request.method == "GET" {
                let body = body_slot.lock().unwrap().clone();
                return Ok(json_response(json!({
                    "number": 18,
                    "body": body,
                    "user": {"id": 86},
                    "head": {"ref": branch_for_transport.clone(), "sha": head_for_transport.clone(), "repo": {"id": 7}},
                    "base": {"ref": "main", "repo": {"id": 7}},
                    "state": "open",
                    "merged": false
                })));
            }
            if path == format!("/repos/example/service/commits/{head_for_transport}/check-runs") {
                return Ok(json_response(json!({
                    "total_count": 1,
                    "check_runs": [{
                        "status": "completed",
                        "conclusion": "success",
                        "head_sha": head_for_transport.clone()
                    }]
                })));
            }
            if path == format!("/repos/example/service/commits/{head_for_transport}/status") {
                return Ok(json_response(json!({"state": "pending", "total_count": 0})));
            }
            if path == "/repos/example/service/pulls/18/reviews" {
                return Ok(json_response(
                    json!([{"user": {"id": 9}, "state": "APPROVED"}]),
                ));
            }
            if path == "/repos/example/service/pulls/18" && request.method == "PATCH" {
                return Ok(json_response(json!({"number": 18})));
            }
            Ok(HttpResponse::new(404))
        });
        let push_calls = Arc::new(Mutex::new(Vec::<(String, String, String, String)>::new()));
        let push_log = push_calls.clone();
        let push: Arc<PushFn> = Arc::new(
            move |_target: &HostTarget, checkout: &str, base: &str, head: &str, branch: &str| {
                push_log.lock().unwrap().push((
                    checkout.to_owned(),
                    base.to_owned(),
                    head.to_owned(),
                    branch.to_owned(),
                ));
                *pushed.lock().unwrap() = true;
                Ok(())
            },
        );
        let options = PublicationOptions {
            env: Some(json!({"OFFING_CAMPAIGN_TOKEN_GITHUB": "synthetic-token"})),
            request: Some(transport),
            wait: Some(Arc::new(|_| {})),
            now: Some(Arc::new(|| 1_795_827_600_000.0)),
            push: Some(push),
        };
        let save = |_: &Value| -> CoreResult<()> { Ok(()) };
        let result =
            manage_publication("publish", &mut state, &permissions, &save, true, &options).unwrap();
        assert_eq!(result.as_deref(), Some("Published batch 1."));
        assert_eq!(push_calls.lock().unwrap().len(), 1);
        assert_eq!(state["repositories"][0]["publication"]["number"], json!(18));
        assert_eq!(state["repositories"][0]["status"], json!("review"));
        assert_eq!(
            state["repositories"][0]["publication"]["proofSha256"]
                .as_str()
                .unwrap()
                .len(),
            64
        );

        let observed =
            manage_publication("refresh", &mut state, &permissions, &save, false, &options)
                .unwrap();
        assert!(observed.is_none());
        assert_eq!(
            state["repositories"][0]["publication"]["observed"]["checks"],
            json!("passed")
        );
        assert_eq!(
            state["repositories"][0]["publication"]["observed"]["review"],
            json!("approved")
        );
        assert_eq!(
            state["repositories"][0]["publication"]["observed"]["at"],
            json!("2026-11-28T01:00:00.000Z")
        );
        let _ = std::fs::remove_dir_all(&run_dir);
    }
}
