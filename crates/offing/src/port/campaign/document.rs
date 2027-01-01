//! Port of `src/campaign/document.ts`.

pub mod schema;

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::port::campaign::document::schema::{SchemaSet, first_error};
use crate::port::detectors::github_actions_matrix::{NodeKind, parse_document, to_js};
use crate::port::fleet_forecast::model::repository_key;
use crate::port::required::{CoreResult, JsError, js_number};
use crate::port::test_runners::files::read_runner_text;

const CAMPAIGN_SCHEMA: &str = include_str!("../../../../../schemas/campaign.v1.schema.json");
const STATE_SCHEMA: &str = include_str!("../../../../../schemas/campaign-state.v1.schema.json");

/// ```typescript
/// invalidCampaign(message: string): OffingError
/// ```
pub fn invalid_campaign(message: impl Into<String>) -> JsError {
    JsError::new("OffingError", message).with_code("invalid-argument")
}

/// ```typescript
/// isCanonicalTime(value: string): boolean
/// ```
pub fn is_canonical_time(value: &str) -> bool {
    if value.len() != 24 {
        return false;
    }
    match chrono::DateTime::parse_from_rfc3339(value) {
        Ok(instant) => {
            instant
                .with_timezone(&chrono::Utc)
                .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
                == value
        }
        Err(_) => false,
    }
}

fn campaign_validator() -> SchemaSet {
    SchemaSet::new(&[("campaign", CAMPAIGN_SCHEMA)])
}

fn state_validator() -> SchemaSet {
    SchemaSet::new(&[("campaign-state", STATE_SCHEMA)])
}

fn checked(
    value: Value,
    validators: &SchemaSet,
    schema_name: &str,
    label: &str,
) -> CoreResult<Value> {
    let root = validators
        .resolve_for_test(schema_name)
        .ok_or_else(|| JsError::error("Expected a packaged campaign schema."))?;
    if let Some(issue) = first_error(validators, root, &value, true) {
        let path = if issue.instance_path.is_empty() {
            "/".to_owned()
        } else {
            issue.instance_path
        };
        return Err(invalid_campaign(format!(
            "Invalid {label} at {path}: {}.",
            issue.message
        )));
    }
    Ok(value)
}

fn should_document_alias(node: &crate::port::detectors::github_actions_matrix::Node) -> bool {
    match &node.kind {
        NodeKind::Alias(_) => true,
        NodeKind::Map(entries) => entries
            .iter()
            .any(|entry| should_document_alias(&entry.key) || should_document_alias(&entry.value)),
        NodeKind::Seq(items) => items.iter().any(should_document_alias),
        NodeKind::Scalar(_) => false,
    }
}

fn read_input(file: &str, yaml: bool) -> CoreResult<Value> {
    let limit = Value::from((32 * 1024 * 1024) as i64);
    let text = read_runner_text(file, Some(&limit))?.ok_or_else(|| {
        invalid_campaign("Expected a readable, regular campaign input up to 32 MiB.")
    })?;
    if !yaml {
        return velella_ebb::validate::js::parse(&text)
            .map_err(|_| invalid_campaign("Expected a JSON input."));
    }
    let Some(document) = parse_document(&text) else {
        return Err(invalid_campaign(
            "Expected a campaign file in YAML or JSON without aliases.",
        ));
    };
    if should_document_alias(&document.contents) {
        return Err(invalid_campaign(
            "Expected a campaign file in YAML or JSON without aliases.",
        ));
    }
    let value = to_js(&document, &document.contents);
    if value.is_null() && !text.trim().is_empty() {
        return Err(invalid_campaign(
            "Expected a campaign file in YAML or JSON without aliases.",
        ));
    }
    Ok(value)
}

fn check_batching(batching: &Value) -> CoreResult<()> {
    let concurrency = batching
        .get("concurrency")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let size = batching.get("size").and_then(Value::as_f64).unwrap_or(0.0);
    if concurrency > size {
        return Err(invalid_campaign(
            "Campaign concurrency exceeds its batch size.",
        ));
    }
    Ok(())
}

fn status_text(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).unwrap_or("").to_owned()
}

fn check_history(repository: &Value) -> CoreResult<()> {
    let mut status = "queued".to_owned();
    let mut previous = String::new();
    let transitions = repository
        .get("transitions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for entry in transitions {
        if status_text(entry.get("from")) != status {
            return Err(invalid_campaign(
                "Campaign state has a discontinuous repository history.",
            ));
        }
        let at = status_text(entry.get("at"));
        if at < previous {
            return Err(invalid_campaign(
                "Campaign state history timestamps must be nondecreasing.",
            ));
        }
        status = status_text(entry.get("to"));
        previous = at;
    }
    if status != status_text(repository.get("status")) {
        return Err(invalid_campaign(
            "Campaign state status does not match its history.",
        ));
    }
    Ok(())
}

