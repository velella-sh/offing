use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use offing::port::campaign::document::campaign_branch;
use offing::port::campaign::host_config::{
    HostPermissions, HostTarget, OperationsPermission, Permission,
};
use offing::port::campaign::host_http::{CampaignTransport, HostHttpOptions};
use offing::port::campaign::proof::{read_campaign_proof, save_campaign_proof};
use offing::port::campaign::publication::{PublicationOptions, PushFn, draft, manage_publication};
use offing::port::campaign::run::{
    CampaignExecution, CampaignResult, Clock, control_campaign, run_campaign,
};
use offing::port::campaign::tracking::{TrackingOptions, render, track_campaign};
use offing::port::fleet::http::HttpResponse;
use offing::port::fleet::remote::parse_url;
use offing::port::proof::document::digest;
use offing::port::required::CoreResult;
use serde_json::{Map, Value, json};

const STATE: &str = include_str!("../../../tests/fixtures/campaign-20/state.json");
const EVIDENCE: &str = include_str!("../../../tests/fixtures/campaign-20/evidence.json");

fn target_for(row: &Value) -> HostTarget {
    let host = row.get("host").and_then(Value::as_str).unwrap();
    let publication = row.get("publication").unwrap();
    HostTarget {
        repo: row.get("name").and_then(Value::as_str).unwrap().to_owned(),
        base_branch: publication
            .get("baseBranch")
            .and_then(Value::as_str)
            .unwrap()
            .to_owned(),
        gitlab: host != "https://github.com",
        origin: parse_url(host).unwrap(),
        token: "fixture-token".to_owned(),
        actor_id: publication.get("actorId").and_then(Value::as_f64).unwrap(),
    }
}

static RUN_COUNTER: AtomicU64 = AtomicU64::new(0);

fn unique_run_id() -> String {
    format!(
        "pro{}{}",
        std::process::id() % 100000,
        RUN_COUNTER.fetch_add(1, Ordering::SeqCst)
    )
}

fn proof_files(entry: &Value) -> Vec<(String, String)> {
    let bundle: Map<String, Value> =
        serde_json::from_str(entry.get("bundle").and_then(Value::as_str).unwrap()).unwrap();
    let mut files: Vec<(String, String)> = bundle
        .into_iter()
        .map(|(name, value)| (name, value.as_str().unwrap().to_owned()))
        .collect();
    files.sort_by(|left, right| left.0.encode_utf16().cmp(right.0.encode_utf16()));
    files
}

fn save_fixture_proof(row: &mut Value, entry: &Value) -> String {
    let run_id = unique_run_id();
    row.as_object_mut()
        .unwrap()
        .insert("run".into(), Value::String(run_id.clone()));
    let directory = std::env::temp_dir().join(format!("offing-autopilot-{run_id}"));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    save_campaign_proof(&directory.to_string_lossy(), row, &proof_files(entry)).unwrap();
    directory.to_string_lossy().into_owned()
}

fn json_response(value: Value) -> HttpResponse {
    HttpResponse::new(200).body(velella_ebb::validate::js::stringify(&value, 0).into_bytes())
}

