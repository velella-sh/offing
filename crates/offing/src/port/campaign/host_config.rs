//! Port of `src/campaign/host-config.ts`.

use std::collections::HashMap;
use std::sync::OnceLock;

use fancy_regex::Regex as FancyRegex;
use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Map, Value};

use crate::port::agent_drivers::result::read_json_file;
use crate::port::campaign::document::invalid_campaign;
use crate::port::fleet::remote::{Url, gitlab_base, valid_repository_path};
use crate::port::fleet_forecast::model::repository_key;
use crate::port::required::CoreResult;

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn token_name_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"^OFFING_CAMPAIGN_TOKEN_[A-Z0-9_]+\z").unwrap())
}

fn branch_name_pattern() -> &'static FancyRegex {
    static PATTERN: OnceLock<FancyRegex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        FancyRegex::new(
            r"^(?!.*\.\.)(?!.*(?:\.lock|\.)(\z|/))[A-Za-z0-9_-][A-Za-z0-9_.-]*(?:/[A-Za-z0-9_-][A-Za-z0-9_.-]*)*\z",
        )
        .unwrap()
    })
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn exact_keys(object: &Map<String, Value>, keys: &[&str]) -> bool {
    object.len() == keys.len() && keys.iter().all(|key| object.contains_key(*key))
}

fn is_string_max(value: Option<&Value>, max: usize) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .filter(|text| utf16_len(text) <= max)
}

fn is_token(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .filter(|text| utf16_len(text) <= 128 && token_name_pattern().is_match(text))
}

fn is_branch(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str).and_then(|text| {
        (utf16_len(text) <= 255 && branch_name_pattern().is_match(text).unwrap_or(false))
            .then_some(text)
    })
}

