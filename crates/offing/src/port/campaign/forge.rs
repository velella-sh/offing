//! Port of `src/campaign/forge.ts`.

use std::collections::HashMap;

use serde_json::{Map, Value};

use crate::port::campaign::document::invalid_campaign;
use crate::port::campaign::host_config::HostTarget;
use crate::port::campaign::host_http::{
    CampaignHttp, HostHttpOptions, RequestOptions, encode_uri_component,
};
use crate::port::fleet::remote::forge_api;
use crate::port::proof::document::digest;
use crate::port::required::{CoreResult, JsError, js_string};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lifecycle {
    Review,
    Merged,
    Closed,
}

impl Lifecycle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Review => "review",
            Self::Merged => "merged",
            Self::Closed => "closed",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestIdentity {
    pub branch: String,
    pub base_branch: String,
    pub head: String,
    pub body_sha256: String,
}

impl RequestIdentity {
    pub fn from_value(value: &Value) -> Self {
        let text = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned()
        };
        Self {
            branch: text("branch"),
            base_branch: text("baseBranch"),
            head: text("head"),
            body_sha256: text("bodySha256"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForgeRequest {
    pub status: Lifecycle,
    pub found: Value,
}

fn invalid_response() -> crate::port::required::JsError {
    invalid_campaign("Campaign host response lacked required fields.")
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

/// ```typescript
/// record(value: unknown): RecordValue
/// ```
pub fn record(value: &Value) -> CoreResult<&Map<String, Value>> {
    value.as_object().ok_or_else(invalid_response)
}

/// ```typescript
/// items(value: unknown): RecordValue[]
/// ```
pub fn items(value: &Value) -> CoreResult<Vec<Value>> {
    let array = value
        .as_array()
        .filter(|array| array.len() <= 100)
        .ok_or_else(|| invalid_campaign("Campaign host returned an invalid page."))?;
    array
        .iter()
        .map(|item| record(item).map(|_| item.clone()))
        .collect()
}

/// ```typescript
/// id(value: unknown): number
/// ```
pub fn id(value: &Value) -> CoreResult<f64> {
    value
        .as_f64()
        .filter(|number| {
            number.is_finite()
                && number.fract() == 0.0
                && *number >= 1.0
                && *number <= 9_007_199_254_740_991.0
        })
        .ok_or_else(|| invalid_campaign("Campaign host response lacked a safe numeric identifier."))
}

fn same_number(value: Option<&Value>, expected: f64) -> bool {
    value.and_then(Value::as_f64) == Some(expected)
}

/// ```typescript
/// matchesGitHub(found: RecordValue, expected: RequestIdentity, projectId: number)
/// ```
pub fn matches_git_hub(
    found: &Value,
    expected: &RequestIdentity,
    project_id: f64,
) -> CoreResult<bool> {
    let found = record(found)?;
    let head = record(found.get("head").unwrap_or(&Value::Null))?;
    let base = record(found.get("base").unwrap_or(&Value::Null))?;
    if head.get("ref").and_then(Value::as_str) != Some(expected.branch.as_str())
        || base.get("ref").and_then(Value::as_str) != Some(expected.base_branch.as_str())
        || head.get("sha").and_then(Value::as_str) != Some(expected.head.as_str())
    {
        return Ok(false);
    }
    let head_repo = record(head.get("repo").unwrap_or(&Value::Null))?;
    if !same_number(head_repo.get("id"), project_id) {
        return Ok(false);
    }
    let base_repo = record(base.get("repo").unwrap_or(&Value::Null))?;
    Ok(same_number(base_repo.get("id"), project_id))
}

/// ```typescript
/// matchesGitLab(found: RecordValue, expected: RequestIdentity, projectId: number)
/// ```
pub fn matches_git_lab(found: &Value, expected: &RequestIdentity, project_id: f64) -> bool {
    let Some(found) = found.as_object() else {
        return false;
    };
    same_number(found.get("source_project_id"), project_id)
        && same_number(found.get("target_project_id"), project_id)
        && found.get("source_branch").and_then(Value::as_str) == Some(expected.branch.as_str())
        && found.get("target_branch").and_then(Value::as_str) == Some(expected.base_branch.as_str())
        && found.get("sha").and_then(Value::as_str) == Some(expected.head.as_str())
}

/// ```typescript
/// lifecycle(found: RecordValue, gitlab: boolean): Lifecycle
/// ```
pub fn lifecycle(found: &Value, gitlab: bool) -> CoreResult<Lifecycle> {
    let found = record(found)?;
    if found.get("state").and_then(Value::as_str) == Some("merged")
        || (!gitlab && found.get("merged").and_then(Value::as_bool) == Some(true))
    {
        return Ok(Lifecycle::Merged);
    }
    if found.get("state").and_then(Value::as_str) == Some(if gitlab { "opened" } else { "open" }) {
        return Ok(Lifecycle::Review);
    }
    if found.get("state").and_then(Value::as_str) == Some("closed") {
        return Ok(Lifecycle::Closed);
    }
    Err(invalid_campaign(
        "Campaign host returned an unrecognized request state.",
    ))
}

/// ```typescript
/// matchingBody(body: unknown, { branch, bodySha256 }: RequestIdentity): boolean
/// ```
pub fn matching_body(body: Option<&Value>, expected: &RequestIdentity) -> bool {
    let Some(body) = body.and_then(Value::as_str) else {
        return false;
    };
    let key: String = expected
        .branch
        .chars()
        .skip("offing-campaign/".chars().count())
        .collect();
    let marker = format!("<!-- offing-campaign:{key} -->");
    body.split('\n').any(|line| line == marker) && digest(body) == expected.body_sha256
}

pub struct CampaignForge {
    http: CampaignHttp,
    target: HostTarget,
    path: String,
    project_id: f64,
    pub requests: String,
}

impl CampaignForge {
    pub fn new(
        http: CampaignHttp,
        target: HostTarget,
        path: impl Into<String>,
        project_id: f64,
    ) -> Self {
        let path = path.into();
        let requests = format!(
            "{}{}",
            path,
            if target.gitlab {
                "/merge_requests"
            } else {
                "/pulls"
            }
        );
        Self {
            http,
            target,
            path,
            project_id,
            requests,
        }
    }

    pub fn branch(&self, name: &str) -> CoreResult<Option<String>> {
        let gitlab = self.target.gitlab;
        let route = if gitlab {
            "/repository/branches/"
        } else {
            "/branches/"
        };
        let endpoint = format!("{}{}{}", self.path, route, encode_uri_component(name));
        let value = self.http.request(
            &endpoint,
            RequestOptions {
                absent: true,
                ..Default::default()
            },
        )?;
        let Some(value) = value else {
            return Ok(None);
        };
        let found = record(&value)?;
        let commit = record(found.get("commit").unwrap_or(&Value::Null))?;
        let head = commit
            .get(if gitlab { "id" } else { "sha" })
            .and_then(Value::as_str);
        if found.get("name").and_then(Value::as_str) != Some(name) || head.is_none() {
            return Err(invalid_campaign(
                "Campaign host response did not identify the requested branch.",
            ));
        }
        Ok(head.map(str::to_owned))
    }

    pub fn request(&self, number: f64, expected: &RequestIdentity) -> CoreResult<ForgeRequest> {
        let endpoint = format!(
            "{}/{}",
            self.requests,
            crate::port::required::js_number(number)
        );
        let value = self.http.get(&endpoint)?.unwrap_or(Value::Null);
        let found = record(&value)?;
        let gitlab = self.target.gitlab;
        let matches = if gitlab {
            matches_git_lab(&value, expected, self.project_id)
        } else {
            matches_git_hub(&value, expected, self.project_id)?
        };
        let ownership = || {
            invalid_campaign(
                "Campaign request ownership, verified head or proof changed. Review it manually.",
            )
        };
        if !matches {
            return Err(ownership());
        }
        let number_key = if gitlab { "iid" } else { "number" };
        if !same_number(found.get(number_key), number) {
            return Err(ownership());
        }
        let author_key = if gitlab { "author" } else { "user" };
        let author = record(found.get(author_key).unwrap_or(&Value::Null))?;
        if !same_number(author.get("id"), self.target.actor_id) {
            return Err(ownership());
        }
        let body = found.get(if gitlab { "description" } else { "body" });
        if !matching_body(body, expected) {
            return Err(ownership());
        }
        Ok(ForgeRequest {
            status: lifecycle(&value, gitlab)?,
            found: value,
        })
    }

    pub fn find(&self, branch: &str) -> CoreResult<Option<f64>> {
        let gitlab = self.target.gitlab;
        let mut query = url::form_urlencoded::Serializer::new(String::new());
        if gitlab {
            query.append_pair("source_branch", branch);
            query.append_pair("scope", "all");
            query.append_pair("per_page", "2");
        } else {
            let owner = self.target.repo.split('/').next().unwrap_or("");
            query.append_pair("head", &format!("{owner}:{branch}"));
            query.append_pair("state", "all");
            query.append_pair("per_page", "2");
        }
        let endpoint = format!("{}?{}", self.requests, query.finish());
        let value = self.http.get(&endpoint)?.unwrap_or(Value::Null);
        let matches = items(&value)?;
        if matches.len() > 1 {
            return Err(invalid_campaign(
                "Campaign branch has multiple review requests. Review it manually.",
            ));
        }
        match matches.first() {
            Some(found) => {
                let key = if gitlab { "iid" } else { "number" };
                Ok(Some(id(found.get(key).unwrap_or(&Value::Null))?))
            }
            None => Ok(None),
        }
    }

    pub fn create(&self, expected: &RequestIdentity, title: &str, body: &str) -> CoreResult<f64> {
        let gitlab = self.target.gitlab;
        let mut fields = Map::new();
        if gitlab {
            fields.insert(
                "source_branch".into(),
                Value::String(expected.branch.clone()),
            );
            fields.insert(
                "target_branch".into(),
                Value::String(expected.base_branch.clone()),
            );
            fields.insert("title".into(), Value::String(title.to_owned()));
            fields.insert("description".into(), Value::String(body.to_owned()));
        } else {
            fields.insert("head".into(), Value::String(expected.branch.clone()));
            fields.insert("base".into(), Value::String(expected.base_branch.clone()));
            fields.insert("title".into(), Value::String(title.to_owned()));
            fields.insert("body".into(), Value::String(body.to_owned()));
        }
        let value = self
            .http
            .request(
                &self.requests,
                RequestOptions {
                    method: Some("POST".into()),
                    body: Some(Value::Object(fields)),
                    ..Default::default()
                },
            )?
            .unwrap_or(Value::Null);
        let response = record(&value)?;
        id(response
            .get(if gitlab { "iid" } else { "number" })
            .unwrap_or(&Value::Null))
    }

    pub fn close(&self, number: f64) -> CoreResult<()> {
        let endpoint = format!(
            "{}/{}",
            self.requests,
            crate::port::required::js_number(number)
        );
        let mut body = Map::new();
        if self.target.gitlab {
            body.insert("state_event".into(), Value::String("close".into()));
        } else {
            body.insert("state".into(), Value::String("closed".into()));
        }
        self.http.request(
            &endpoint,
            RequestOptions {
                method: Some(if self.target.gitlab { "PUT" } else { "PATCH" }.into()),
                body: Some(Value::Object(body)),
                ..Default::default()
            },
        )?;
        Ok(())
    }

    pub fn signals(&self, number: f64, head: &str, found: &Value) -> CoreResult<Value> {
        let route = format!(
            "{}/{}",
            self.requests,
            crate::port::required::js_number(number)
        );
        if self.target.gitlab {
            let approvals = self.http.request(
                &format!("{route}/approvals"),
                RequestOptions {
                    unavailable: true,
                    ..Default::default()
                },
            )?;
            let approved = match approvals {
                None => None,
                Some(value) => record(&value)?.get("approved").cloned(),
            };
            return gitlab_signals(head, found, approved.as_ref());
        }
        let requests = vec![
            (
                format!(
                    "{}/commits/{head}/check-runs?filter=latest&per_page=100",
                    self.path
                ),
                RequestOptions::default(),
            ),
            (
                format!("{}/commits/{head}/status", self.path),
                RequestOptions::default(),
            ),
            (
                format!("{route}/reviews?per_page=100"),
                RequestOptions::default(),
            ),
        ];
        let answers = self.http.request_all(&requests)?;
        let mut answers = answers.into_iter();
        let mut next = || -> CoreResult<Value> {
            Ok(answers
                .next()
                .ok_or_else(|| JsError::error("missing forge response"))?
                .unwrap_or(Value::Null))
        };
        let checks = next()?;
        let statuses = next()?;
        let reviews = next()?;
        let mut signals = Map::new();
        signals.insert(
            "checks".into(),
            Value::String(github_checks(&checks, &statuses, head)?.to_owned()),
        );
        signals.insert(
            "review".into(),
            Value::String(github_review(&items(&reviews)?)?.to_owned()),
        );
        Ok(Value::Object(signals))
    }
}

/// ```typescript
/// openForge(target: HostTarget, options: HostHttpOptions)
/// ```
pub fn open_forge(target: &HostTarget, options: HostHttpOptions) -> CoreResult<CampaignForge> {
    let headers = if target.gitlab {
        vec![("private-token".to_owned(), target.token.clone())]
    } else {
        vec![
            (
                "authorization".to_owned(),
                format!("Bearer {}", target.token),
            ),
            ("x-github-api-version".to_owned(), "2022-11-28".to_owned()),
        ]
    };
    let base = forge_api(target.gitlab, &target.origin);
    let http = CampaignHttp::new(base.href().as_str(), headers, options)?;
    let path = if target.gitlab {
        format!("projects/{}", encode_uri_component(&target.repo))
    } else {
        format!("repos/{}", target.repo)
    };
    let identity_value = http.get(&path)?.unwrap_or(Value::Null);
    let identity = record(&identity_value)?;
    let name = identity
        .get(if target.gitlab {
            "path_with_namespace"
        } else {
            "full_name"
        })
        .and_then(Value::as_str);
    if name != Some(target.repo.as_str())
        || identity.get("archived").and_then(Value::as_bool) != Some(false)
        || identity.get("default_branch").and_then(Value::as_str)
            != Some(target.base_branch.as_str())
        || identity.get("disabled").and_then(Value::as_bool) == Some(true)
        || identity.get("pending_delete").and_then(Value::as_bool) == Some(true)
    {
        return Err(invalid_campaign(
            "Campaign repository identity or default branch differs from its approved scope.",
        ));
    }
    let user_value = http.get("user")?.unwrap_or(Value::Null);
    let actor = id(record(&user_value)?.get("id").unwrap_or(&Value::Null))?;
    if actor != target.actor_id {
        return Err(invalid_campaign(
            "Campaign token does not authenticate as its approved actor.",
        ));
    }
    let project_id = id(identity.get("id").unwrap_or(&Value::Null))?;
    Ok(CampaignForge::new(http, target.clone(), path, project_id))
}

/// ```typescript
/// gitlabSignals(head: string, found: RecordValue, approved: unknown)
/// ```
pub fn gitlab_signals(head: &str, found: &Value, approved: Option<&Value>) -> CoreResult<Value> {
    let pipeline = match found.get("head_pipeline").filter(|value| js_truthy(value)) {
        Some(value) => Some(record(value)?),
        None => None,
    };
    let status = pipeline.and_then(|pipeline| {
        (pipeline.get("sha").and_then(Value::as_str) == Some(head))
            .then(|| pipeline.get("status").cloned())
            .flatten()
    });
    let review = match approved {
        Some(Value::Bool(true)) => "approved",
        Some(Value::Bool(false)) => "pending",
        _ => "unknown",
    };
    let mut signals = Map::new();
    signals.insert(
        "checks".into(),
        Value::String(gitlab_checks(status.as_ref()).to_owned()),
    );
    signals.insert("review".into(), Value::String(review.to_owned()));
    Ok(Value::Object(signals))
}

/// ```typescript
/// gitlabChecks(state: unknown)
/// ```
pub fn gitlab_checks(state: Option<&Value>) -> &'static str {
    let text = js_string(state);
    match text.as_str() {
        "success" => "passed",
        "failed" | "canceled" => "failed",
        "created"
        | "pending"
        | "running"
        | "preparing"
        | "waiting_for_resource"
        | "scheduled"
        | "manual" => "pending",
        _ => "unknown",
    }
}

/// ```typescript
/// githubReview(reviews: RecordValue[]): Observation["review"]
/// ```
pub fn github_review(reviews: &[Value]) -> CoreResult<&'static str> {
    if reviews.len() == 100 {
        return Ok("unknown");
    }
    let mut latest = HashMap::<u64, String>::new();
    for review in reviews {
        let review = record(review)?;
        let Some(state) = review.get("state").and_then(Value::as_str) else {
            continue;
        };
        if ["APPROVED", "CHANGES_REQUESTED", "DISMISSED"].contains(&state) {
            let user = record(review.get("user").unwrap_or(&Value::Null))?;
            let user_id = id(user.get("id").unwrap_or(&Value::Null))?;
            latest.insert(user_id as u64, state.to_owned());
        }
    }
    let decisions: Vec<&str> = latest.values().map(String::as_str).collect();
    if decisions.contains(&"CHANGES_REQUESTED") {
        return Ok("changes-requested");
    }
    if decisions.contains(&"APPROVED") {
        return Ok("approved");
    }
    Ok("pending")
}

/// ```typescript
/// githubChecks(checks: RecordValue, statuses: RecordValue, head: string): Observation["checks"]
/// ```
pub fn github_checks(checks: &Value, statuses: &Value, head: &str) -> CoreResult<&'static str> {
    let checks = record(checks)?;
    let statuses = record(statuses)?;
    let runs = items(checks.get("check_runs").unwrap_or(&Value::Null))?;
    let total_count = checks.get("total_count").and_then(Value::as_f64);
    let count = statuses.get("total_count").and_then(Value::as_f64);
    if total_count != Some(runs.len() as f64)
        || runs
            .iter()
            .any(|run| run.get("head_sha").and_then(Value::as_str) != Some(head))
        || count.is_none()
    {
        return Ok("unknown");
    }
    let count = count.unwrap();
    let completed: Vec<&Value> = runs
        .iter()
        .filter(|run| run.get("status").and_then(Value::as_str) == Some("completed"))
        .collect();
    let state = statuses.get("state");
    let state_text = js_string(state);
    if (count > 0.0 && matches!(state_text.as_str(), "error" | "failure"))
        || completed.iter().any(|run| {
            !matches!(
                js_string(run.get("conclusion")).as_str(),
                "success" | "neutral" | "skipped"
            )
        })
    {
        return Ok("failed");
    }
    if completed.len() != runs.len()
        || (count > 0.0 && state.and_then(Value::as_str) == Some("pending"))
    {
        return Ok("pending");
    }
    if !runs.is_empty() || (count > 0.0 && state.and_then(Value::as_str) == Some("success")) {
        return Ok("passed");
    }
    Ok("unknown")
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use serde_json::json;

    use crate::port::fleet::http::{HttpResponse, WaitFn};

    use super::*;
    use crate::port::campaign::host_config::repository_origin;

    fn json_response(value: Value) -> HttpResponse {
        HttpResponse::new(200).body(velella_ebb::validate::js::stringify(&value, 0).into_bytes())
    }

    fn target(gitlab: bool) -> HostTarget {
        HostTarget {
            repo: if gitlab {
                "group/service".into()
            } else {
                "example/service".into()
            },
            base_branch: "main".into(),
            gitlab,
            origin: repository_origin(if gitlab {
                "https://gitlab.example.test"
            } else {
                "https://github.com"
            })
            .unwrap(),
            token: "token".into(),
            actor_id: 86.0,
        }
    }

    #[test]
    fn lifecycle_maps_github_and_gitlab_states() {
        assert_eq!(
            lifecycle(&json!({"state": "open"}), false).unwrap(),
            Lifecycle::Review
        );
        assert_eq!(
            lifecycle(&json!({"state": "opened"}), true).unwrap(),
            Lifecycle::Review
        );
        assert_eq!(
            lifecycle(&json!({"state": "closed", "merged": true}), false).unwrap(),
            Lifecycle::Merged
        );
        assert_eq!(
            lifecycle(&json!({"state": "closed"}), false).unwrap(),
            Lifecycle::Closed
        );
        assert_eq!(
            lifecycle(&json!({"state": "weird"}), false)
                .unwrap_err()
                .message,
            "Campaign host returned an unrecognized request state."
        );
    }

    #[test]
    fn matching_body_requires_marker_line_and_digest() {
        let identity = RequestIdentity {
            branch: "offing-campaign/abcdef".into(),
            base_branch: "main".into(),
            head: "b".repeat(40),
            body_sha256: digest("line\n<!-- offing-campaign:abcdef -->"),
        };
        assert!(matching_body(
            Some(&json!("line\n<!-- offing-campaign:abcdef -->")),
            &identity
        ));
        assert!(!matching_body(
            Some(&json!("x <!-- offing-campaign:abcdef -->")),
            &identity
        ));
        assert!(!matching_body(Some(&Value::Null), &identity));
    }

    #[test]
    fn github_checks_and_review_follow_edge_cases() {
        let head = "b".repeat(40);
        let passed = github_checks(
            &json!({
                "total_count": 1,
                "check_runs": [{"status": "completed", "conclusion": "success", "head_sha": head}]
            }),
            &json!({"total_count": 0, "state": "pending"}),
            &head,
        )
        .unwrap();
        assert_eq!(passed, "passed");
        let failed = github_checks(
            &json!({
                "total_count": 1,
                "check_runs": [{"status": "completed", "conclusion": "failure", "head_sha": head}]
            }),
            &json!({"total_count": 0, "state": "pending"}),
            &head,
        )
        .unwrap();
        assert_eq!(failed, "failed");
        let pending = github_checks(
            &json!({
                "total_count": 0,
                "check_runs": []
            }),
            &json!({"total_count": 1, "state": "pending"}),
            &head,
        )
        .unwrap();
        assert_eq!(pending, "pending");
        let unknown = github_checks(
            &json!({"total_count": 2, "check_runs": []}),
            &json!({"total_count": 0, "state": "success"}),
            &head,
        )
        .unwrap();
        assert_eq!(unknown, "unknown");

        assert_eq!(
            github_review(&[
                json!({"state": "APPROVED", "user": {"id": 1}}),
                json!({"state": "APPROVED", "user": {"id": 2}})
            ])
            .unwrap(),
            "approved"
        );
        assert_eq!(
            github_review(&[
                json!({"state": "APPROVED", "user": {"id": 1}}),
                json!({"state": "CHANGES_REQUESTED", "user": {"id": 2}})
            ])
            .unwrap(),
            "changes-requested"
        );
        assert_eq!(github_review(&[]).unwrap(), "pending");
        assert_eq!(github_review(&vec![json!({}); 100]).unwrap(), "unknown");
    }

    #[test]
    fn gitlab_signals_compare_pipeline_head_and_approval() {
        let head = "b".repeat(40);
        let signals = gitlab_signals(
            &head,
            &json!({"head_pipeline": {"sha": head, "status": "success"}}),
            Some(&json!(true)),
        )
        .unwrap();
        assert_eq!(signals, json!({"checks": "passed", "review": "approved"}));
        let stale = gitlab_signals(
            &head,
            &json!({"head_pipeline": {"sha": "c", "status": "failed"}}),
            Some(&json!(false)),
        )
        .unwrap();
        assert_eq!(stale, json!({"checks": "unknown", "review": "pending"}));
        assert_eq!(gitlab_checks(Some(&json!("canceled"))), "failed");
        assert_eq!(gitlab_checks(Some(&json!("running"))), "pending");
        assert_eq!(gitlab_checks(None), "unknown");
    }

    #[test]
    fn open_forge_validates_identity_actor_and_reports_requests() {
        let calls = Arc::new(Mutex::new(Vec::<String>::new()));
        let seen = calls.clone();
        let transport: Arc<crate::port::campaign::host_http::CampaignTransport> =
            Arc::new(move |url, _request| {
                seen.lock().unwrap().push(url.to_owned());
                if url.ends_with("/repos/example/service") {
                    return Ok(json_response(json!({
                        "id": 7,
                        "full_name": "example/service",
                        "default_branch": "main",
                        "archived": false
                    })));
                }
                if url.ends_with("/user") {
                    return Ok(json_response(json!({"id": 86})));
                }
                Ok(HttpResponse::new(404))
            });
        let forge = open_forge(
            &target(false),
            HostHttpOptions {
                request: Some(transport),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(forge.requests, "repos/example/service/pulls");
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0], "https://api.github.com/repos/example/service");
        assert_eq!(calls[1], "https://api.github.com/user");

        let mismatch: Arc<crate::port::campaign::host_http::CampaignTransport> =
            Arc::new(|_, _| {
                Ok(json_response(json!({
                    "id": 7,
                    "full_name": "example/service",
                    "default_branch": "main",
                    "archived": true
                })))
            });
        let error = open_forge(
            &target(false),
            HostHttpOptions {
                request: Some(mismatch),
                ..Default::default()
            },
        )
        .err()
        .unwrap();
        assert_eq!(
            error.message,
            "Campaign repository identity or default branch differs from its approved scope."
        );
    }

    #[test]
    fn github_signals_start_all_three_requests_before_handling_errors_or_retries() {
        let identity = json!({
            "id": 42,
            "full_name": "example/service",
            "default_branch": "main",
            "archived": false
        });
        let user = json!({"id": 86});
        let statuses = json!({"total_count": 0, "state": "pending"});
        let reviews = json!([]);
        let call_urls = |responses: Vec<Result<HttpResponse, String>>, wait: Arc<WaitFn>| {
            let calls: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
            let queue = Arc::new(Mutex::new(std::collections::VecDeque::from(responses)));
            let recorded = Arc::clone(&calls);
            let request: Arc<crate::port::campaign::host_http::CampaignTransport> =
                Arc::new(move |url, _| {
                    recorded.lock().unwrap().push(url.to_owned());
                    let mut queue = queue.lock().unwrap();
                    queue
                        .pop_front()
                        .unwrap_or_else(|| Ok(HttpResponse::new(500)))
                });
            let forge = open_forge(
                &target(false),
                HostHttpOptions {
                    request: Some(request),
                    wait: Some(wait),
                    ..Default::default()
                },
            )
            .unwrap();
            let outcome = forge.signals(9.0, "abc", &json!({}));
            (calls.lock().unwrap().clone(), outcome)
        };

        let (calls, outcome) = call_urls(
            vec![
                Ok(json_response(identity.clone())),
                Ok(json_response(user.clone())),
                Ok(HttpResponse::new(500).body("{}".to_owned())),
                Ok(json_response(statuses.clone())),
                Ok(json_response(reviews.clone())),
            ],
            Arc::new(|_| {}),
        );
        assert_eq!(
            outcome.unwrap_err().message,
            "Campaign host returned HTTP 500. Rerun after checking permissions and pins."
        );
        let paths: Vec<String> = calls
            .iter()
            .skip(2)
            .map(|url| {
                url.strip_prefix("https://api.github.com/repos/example/service")
                    .unwrap()
                    .to_owned()
            })
            .collect();
        assert_eq!(
            paths,
            vec![
                "/commits/abc/check-runs?filter=latest&per_page=100",
                "/commits/abc/status",
                "/pulls/9/reviews?per_page=100"
            ]
        );

        let retry_first = HttpResponse::new(429)
            .header("retry-after", "0")
            .body("{}".to_owned());
        let checks = json!({"total_count": 0, "check_runs": []});
        let (calls, outcome) = call_urls(
            vec![
                Ok(json_response(identity)),
                Ok(json_response(user)),
                Ok(retry_first),
                Ok(json_response(statuses)),
                Ok(json_response(reviews)),
                Ok(json_response(checks)),
            ],
            Arc::new(|_| {}),
        );
        assert_eq!(
            outcome.unwrap(),
            json!({"checks": "unknown", "review": "pending"})
        );
        let paths: Vec<String> = calls
            .iter()
            .skip(2)
            .map(|url| {
                url.strip_prefix("https://api.github.com/repos/example/service")
                    .unwrap()
                    .to_owned()
            })
            .collect();
        assert_eq!(
            paths,
            vec![
                "/commits/abc/check-runs?filter=latest&per_page=100",
                "/commits/abc/status",
                "/pulls/9/reviews?per_page=100",
                "/commits/abc/check-runs?filter=latest&per_page=100"
            ]
        );
    }

    #[test]
    fn github_signals_retries_run_concurrently() {
        let identity = json!({
            "id": 42,
            "full_name": "example/service",
            "default_branch": "main",
            "archived": false
        });
        let user = json!({"id": 86});
        let statuses = json!({"total_count": 0, "state": "pending"});
        let reviews = json!([]);
        let checks = json!({"total_count": 0, "check_runs": []});
        let wait: Arc<WaitFn> = Arc::new(|ms| {
            std::thread::sleep(std::time::Duration::from_millis(ms.max(0.0) as u64));
        });
        let responses = vec![
            Ok(json_response(identity)),
            Ok(json_response(user)),
            Ok(HttpResponse::new(429)
                .header("retry-after", "0.2")
                .body("{}".to_owned())),
            Ok(HttpResponse::new(429)
                .header("retry-after", "0")
                .body("{}".to_owned())),
            Ok(json_response(reviews)),
            Ok(json_response(statuses)),
            Ok(json_response(checks)),
        ];
        let calls: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let queue = Arc::new(Mutex::new(std::collections::VecDeque::from(responses)));
        let recorded = Arc::clone(&calls);
        let request: Arc<crate::port::campaign::host_http::CampaignTransport> =
            Arc::new(move |url, _| {
                recorded.lock().unwrap().push(url.to_owned());
                let mut queue = queue.lock().unwrap();
                queue
                    .pop_front()
                    .unwrap_or_else(|| Ok(HttpResponse::new(500)))
            });
        let forge = open_forge(
            &target(false),
            HostHttpOptions {
                request: Some(request),
                wait: Some(wait),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            forge.signals(9.0, "abc", &json!({})).unwrap(),
            json!({"checks": "unknown", "review": "pending"})
        );
        let paths: Vec<String> = calls
            .lock()
            .unwrap()
            .iter()
            .skip(2)
            .map(|url| {
                url.strip_prefix("https://api.github.com/repos/example/service")
                    .unwrap()
                    .to_owned()
            })
            .collect();
        assert_eq!(
            paths,
            vec![
                "/commits/abc/check-runs?filter=latest&per_page=100",
                "/commits/abc/status",
                "/pulls/9/reviews?per_page=100",
                "/commits/abc/status",
                "/commits/abc/check-runs?filter=latest&per_page=100"
            ]
        );
    }
}