#[test]
fn campaign_20_fixture_round_trips_all_proof_bundles_and_matches_fourteen_drafts() {
    let state: Value = serde_json::from_str(STATE).unwrap();
    let evidence: Value = serde_json::from_str(EVIDENCE).unwrap();
    let proofs = evidence.get("proofs").and_then(Value::as_object).unwrap();
    let rows = state.get("repositories").and_then(Value::as_array).unwrap();
    let mut matched = 0usize;
    let mut with_proof = 0usize;
    for row in rows {
        let name = row.get("name").and_then(Value::as_str).unwrap();
        let Some(entry) = proofs.get(name) else {
            continue;
        };
        with_proof += 1;
        let mut stored_row = row.clone();
        let directory = save_fixture_proof(&mut stored_row, entry);
        let proof = read_campaign_proof(&stored_row, &json!({})).unwrap();
        let bundle = entry.get("bundle").and_then(Value::as_str).unwrap();
        assert_eq!(
            proof.head,
            entry.get("head").and_then(Value::as_str).unwrap(),
            "head for {name}"
        );
        assert_eq!(proof.bundle, bundle, "bundle bytes for {name}");
        assert_eq!(proof.sha256, digest(bundle), "bundle hash for {name}");
        assert_eq!(
            proof.checkout,
            std::path::Path::new(&directory)
                .join("checkout")
                .to_string_lossy()
        );
        let Some(expected) = row.get("publication") else {
            let _ = std::fs::remove_dir_all(&directory);
            continue;
        };
        matched += 1;
        let target = target_for(row);
        let rendered = draft(&state, row, &target, &proof).unwrap();
        assert_eq!(
            rendered.body,
            entry.get("body").and_then(Value::as_str).unwrap(),
            "draft body for {name}"
        );
        let publication = rendered.publication;
        for key in ["branch", "baseBranch", "head", "bodySha256", "proofSha256"] {
            assert_eq!(publication.get(key), expected.get(key), "{key} for {name}");
        }
        assert_eq!(
            publication.get("actorId").and_then(Value::as_f64),
            expected.get("actorId").and_then(Value::as_f64),
            "actorId for {name}"
        );
        assert_eq!(
            digest(&rendered.body),
            expected.get("bodySha256").unwrap().as_str().unwrap()
        );
        let _ = std::fs::remove_dir_all(&directory);
    }
    assert_eq!(with_proof, proofs.len());
    assert_eq!(with_proof, 18);
    assert_eq!(matched, 14);
    assert_eq!(rows.len(), 20);
}

#[test]
fn campaign_proof_round_trips_fixture_bundle_and_rejects_extra_files() {
    let state: Value = serde_json::from_str(STATE).unwrap();
    let evidence: Value = serde_json::from_str(EVIDENCE).unwrap();
    let mut row = state
        .get("repositories")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .find(|row| row.get("run").and_then(Value::as_str).is_some())
        .cloned()
        .unwrap();
    let name = row.get("name").and_then(Value::as_str).unwrap();
    let entry = evidence
        .get("proofs")
        .and_then(|proofs| proofs.get(name))
        .cloned()
        .unwrap();
    let directory = save_fixture_proof(&mut row, &entry);
    let proof = read_campaign_proof(&row, &json!({})).unwrap();
    assert_eq!(
        proof.head,
        entry.get("head").and_then(Value::as_str).unwrap()
    );
    assert_eq!(
        proof.bundle,
        entry.get("bundle").and_then(Value::as_str).unwrap()
    );
    assert_eq!(proof.sha256, digest(&proof.bundle));
    assert_eq!(
        proof.checkout,
        std::path::Path::new(&directory)
            .join("checkout")
            .to_string_lossy()
    );
    assert_eq!(
        proof.sha256,
        row.get("publication")
            .and_then(|publication| publication.get("proofSha256"))
            .and_then(Value::as_str)
            .unwrap()
    );

    let mut extra = proof_files(&entry);
    extra.push(("offing-extra.txt".into(), "not in manifest".into()));
    let other_run = unique_run_id();
    row.as_object_mut()
        .unwrap()
        .insert("run".into(), Value::String(other_run.clone()));
    let other_directory = std::env::temp_dir().join(format!("offing-autopilot-{other_run}"));
    let _ = std::fs::remove_dir_all(&other_directory);
    std::fs::create_dir_all(&other_directory).unwrap();
    save_campaign_proof(&other_directory.to_string_lossy(), &row, &extra).unwrap();
    let error = read_campaign_proof(&row, &json!({})).unwrap_err();
    assert_eq!(
        error.message,
        "Campaign proof contains files outside its evidence manifest."
    );
    let _ = std::fs::remove_dir_all(&directory);
    let _ = std::fs::remove_dir_all(&other_directory);
}

fn multi_batch_state() -> Value {
    let template = json!({
        "host": "https://github.com",
        "name": "example/repo-0",
        "commit": "a".repeat(40),
        "batch": 1,
        "status": "queued",
        "transitions": []
    });
    let rows: Vec<Value> = (0..6)
        .map(|index| {
            let mut row = template.clone();
            row["name"] = json!(format!("example/repo-{index}"));
            row["batch"] = json!(index / 2 + 1);
            row
        })
        .collect();
    json!({
        "schemaVersion": "offing.campaign-state.v1",
        "id": "fixture",
        "asOf": "2026-11-27",
        "batching": {
            "size": 2,
            "concurrency": 2,
            "minGapMinutes": 5,
            "maxFailureRate": 0.5
        },
        "repositories": rows,
        "omissions": []
    })
}