fn is_actor(value: Option<&Value>) -> Option<f64> {
    let number = value.and_then(Value::as_f64)?;
    (number.is_finite() && number.fract() == 0.0 && number > 0.0 && number <= MAX_SAFE_INTEGER)
        .then_some(number)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Permission {
    pub host: String,
    pub name: String,
    pub base_branch: String,
    pub token_env: String,
    pub actor_id: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HostPermissions {
    pub campaign: String,
    pub repositories: Vec<Permission>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OperationsPermission {
    pub campaign: String,
    pub repository: String,
    pub token_env: String,
    pub actor_id: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HostTarget {
    pub repo: String,
    pub base_branch: String,
    pub gitlab: bool,
    pub origin: Url,
    pub token: String,
    pub actor_id: f64,
}

impl HostTarget {
    /// The object shape `createCampaignBranch` in `host_git` consumes.
    pub fn to_value(&self) -> Value {
        let mut object = Map::new();
        object.insert("repo".into(), Value::String(self.repo.clone()));
        object.insert("baseBranch".into(), Value::String(self.base_branch.clone()));
        object.insert("gitlab".into(), Value::Bool(self.gitlab));
        object.insert("origin".into(), Value::String(self.origin.href()));
        object.insert("token".into(), Value::String(self.token.clone()));
        object.insert(
            "actorId".into(),
            velella_ebb::validate::js::number(self.actor_id),
        );
        Value::Object(object)
    }
}

pub type ApprovedTargets = IndexMap<String, HostTarget>;

fn parse_permission(value: &Value) -> Option<Permission> {
    let object = value.as_object()?;
    if !exact_keys(
        object,
        &["host", "name", "baseBranch", "tokenEnv", "actorId"],
    ) {
        return None;
    }
    let host = is_string_max(object.get("host"), 160)?.to_owned();
    let name = is_string_max(object.get("name"), 512)?;
    if !valid_repository_path(name) {
        return None;
    }
    let base_branch = is_branch(object.get("baseBranch"))?.to_owned();
    let token_env = is_token(object.get("tokenEnv"))?.to_owned();
    let actor_id = is_actor(object.get("actorId"))?;
    Some(Permission {
        host,
        name: name.to_owned(),
        base_branch,
        token_env,
        actor_id,
    })
}

fn parse_host_permissions(value: &Value) -> Option<HostPermissions> {
    let object = value.as_object()?;
    if !exact_keys(object, &["campaign", "repositories"]) {
        return None;
    }
    let campaign = object.get("campaign")?.as_str()?.to_owned();
    let repositories = object.get("repositories")?.as_array()?;
    if repositories.is_empty() || repositories.len() > 1000 {
        return None;
    }
    let repositories = repositories
        .iter()
        .map(parse_permission)
        .collect::<Option<Vec<_>>>()?;
    Some(HostPermissions {
        campaign,
        repositories,
    })
}

fn parse_operations_permission(value: &Value) -> Option<OperationsPermission> {
    let object = value.as_object()?;
    if !exact_keys(object, &["campaign", "repository", "tokenEnv", "actorId"]) {
        return None;
    }
    let campaign = object.get("campaign")?.as_str()?.to_owned();
    let repository = is_string_max(object.get("repository"), 512)?;
    if !valid_repository_path(repository) || repository.split('/').count() != 2 {
        return None;
    }
    let token_env = is_token(object.get("tokenEnv"))?.to_owned();
    let actor_id = is_actor(object.get("actorId"))?;
    Some(OperationsPermission {
        campaign,
        repository: repository.to_owned(),
        token_env,
        actor_id,
    })
}

/// ```typescript
/// campaignTokenNames(env: NodeJS.ProcessEnv): string[]
/// ```
pub fn campaign_token_names(env: &Value) -> Vec<String> {
    let Some(object) = env.as_object() else {
        return Vec::new();
    };
    object
        .keys()
        .filter(|key| token_name_pattern().is_match(&key.to_uppercase()))
        .cloned()
        .collect()
}

/// ```typescript
/// readHostPermissions(file: string): Promise<HostPermissions>
/// ```
pub fn read_host_permissions(file: &str) -> CoreResult<HostPermissions> {
    let value = read_json_file(file, 1024.0 * 1024.0).ok();
    value
        .as_ref()
        .and_then(parse_host_permissions)
        .ok_or_else(|| {
            invalid_campaign(
                "Expected campaign host permissions with an exact repository, base branch and token name.",
            )
        })
}

/// ```typescript
/// readOperationsPermission(file: string)
/// ```
pub fn read_operations_permission(file: &str) -> CoreResult<OperationsPermission> {
    let value = read_json_file(file, 1024.0 * 1024.0).ok();
    value
        .as_ref()
        .and_then(parse_operations_permission)
        .ok_or_else(|| {
            invalid_campaign(
                "Expected a campaign, GitHub operations repository, actor and token name.",
            )
        })
}

/// ```typescript
/// campaignCredential(env: NodeJS.ProcessEnv, name: string): string
/// ```
pub fn campaign_credential(env: &Value, name: &str) -> CoreResult<String> {
    let value = env.get(name);
    let valid = value.and_then(Value::as_str).filter(|text| {
        !text.is_empty()
            && utf16_len(text) <= 1024
            && text.bytes().all(|byte| (0x21..=0x7e).contains(&byte))
    });
    match valid {
        Some(token) => Ok(token.to_owned()),
        None => Err(invalid_campaign(
            "A configured campaign host token is unavailable.",
        )),
    }
}

/// ```typescript
/// repositoryOrigin(value: string): URL
/// ```
pub fn repository_origin(value: &str) -> CoreResult<Url> {
    let error = || invalid_campaign("Expected an exact fleet origin for the campaign host.");
    let origin = gitlab_base(value).map_err(|_| error())?;
    let href = origin.href();
    if href.strip_suffix('/').unwrap_or(&href) != value || origin.pathname.contains('%') {
        return Err(error());
    }
    Ok(origin)
}

/// ```typescript
/// approvedTargets(state: CampaignState, permissions: HostPermissions, env: NodeJS.ProcessEnv)
/// ```
pub fn approved_targets(
    state: &Value,
    permissions: &HostPermissions,
    env: &Value,
) -> CoreResult<ApprovedTargets> {
    if state.get("id").and_then(Value::as_str) != Some(permissions.campaign.as_str()) {
        return Err(invalid_campaign(
            "Host permissions do not match this campaign.",
        ));
    }
    let repositories = state
        .get("repositories")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut by_identity: HashMap<String, Value> = HashMap::new();
    for row in &repositories {
        let host = row.get("host").and_then(Value::as_str).unwrap_or("");
        let name = row.get("name").and_then(Value::as_str).unwrap_or("");
        by_identity.insert(repository_key(host, name), row.clone());
    }
    let mut targets: ApprovedTargets = IndexMap::new();
    let mut credential_origins: HashMap<String, String> = HashMap::new();
    for permission in &permissions.repositories {
        let key = repository_key(&permission.host, &permission.name);
        let Some(repo) = by_identity.get(&key) else {
            return Err(invalid_campaign(
                "Host permissions must name distinct repositories already selected by the campaign.",
            ));
        };
        let repo_host = repo.get("host").and_then(Value::as_str);
        let repo_name = repo.get("name").and_then(Value::as_str);
        if repo_host != Some(permission.host.as_str())
            || repo_name != Some(permission.name.as_str())
            || targets.contains_key(&key)
        {
            return Err(invalid_campaign(
                "Host permissions must name distinct repositories already selected by the campaign.",
            ));
        }
        let origin = repository_origin(&permission.host)?;
        let gitlab = origin.hostname() != "github.com";
        if !gitlab
            && (origin.href() != "https://github.com/" || permission.name.split('/').count() != 2)
        {
            return Err(invalid_campaign(
                "GitHub campaign repositories require github.com and an owner/name pair.",
            ));
        }
        let token = campaign_credential(env, &permission.token_env)?;
        if let Some(existing) = credential_origins.get(&token)
            && existing != &permission.host
        {
            return Err(invalid_campaign(
                "A campaign token can only be sent to its approved origin.",
            ));
        }
        credential_origins.insert(token.clone(), permission.host.clone());
        targets.insert(
            key,
            HostTarget {
                repo: permission.name.clone(),
                base_branch: permission.base_branch.clone(),
                gitlab,
                origin,
                token,
                actor_id: permission.actor_id,
            },
        );
    }
    Ok(targets)
}

pub(crate) fn process_environment() -> Value {
    Value::Object(
        std::env::vars()
            .map(|(key, value)| (key, Value::String(value)))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use serde_json::json;

    use super::*;

    fn temp_file(contents: &str) -> String {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "offing-host-config-{}-{}.json",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::write(&path, contents).unwrap();
        path.to_string_lossy().into_owned()
    }

    fn valid_permissions() -> Value {
        json!({
            "campaign": "node-upgrade",
            "repositories": [{
                "host": "https://github.com",
                "name": "example/service",
                "baseBranch": "main",
                "tokenEnv": "OFFING_CAMPAIGN_TOKEN_GITHUB",
                "actorId": 86
            }]
        })
    }

    fn state() -> Value {
        json!({
            "id": "node-upgrade",
            "repositories": [{
                "host": "https://github.com",
                "name": "example/service"
            }]
        })
    }

    #[test]
    fn token_names_match_case_insensitively_and_preserve_order() {
        let env = json!({
            "OFFING_CAMPAIGN_TOKEN_A": "a",
            "offing_campaign_token_b": "b",
            "OFFING_CAMPAIGN_TOKEN_": "no",
            "OTHER": "x"
        });
        assert_eq!(
            campaign_token_names(&env),
            vec![
                "OFFING_CAMPAIGN_TOKEN_A".to_owned(),
                "offing_campaign_token_b".to_owned()
            ]
        );
    }

    #[test]
    fn permissions_validate_files_and_reject_extra_or_invalid_fields() {
        let permissions =
            read_host_permissions(&temp_file(&valid_permissions().to_string())).unwrap();
        assert_eq!(permissions.campaign, "node-upgrade");
        assert_eq!(permissions.repositories.len(), 1);
        let mut invalid = valid_permissions();
        invalid["repositories"][0]["baseBranch"] = json!("bad..branch");
        let error = read_host_permissions(&temp_file(&invalid.to_string())).unwrap_err();
        assert_eq!(
            error.message,
            "Expected campaign host permissions with an exact repository, base branch and token name."
        );
        let error = read_host_permissions("/nonexistent/campaign-hosts.json").unwrap_err();
        assert_eq!(
            error.message,
            "Expected campaign host permissions with an exact repository, base branch and token name."
        );
        let operations = json!({
            "campaign": "node-upgrade",
            "repository": "example/operations",
            "tokenEnv": "OFFING_CAMPAIGN_TOKEN_OPS",
            "actorId": 7
        });
        assert_eq!(
            read_operations_permission(&temp_file(&operations.to_string()))
                .unwrap()
                .repository,
            "example/operations"
        );
        let mut nested = operations.clone();
        nested["repository"] = json!("example/operations/extra");
        assert!(read_operations_permission(&temp_file(&nested.to_string())).is_err());
    }

    #[test]
    fn credential_rejects_missing_control_and_oversized_tokens() {
        let env = json!({
            "GOOD": "abc-123_!",
            "CONTROL": "bad\ntoken",
            "LONG": "a".repeat(1025)
        });
        assert_eq!(campaign_credential(&env, "GOOD").unwrap(), "abc-123_!");
        for name in ["MISSING", "CONTROL", "LONG"] {
            assert_eq!(
                campaign_credential(&env, name).unwrap_err().message,
                "A configured campaign host token is unavailable."
            );
        }
    }

    #[test]
    fn approved_targets_checks_scope_tokens_and_github_shape() {
        let permissions = parse_host_permissions(&valid_permissions()).unwrap();
        let env = json!({"OFFING_CAMPAIGN_TOKEN_GITHUB": "token"});
        let targets = approved_targets(&state(), &permissions, &env).unwrap();
        let target = targets
            .get(&repository_key("https://github.com", "example/service"))
            .unwrap();
        assert!(!target.gitlab);
        assert_eq!(target.actor_id, 86.0);
        assert_eq!(target.origin.href(), "https://github.com/");

        let mut wrong_campaign = valid_permissions();
        wrong_campaign["campaign"] = json!("other");
        let error = approved_targets(
            &state(),
            &parse_host_permissions(&wrong_campaign).unwrap(),
            &env,
        )
        .unwrap_err();
        assert_eq!(
            error.message,
            "Host permissions do not match this campaign."
        );

        let mut wrong_name = state();
        wrong_name["repositories"][0]["name"] = json!("example/other");
        let error = approved_targets(&wrong_name, &permissions, &env).unwrap_err();
        assert_eq!(
            error.message,
            "Host permissions must name distinct repositories already selected by the campaign."
        );

        let gitlab = json!({
            "campaign": "node-upgrade",
            "repositories": [{
                "host": "https://gitlab.example.test",
                "name": "group/service",
                "baseBranch": "main",
                "tokenEnv": "OFFING_CAMPAIGN_TOKEN_GL",
                "actorId": 2
            }]
        });
        let gitlab_state = json!({
            "id": "node-upgrade",
            "repositories": [{
                "host": "https://gitlab.example.test",
                "name": "group/service"
            }]
        });
        let env = json!({"OFFING_CAMPAIGN_TOKEN_GL": "gl-token"});
        let targets = approved_targets(
            &gitlab_state,
            &parse_host_permissions(&gitlab).unwrap(),
            &env,
        )
        .unwrap();
        assert!(targets.values().next().unwrap().gitlab);
    }

    #[test]
    fn repository_origin_requires_exact_unencoded_origin() {
        assert_eq!(
            repository_origin("https://gitlab.example.test")
                .unwrap()
                .href(),
            "https://gitlab.example.test/"
        );
        for value in [
            "https://gitlab.example.test/",
            "https://gitlab.example.test/group%20x",
            "http://gitlab.example.test",
        ] {
            let error = repository_origin(value).unwrap_err();
            assert_eq!(
                error.message,
                "Expected an exact fleet origin for the campaign host."
            );
        }
    }
}
