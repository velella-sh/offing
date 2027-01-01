//! Port of `src/campaign/tracking.ts`.

use std::collections::HashMap;

use serde_json::{Map, Value};

use crate::port::campaign::document::{invalid_campaign, publication_url};
use crate::port::campaign::host_config::{
    OperationsPermission, campaign_credential, process_environment,
};
use crate::port::campaign::host_http::{CampaignHttp, HostHttpOptions, RequestOptions};
use crate::port::collation::locale_compare;
use crate::port::proof::document::digest;
use crate::port::required::{CoreResult, js_number, js_string};

pub const TRACKING_ISSUE_BODY_LIMIT: usize = 60_000;
const MAX_PAGES: u32 = 10;

#[derive(Clone, Default)]
pub struct TrackingOptions {
    pub http: HostHttpOptions,
    pub env: Option<Value>,
}

#[derive(Clone, Debug)]
struct RepositoryResponse {
    full_name: String,
}

#[derive(Clone, Copy, Debug)]
struct AccountResponse {
    id: f64,
}

#[derive(Clone, Debug)]
struct IssueResponse {
    number: f64,
    body: Option<String>,
    user_id: f64,
    has_pull_request: bool,
}

fn invalid_response() -> crate::port::required::JsError {
    invalid_campaign("Operations host response lacked required fields.")
}

fn positive_id(value: Option<&Value>) -> Option<f64> {
    value.and_then(Value::as_f64).filter(|id| {
        id.is_finite() && id.fract() == 0.0 && *id >= 1.0 && *id <= 9_007_199_254_740_991.0
    })
}

fn parse_repository(value: &Value) -> CoreResult<RepositoryResponse> {
    let Some(object) = value.as_object() else {
        return Err(invalid_response());
    };
    if object.get("private").and_then(Value::as_bool) != Some(true)
        || object.get("has_issues").and_then(Value::as_bool) != Some(true)
    {
        return Err(invalid_response());
    }
    let Some(full_name) = object.get("full_name").and_then(Value::as_str) else {
        return Err(invalid_response());
    };
    Ok(RepositoryResponse {
        full_name: full_name.to_owned(),
    })
}

fn parse_account(value: &Value) -> CoreResult<AccountResponse> {
    let Some(object) = value.as_object() else {
        return Err(invalid_response());
    };
    let Some(id) = positive_id(object.get("id")) else {
        return Err(invalid_response());
    };
    Ok(AccountResponse { id })
}

fn parse_issue(value: &Value) -> CoreResult<IssueResponse> {
    let Some(object) = value.as_object() else {
        return Err(invalid_response());
    };
    let Some(number) = positive_id(object.get("number")) else {
        return Err(invalid_response());
    };
    let state = object.get("state").and_then(Value::as_str);
    if !matches!(state, Some("open" | "closed")) {
        return Err(invalid_response());
    }
    let body = match object.get("body") {
        Some(Value::String(text)) => Some(text.clone()),
        Some(Value::Null) => None,
        _ => return Err(invalid_response()),
    };
    let user = object.get("user").ok_or_else(invalid_response)?;
    let user_id = parse_account(user)?.id;
    Ok(IssueResponse {
        number,
        body,
        user_id,
        has_pull_request: object.contains_key("pull_request"),
    })
}

fn parse_issue_page(value: &Value) -> CoreResult<Vec<IssueResponse>> {
    let Some(items) = value.as_array().filter(|items| items.len() <= 100) else {
        return Err(invalid_response());
    };
    items.iter().map(parse_issue).collect()
}

/// ```typescript
/// render(state: CampaignState, marker: string)
/// ```
pub fn render(state: &Value, marker: &str) -> CoreResult<String> {
    let repositories = state
        .get("repositories")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let omitted = state
        .get("omissions")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let as_of = js_string(state.get("asOf"));
    let mut last = format!("{as_of}T00:00:00.000Z");
    let mut requests = Vec::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for row in &repositories {
        let status = row
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        *counts.entry(status.clone()).or_insert(0) += 1;
        let transition_at = row
            .get("transitions")
            .and_then(Value::as_array)
            .and_then(|transitions| transitions.last())
            .and_then(|transition| transition.get("at"))
            .and_then(Value::as_str);
        let observed_at = row
            .get("publication")
            .and_then(|publication| publication.get("observed"))
            .and_then(|observed| observed.get("at"))
            .and_then(Value::as_str);
        for at in [transition_at, observed_at].into_iter().flatten() {
            if !at.is_empty() && at > last.as_str() {
                last = at.to_owned();
            }
        }
        if let Some(url) = publication_url(row) {
            let name = row.get("name").and_then(Value::as_str).unwrap_or("");
            requests.push(format!("- [{name}]({url}) · {status}"));
        }
    }
    let mut totals: Vec<(String, usize)> = counts.into_iter().collect();
    totals.sort_by(|(left, _), (right, _)| locale_compare(left, right));
    let mut lines = vec![
        marker.to_owned(),
        String::new(),
        format!("Last recorded update · {last}"),
        String::new(),
        format!("Selected repositories · {}", repositories.len()),
        format!("Omitted repositories · {omitted}"),
    ];
    lines.extend(
        totals
            .into_iter()
            .map(|(status, count)| format!("- {status} · {count}")),
    );
    lines.push(String::new());
    lines.extend(requests);
    Ok(lines.join("\n"))
}