/// ```typescript
/// readCampaign(file: string): Promise<Campaign>
/// ```
pub fn read_campaign(file: &str) -> CoreResult<Value> {
    let validators = campaign_validator();
    let document = checked(read_input(file, true)?, &validators, "campaign", "campaign")?;
    check_batching(document.get("batching").unwrap_or(&Value::Null))?;
    if let Some(select) = document.get("select")
        && select.get("upgradeTarget").is_some()
        && let Some(target) = document.get("target")
        && let Some(upgrade_target) = select.get("upgradeTarget")
    {
        let runtime = status_text(upgrade_target.get("runtime"));
        let version = status_text(upgrade_target.get("version"));
        if status_text(target.get("runtime")) != runtime
            || status_text(target.get("version")) != version
        {
            return Err(invalid_campaign(
                "Campaign target differs from its upgrade selector.",
            ));
        }
    }
    Ok(document)
}

/// ```typescript
/// readCampaignState(file: string): Promise<CampaignState>
/// ```
pub fn read_campaign_state(file: &str) -> CoreResult<Value> {
    let validators = state_validator();
    let state = checked(
        read_input(file, false)?,
        &validators,
        "campaign-state",
        "campaign state",
    )?;
    if state.get("more").is_some() {
        return Err(invalid_campaign(
            "Campaign state must contain the complete saved document.",
        ));
    }
    check_batching(state.get("batching").unwrap_or(&Value::Null))?;
    let mut identities = std::collections::HashSet::new();
    let size = state
        .get("batching")
        .and_then(|batching| batching.get("size"))
        .and_then(Value::as_f64)
        .unwrap_or(1.0);
    let repositories = state
        .get("repositories")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (index, row) in repositories.iter().enumerate() {
        let identity = repository_key(
            row.get("host").and_then(Value::as_str).unwrap_or(""),
            row.get("name").and_then(Value::as_str).unwrap_or(""),
        );
        if !identities.insert(identity) {
            return Err(invalid_campaign("Campaign state repeats a repository."));
        }
        let batch = row.get("batch").and_then(Value::as_f64).unwrap_or(0.0);
        if batch != (index as f64 / size).floor() + 1.0 {
            return Err(invalid_campaign(
                "Campaign state has an inconsistent batch assignment.",
            ));
        }
        check_history(row)?;
        if let Some(publication) = row.get("publication")
            && publication.as_object().is_some()
        {
            let branch = publication
                .get("branch")
                .and_then(Value::as_str)
                .unwrap_or("");
            if branch != campaign_branch(state.get("id").and_then(Value::as_str).unwrap_or(""), row)
            {
                return Err(invalid_campaign(
                    "Campaign publication branch does not match its repository.",
                ));
            }
        }
    }
    for row in state
        .get("omissions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let identity = repository_key(
            row.get("host").and_then(Value::as_str).unwrap_or(""),
            row.get("name").and_then(Value::as_str).unwrap_or(""),
        );
        if !identities.insert(identity) {
            return Err(invalid_campaign("Campaign state repeats a repository."));
        }
    }
    Ok(state)
}

/// ```typescript
/// readCampaignFleet(file: string): Promise<unknown>
/// ```
pub fn read_campaign_fleet(file: &str) -> CoreResult<Value> {
    read_input(file, false)
}

/// ```typescript
/// campaignBranch(id: string, { host, name }: CampaignRepository): string
/// ```
pub fn campaign_branch(id: &str, row: &Value) -> String {
    let host = row.get("host").and_then(Value::as_str).unwrap_or("");
    let name = row.get("name").and_then(Value::as_str).unwrap_or("");
    let serialized = serde_json::to_string(&Value::Array(vec![
        Value::String(id.to_owned()),
        Value::String(host.to_owned()),
        Value::String(name.to_owned()),
    ]))
    .unwrap_or_default();
    let digest = format!("{:x}", Sha256::digest(serialized.as_bytes()));
    format!("offing-campaign/{}", &digest[..32])
}

/// ```typescript
/// publicationUrl(row: CampaignRepository): string | undefined
/// ```
pub fn publication_url(row: &Value) -> Option<String> {
    let publication = row.get("publication")?;
    let number = publication.get("number").and_then(Value::as_f64)?;
    if number == 0.0 || row.get("status").and_then(Value::as_str) == Some("verified") {
        return None;
    }
    let host = row.get("host").and_then(Value::as_str).unwrap_or("");
    let name = row.get("name").and_then(Value::as_str).unwrap_or("");
    let review = if host == "https://github.com" {
        "pull"
    } else {
        "-/merge_requests"
    };
    Some(format!("{host}/{name}/{review}/{}", js_number(number)))
}

impl SchemaSet {
    pub fn resolve_for_test(&self, name: &str) -> Option<&Value> {
        self.root(name)
    }
}