struct FailingExecutor {
    started_batches: Arc<Mutex<Vec<u64>>>,
}

impl CampaignExecution for FailingExecutor {
    fn execute(
        &self,
        repository: &mut Value,
        _checkpoint: &offing::port::campaign::run::Checkpoint<'_>,
    ) -> CoreResult<CampaignResult> {
        self.started_batches
            .lock()
            .unwrap()
            .push(repository["batch"].as_u64().unwrap());
        Ok(CampaignResult::Failed {
            reason: "test-failure".into(),
        })
    }
}

#[test]
fn campaign_crash_before_failure_check_resumes_and_retries_like_baseline() {
    const CLOCK: f64 = 1_795_827_600_000.0;
    let clock = || CLOCK;
    let clock_ref: &Clock = &clock;
    let mut state = multi_batch_state();
    state["batching"]["maxFailureRate"] = json!(0);
    let started = Arc::new(Mutex::new(Vec::new()));
    let executor = FailingExecutor {
        started_batches: Arc::clone(&started),
    };
    let save = |_: &Value| -> CoreResult<()> { Ok(()) };
    let reason = run_campaign(&mut state, &executor, &save, false, clock_ref).unwrap();
    assert_eq!(reason, "Batch 1 paused: 2/2 failed (limit 0).");
    assert_eq!(*started.lock().unwrap(), vec![1, 1]);

    // Recreate the state saved after the last terminal repository but before its batch verdict.
    state.as_object_mut().unwrap().remove("rollout");
    state.as_object_mut().unwrap().remove("checkedBatch");
    let reason = run_campaign(&mut state, &executor, &save, false, clock_ref).unwrap();
    assert!(reason.starts_with("Batch 1 paused: 2/2 failed"), "{reason}");
    assert_eq!(*started.lock().unwrap(), vec![1, 1]);

    control_campaign(&mut state, "retry", Some("example/repo-0"), clock_ref).unwrap();
    assert_eq!(
        state["repositories"]
            .as_array()
            .unwrap()
            .iter()
            .take(2)
            .map(|row| row["status"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["queued", "failed"]
    );
    let reason = run_campaign(&mut state, &executor, &save, false, clock_ref).unwrap();
    assert!(reason.starts_with("Batch 1 paused"), "{reason}");
    control_campaign(&mut state, "resume", None, clock_ref).unwrap();
    let reason = run_campaign(&mut state, &executor, &save, false, clock_ref).unwrap();
    assert!(reason.starts_with("Batch 1 paused"), "{reason}");
    assert_eq!(*started.lock().unwrap(), vec![1, 1, 1]);

    control_campaign(&mut state, "cancel", None, clock_ref).unwrap();
    assert!(
        state["repositories"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["status"] == json!("cancelled"))
    );
    assert_eq!(
        run_campaign(&mut state, &executor, &save, false, clock_ref).unwrap(),
        "Campaign cancelled."
    );
    let error = control_campaign(&mut state, "resume", None, clock_ref).unwrap_err();
    assert_eq!(error.message, "This campaign was cancelled.");
}

#[test]
fn fixture_publication_publishes_and_observes_through_an_injected_host() {
    let fixture_state: Value = serde_json::from_str(STATE).unwrap();
    let evidence: Value = serde_json::from_str(EVIDENCE).unwrap();
    let source_row = fixture_state
        .get("repositories")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .find(|row| row["name"] == json!("fixture/service-12"))
        .cloned()
        .unwrap();
    let mut row = source_row;
    row["host"] = json!("https://github.com");
    row["name"] = json!("example/service-12");
    let entry = evidence
        .get("proofs")
        .and_then(|proofs| proofs.get("fixture/service-12"))
        .cloned()
        .unwrap();
    let directory = save_fixture_proof(&mut row, &entry);
    let proof = read_campaign_proof(&row, &json!({})).unwrap();
    let mut state = fixture_state.clone();
    state["repositories"] = json!([row.clone()]);
    state["checkedBatch"] = json!(4);
    let base = row["commit"].as_str().unwrap().to_owned();
    let head = proof.head.clone();
    let branch = campaign_branch(state["id"].as_str().unwrap(), &row);
    let target = HostTarget {
        repo: "example/service-12".into(),
        base_branch: "main".into(),
        gitlab: false,
        origin: parse_url("https://github.com").unwrap(),
        token: "synthetic-token".into(),
        actor_id: 86.0,
    };
    let expected = draft(&state, &row, &target, &proof).unwrap();
    let permissions = HostPermissions {
        campaign: state["id"].as_str().unwrap().to_owned(),
        repositories: vec![Permission {
            host: "https://github.com".into(),
            name: "example/service-12".into(),
            base_branch: "main".into(),
            token_env: "OFFING_CAMPAIGN_TOKEN_GITHUB".into(),
            actor_id: 86.0,
        }],
    };
    let pushed = Arc::new(Mutex::new(false));
    let created_body = Arc::new(Mutex::new(String::new()));
    let push_calls = Arc::new(Mutex::new(Vec::<(String, String, String, String)>::new()));
    let transport_state = (
        Arc::clone(&pushed),
        Arc::clone(&created_body),
        branch.clone(),
        branch.replace('/', "%2F"),
        head.clone(),
        base.clone(),
    );
    let transport: Arc<CampaignTransport> = Arc::new(move |url, request| {
        let (pushed, created_body, branch, encoded_branch, head, base) = &transport_state;
        let parsed = url::Url::parse(url).unwrap();
        let path = parsed.path();
        if path == "/repos/example/service-12" {
            return Ok(json_response(json!({
                "id": 7,
                "full_name": "example/service-12",
                "default_branch": "main",
                "archived": false
            })));
        }
        if path == "/user" {
            return Ok(json_response(json!({"id": 86})));
        }
        if path == "/repos/example/service-12/branches/main" {
            return Ok(json_response(json!({
                "name": "main",
                "commit": {"sha": base}
            })));
        }
        if path == format!("/repos/example/service-12/branches/{encoded_branch}") {
            if !*pushed.lock().unwrap() {
                return Ok(HttpResponse::new(404));
            }
            return Ok(json_response(json!({
                "name": branch,
                "commit": {"sha": head}
            })));
        }
        if path == "/repos/example/service-12/pulls" && request.method == "GET" {
            return Ok(json_response(json!([])));
        }
        if path == "/repos/example/service-12/pulls" && request.method == "POST" {
            let fields: Value =
                velella_ebb::validate::js::parse(request.body.as_deref().unwrap()).unwrap();
            assert_eq!(fields["title"], json!("Offing verified migration"));
            *created_body.lock().unwrap() = fields["body"].as_str().unwrap().to_owned();
            return Ok(json_response(json!({"number": 18})));
        }
        if path == "/repos/example/service-12/pulls/18" && request.method == "GET" {
            let body = created_body.lock().unwrap().clone();
            return Ok(json_response(json!({
                "number": 18,
                "body": body,
                "user": {"id": 86},
                "head": {"ref": branch, "sha": head, "repo": {"id": 7}},
                "base": {"ref": "main", "repo": {"id": 7}},
                "state": "open",
                "merged": false
            })));
        }
        if path == format!("/repos/example/service-12/commits/{head}/check-runs") {
            return Ok(json_response(json!({
                "total_count": 1,
                "check_runs": [{
                    "status": "completed",
                    "conclusion": "success",
                    "head_sha": head
                }]
            })));
        }
        if path == format!("/repos/example/service-12/commits/{head}/status") {
            return Ok(json_response(json!({"state": "pending", "total_count": 0})));
        }
        if path == "/repos/example/service-12/pulls/18/reviews" {
            return Ok(json_response(
                json!([{"user": {"id": 9}, "state": "APPROVED"}]),
            ));
        }
        Ok(HttpResponse::new(404))
    });
    let push_log = Arc::clone(&push_calls);
    let pushed_flag = Arc::clone(&pushed);
    let push: Arc<PushFn> = Arc::new(
        move |_target: &HostTarget, checkout: &str, base: &str, head: &str, branch: &str| {
            push_log.lock().unwrap().push((
                checkout.to_owned(),
                base.to_owned(),
                head.to_owned(),
                branch.to_owned(),
            ));
            *pushed_flag.lock().unwrap() = true;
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
    let outcome =
        manage_publication("publish", &mut state, &permissions, &save, true, &options).unwrap();
    assert_eq!(outcome.as_deref(), Some("Published batch 4."));
    assert_eq!(*created_body.lock().unwrap(), expected.body);
    assert_eq!(state["repositories"][0]["status"], json!("review"));
    assert_eq!(state["repositories"][0]["publication"]["number"], json!(18));
    assert_eq!(
        state["repositories"][0]["publication"]["proofSha256"],
        json!(proof.sha256)
    );
    for key in ["branch", "baseBranch", "head", "bodySha256"] {
        assert_eq!(
            state["repositories"][0]["publication"][key], expected.publication[key],
            "{key}"
        );
    }
    let calls = push_calls.lock().unwrap().clone();
    assert_eq!(
        calls,
        vec![(
            std::path::Path::new(&directory)
                .join("checkout")
                .to_string_lossy()
                .into_owned(),
            base,
            head,
            branch.clone()
        )]
    );
    manage_publication("refresh", &mut state, &permissions, &save, false, &options).unwrap();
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
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn fixture_tracking_creates_updates_and_reuses_one_operations_issue() {
    let state: Value = serde_json::from_str(STATE).unwrap();
    let scope = OperationsPermission {
        campaign: state["id"].as_str().unwrap().to_owned(),
        repository: "fixture/operations".into(),
        token_env: "OFFING_CAMPAIGN_TOKEN_OPS".into(),
        actor_id: 86.0,
    };
    let marker = format!(
        "<!-- offing-campaign-tracking:{} -->",
        digest(state["id"].as_str().unwrap())
    );
    let writes = Arc::new(Mutex::new(0usize));
    let report = Arc::new(Mutex::new(None::<Value>));
    let write_counter = Arc::clone(&writes);
    let stored = Arc::clone(&report);
    let transport: Arc<CampaignTransport> = Arc::new(move |url, request| {
        assert!(url.starts_with("https://api.github.com/"));
        assert!(
            !request
                .body
                .as_deref()
                .unwrap_or("")
                .contains("synthetic-ops-token")
        );
        let parsed = url::Url::parse(url).unwrap();
        let path = parsed.path();
        if path == "/repos/fixture/operations" {
            return Ok(json_response(json!({
                "private": true,
                "full_name": "fixture/operations",
                "has_issues": true
            })));
        }
        if path == "/user" {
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
            let issue = report.as_mut().unwrap();
            issue["body"] = fields["body"].clone();
            return Ok(json_response(issue.clone()));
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
        env: Some(json!({"OFFING_CAMPAIGN_TOKEN_OPS": "synthetic-ops-token"})),
    };
    let url = track_campaign(&state, &scope, &options).unwrap();
    assert_eq!(url, "https://github.com/fixture/operations/issues/16");
    assert_eq!(*writes.lock().unwrap(), 1);
    let expected = render(&state, &marker).unwrap();
    assert_eq!(
        report.lock().unwrap().as_ref().unwrap()["body"],
        json!(expected)
    );
    assert!(expected.contains("Selected repositories · 20"));
    assert!(expected.contains("example/service-01"));
    assert!(expected.contains("fixture/service-04"));
    let again = track_campaign(&state, &scope, &options).unwrap();
    assert_eq!(again, url);
    assert_eq!(*writes.lock().unwrap(), 1);

    let mut updated = state.clone();
    updated["repositories"][0]["status"] = json!("review");
    let url = track_campaign(&updated, &scope, &options).unwrap();
    assert_eq!(url, again);
    assert_eq!(*writes.lock().unwrap(), 2);
    assert_eq!(
        report.lock().unwrap().as_ref().unwrap()["body"],
        json!(render(&updated, &marker).unwrap())
    );
}