/// ```typescript
/// trackCampaign(state: CampaignState, scope: Awaited<ReturnType<typeof readOperationsPermission>>, options: HostHttpOptions & { env?: NodeJS.ProcessEnv } = {}): Promise<string>
/// ```
pub fn track_campaign(
    state: &Value,
    scope: &OperationsPermission,
    options: &TrackingOptions,
) -> CoreResult<String> {
    if state.get("id").and_then(Value::as_str) != Some(scope.campaign.as_str()) {
        return Err(invalid_campaign(
            "Operations permission does not match this campaign.",
        ));
    }
    let env = options.env.clone().unwrap_or_else(process_environment);
    let token = campaign_credential(&env, &scope.token_env)?;
    let http = CampaignHttp::new(
        "https://api.github.com/",
        vec![
            ("authorization".to_owned(), format!("Bearer {token}")),
            ("x-github-api-version".to_owned(), "2022-11-28".to_owned()),
        ],
        options.http.clone(),
    )?;
    let root = format!("repos/{}", scope.repository);
    let repository_value = http
        .request(&root, RequestOptions::default())?
        .unwrap_or(Value::Null);
    let target = parse_repository(&repository_value)?;
    if target.full_name != scope.repository {
        return Err(invalid_campaign(
            "Operations host or token does not match the approved repository and actor.",
        ));
    }
    let user_value = http
        .request("user", RequestOptions::default())?
        .unwrap_or(Value::Null);
    if parse_account(&user_value)?.id != scope.actor_id {
        return Err(invalid_campaign(
            "Operations host or token does not match the approved repository and actor.",
        ));
    }
    let endpoint = format!("{root}/issues");
    let id_text = js_string(state.get("id"));
    let marker = format!("<!-- offing-campaign-tracking:{} -->", digest(&id_text));
    let body = render(state, &marker)?;
    if body.len() > TRACKING_ISSUE_BODY_LIMIT || body.contains(&token) {
        return Err(invalid_campaign(
            "Campaign tracking body exceeded its size or data boundary.",
        ));
    }
    let mut existing: Option<IssueResponse> = None;
    let mut exhausted = true;
    for page in 1..=MAX_PAGES {
        let url =
            format!("{endpoint}?state=all&sort=updated&direction=desc&per_page=100&page={page}");
        let value = http
            .request(&url, RequestOptions::default())?
            .unwrap_or(Value::Null);
        let issues = parse_issue_page(&value)?;
        if let Some(found) = issues.iter().find(|candidate| {
            !candidate.has_pull_request
                && candidate
                    .body
                    .as_deref()
                    .is_some_and(|body| body.contains(&marker))
                && candidate.user_id == scope.actor_id
        }) {
            existing = Some(found.clone());
            exhausted = false;
            break;
        }
        if issues.len() < 100 {
            exhausted = false;
            break;
        }
    }
    if exhausted {
        return Err(invalid_campaign(
            "Could not determine whether the operations issue already exists.",
        ));
    }
    let title = format!("Offing campaign: {id_text}");
    let number = match existing {
        None => {
            let mut payload = Map::new();
            payload.insert("title".into(), Value::String(title));
            payload.insert("body".into(), Value::String(body.clone()));
            let created_value = http
                .request(
                    &endpoint,
                    RequestOptions {
                        method: Some("POST".into()),
                        body: Some(Value::Object(payload)),
                        ..Default::default()
                    },
                )?
                .unwrap_or(Value::Null);
            let created = parse_issue(&created_value)?;
            if created.user_id != scope.actor_id || created.body.as_deref() != Some(body.as_str()) {
                return Err(invalid_campaign(
                    "Operations host did not confirm the created issue.",
                ));
            }
            created.number
        }
        Some(current) => {
            if current.body.as_deref() != Some(body.as_str()) {
                let mut payload = Map::new();
                payload.insert("title".into(), Value::String(title));
                payload.insert("body".into(), Value::String(body));
                let patch_endpoint = format!("{endpoint}/{}", js_number(current.number));
                http.request(
                    &patch_endpoint,
                    RequestOptions {
                        method: Some("PATCH".into()),
                        body: Some(Value::Object(payload)),
                        ..Default::default()
                    },
                )?;
            }
            current.number
        }
    };
    Ok(format!(
        "https://github.com/{}/issues/{}",
        scope.repository,
        js_number(number)
    ))
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use serde_json::json;

    use super::*;
    use crate::port::campaign::host_http::CampaignTransport;
    use crate::port::fleet::http::HttpResponse;

    fn json_response(value: Value) -> HttpResponse {
        HttpResponse::new(200).body(velella_ebb::validate::js::stringify(&value, 0).into_bytes())
    }

    fn state() -> Value {
        json!({
            "id": "node-upgrade",
            "asOf": "2026-11-27",
            "repositories": [{
                "host": "https://github.com",
                "name": "example/service",
                "status": "review",
                "transitions": [{
                    "from": "verified",
                    "to": "review",
                    "at": "2026-11-28T01:00:00.000Z"
                }],
                "publication": {
                    "number": 42
                }
            }],
            "omissions": []
        })
    }

    #[test]
    fn render_lists_counts_urls_and_latest_time() {
        let state = state();
        let marker = "<!-- marker -->";
        let rendered = render(&state, marker).unwrap();
        assert_eq!(
            rendered,
            [
                "<!-- marker -->",
                "",
                "Last recorded update · 2026-11-28T01:00:00.000Z",
                "",
                "Selected repositories · 1",
                "Omitted repositories · 0",
                "- review · 1",
                "",
                "- [example/service](https://github.com/example/service/pull/42) · review"
            ]
            .join("\n")
        );
    }

    #[test]
    fn tracking_creates_then_reuses_the_same_issue() {
        let state = state();
        let scope = OperationsPermission {
            campaign: "node-upgrade".into(),
            repository: "example/operations".into(),
            token_env: "OFFING_CAMPAIGN_TOKEN_OPS".into(),
            actor_id: 86.0,
        };
        let environment = json!({"OFFING_CAMPAIGN_TOKEN_OPS": "ops-token"});
        let writes = Arc::new(Mutex::new(0usize));
        let report = Arc::new(Mutex::new(None::<Value>));
        let write_counter = writes.clone();
        let stored = report.clone();
        let transport: Arc<CampaignTransport> = Arc::new(move |url, request| {
            assert!(url.starts_with("https://api.github.com/"));
            assert!(!request.body.as_deref().unwrap_or("").contains("ops-token"));
            if url.ends_with("/repos/example/operations") {
                return Ok(json_response(json!({
                    "private": true,
                    "full_name": "example/operations",
                    "has_issues": true
                })));
            }
            if url.ends_with("/user") {
                return Ok(json_response(json!({"id": 86})));
            }
            if request.method == "POST" {
                *write_counter.lock().unwrap() += 1;
                let fields: Value =
                    velella_ebb::validate::js::parse(request.body.as_deref().unwrap()).unwrap();
                let created = json!({
                    "number": 16,
                    "state": "open",
                    "body": fields["body"],
                    "user": {"id": 86}
                });
                *stored.lock().unwrap() = Some(created.clone());
                return Ok(json_response(created));
            }
            if request.method == "PATCH" {
                *write_counter.lock().unwrap() += 1;
                let fields: Value =
                    velella_ebb::validate::js::parse(request.body.as_deref().unwrap()).unwrap();
                let mut report = stored.lock().unwrap();
                let existing = report.as_mut().unwrap();
                existing["body"] = fields["body"].clone();
                return Ok(json_response(existing.clone()));
            }
            let existing = stored.lock().unwrap().clone();
            Ok(json_response(match existing {
                Some(issue) => json!([issue]),
                None => json!([]),
            }))
        });
        let options = TrackingOptions {
            http: HostHttpOptions {
                request: Some(transport),
                ..Default::default()
            },
            env: Some(environment),
        };
        let url = track_campaign(&state, &scope, &options).unwrap();
        assert_eq!(url, "https://github.com/example/operations/issues/16");
        assert_eq!(*writes.lock().unwrap(), 1);
        let url = track_campaign(&state, &scope, &options).unwrap();
        assert_eq!(url, "https://github.com/example/operations/issues/16");
        assert_eq!(*writes.lock().unwrap(), 1, "unchanged body is not patched");
    }

    #[test]
    fn tracking_rejects_wrong_scope_private_repository_and_bad_pages() {
        let state = state();
        let scope = OperationsPermission {
            campaign: "other".into(),
            repository: "example/operations".into(),
            token_env: "OFFING_CAMPAIGN_TOKEN_OPS".into(),
            actor_id: 86.0,
        };
        let error = track_campaign(
            &state,
            &scope,
            &TrackingOptions {
                http: HostHttpOptions {
                    request: Some(Arc::new(|_, _| Ok(json_response(json!({}))))),
                    ..Default::default()
                },
                env: Some(json!({"OFFING_CAMPAIGN_TOKEN_OPS": "ops-token"})),
            },
        )
        .unwrap_err();
        assert_eq!(
            error.message,
            "Operations permission does not match this campaign."
        );

        let scope = OperationsPermission {
            campaign: "node-upgrade".into(),
            ..scope
        };
        let transport: Arc<CampaignTransport> = Arc::new(|url, _| {
            if url.ends_with("/repos/example/operations") {
                return Ok(json_response(json!({
                    "private": false,
                    "full_name": "example/operations",
                    "has_issues": true
                })));
            }
            Ok(json_response(json!({"id": 86})))
        });
        let error = track_campaign(
            &state,
            &scope,
            &TrackingOptions {
                http: HostHttpOptions {
                    request: Some(transport),
                    ..Default::default()
                },
                env: Some(json!({"OFFING_CAMPAIGN_TOKEN_OPS": "ops-token"})),
            },
        )
        .unwrap_err();
        assert_eq!(
            error.message,
            "Operations host response lacked required fields."
        );
    }
}
