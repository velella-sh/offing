mod campaign_support;

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use campaign_support::{
    SyntheticBackend, TempDir, fixture_run_tests, head_commit, local_create_replay,
    remove_worktree, setup_local_campaign_fixture, write_file,
};
use offing::port::autopilot::limits::budget::performance_now;
use offing::port::campaign::proof::read_campaign_proof;
use offing::port::campaign::run::{
    CampaignExecution, CampaignResult, LocalInput, LocalRunBackend, RunInputs, local_campaign,
    run_campaign,
};
use offing::port::fleet_forecast::model::repository_key;
use offing::port::proof::document::digest;
use offing::port::required::CoreResult;
use serde_json::{Value, json};

fn campaign_state(commit: &str) -> Value {
    json!({
        "schemaVersion": "offing.campaign-state.v1",
        "id": "test-campaign",
        "asOf": "2026-11-27",
        "batching": {
            "size": 1,
            "concurrency": 1,
            "minGapMinutes": 0,
            "maxFailureRate": 0
        },
        "repositories": [{
            "host": "https://github.com",
            "name": "example/repo-0",
            "commit": commit,
            "batch": 1,
            "status": "queued",
            "transitions": []
        }]
    })
}

#[test]
fn local_campaign_runs_pinned_checkout_records_checkpoint_builds_proof_and_reuses_run() {
    let temp = TempDir::new("campaign-local");
    let repo = temp.path.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let (commit, recording) = setup_local_campaign_fixture(&repo);
    let original = std::fs::read_to_string(repo.join("Dockerfile")).unwrap();
    assert!(original.contains("MAINTAINER"));

    let mut state = campaign_state(&commit);
    let mut inputs = RunInputs::new();
    inputs.insert(
        repository_key("https://github.com", "example/repo-0"),
        LocalInput {
            checkout: repo.to_string_lossy().into_owned(),
            recording,
            finding: "container.dockerfile.maintainer".into(),
        },
    );
    let backend = SyntheticBackend::new();
    let events = Arc::new(Mutex::new(Vec::new()));
    let run_backend = LocalRunBackend::with_autopilot(Arc::new(backend.clone()))
        .with_run_tests(fixture_run_tests(backend.clone()))
        .with_create_replay(local_create_replay(Arc::clone(&events)));
    let campaign = local_campaign(&state, &inputs, run_backend);
    let snapshots = Arc::new(Mutex::new(Vec::<String>::new()));
    let save_events = Arc::clone(&events);
    let saved = Arc::clone(&snapshots);
    let save = move |current: &Value| -> CoreResult<()> {
        let run = current["repositories"][0]
            .get("run")
            .and_then(Value::as_str)
            .unwrap_or("");
        save_events.lock().unwrap().push(format!("save:{run}"));
        saved
            .lock()
            .unwrap()
            .push(velella_ebb::validate::js::stringify(current, 2));
        Ok(())
    };
    let clock = || 1_795_827_600_000.0f64;
    let outcome = run_campaign(&mut state, &campaign, &save, true, &clock).unwrap();
    assert_eq!(outcome, "Finished batch 1.");
    let row = &state["repositories"][0];
    assert_eq!(row["status"], json!("verified"));
    let run_id = row["run"].as_str().unwrap().to_owned();
    assert_eq!(run_id.len(), 6);
    assert_eq!(
        row["transitions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["to"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["running", "verified"]
    );
    let event_log = events.lock().unwrap().clone();
    let replay_index = event_log
        .iter()
        .position(|event| event == "replay")
        .expect("replay ran");
    let checkpoint_index = event_log
        .iter()
        .position(|event| event == &format!("save:{run_id}"))
        .expect("checkpoint saved before replay");
    assert!(
        checkpoint_index < replay_index,
        "checkpoint must be saved before replay starts: {event_log:?}"
    );
    assert!(snapshots.lock().unwrap().iter().any(|snapshot| {
        snapshot.contains("\"run\": \"") && snapshot.contains("\"status\": \"running\"")
    }));

    let directory = std::env::temp_dir().join(format!("offing-autopilot-{run_id}"));
    let checkout = directory.join("checkout");
    let changed = std::fs::read_to_string(checkout.join("Dockerfile")).unwrap();
    assert!(changed.contains("LABEL org.opencontainers.image.authors="));
    assert_eq!(
        std::fs::read_to_string(repo.join("Dockerfile")).unwrap(),
        original
    );
    assert_eq!(head_commit(&repo.to_string_lossy()), commit);
    let verify = campaign_support::parse_json_file(&directory.join("final-verify-result.json"));
    assert_eq!(verify["verdict"], json!("passed"));
    assert_eq!(verify["before"]["commit"], json!(commit));
    assert_eq!(
        verify["after"]["commit"],
        json!(head_commit(&checkout.to_string_lossy()))
    );
    let proof = read_campaign_proof(row, &json!({})).unwrap();
    assert_eq!(proof.head, head_commit(&checkout.to_string_lossy()));
    assert_eq!(proof.sha256, digest(&proof.bundle));
    assert!(directory.join("campaign-proof.json").exists());
    assert!(!proof.bundle.contains("CAMPAIGN_SYNTHETIC_SECRET"));

    // Reuse the recorded run after an interrupted state transition without replaying it again.
    let replayed = backend.replays.load(Ordering::SeqCst);
    let tested = backend.tests.load(Ordering::SeqCst);
    let mut interrupted = state.clone();
    let row_value = interrupted["repositories"][0].as_object_mut().unwrap();
    row_value.insert("status".into(), json!("running"));
    row_value
        .get_mut("transitions")
        .unwrap()
        .as_array_mut()
        .unwrap()
        .pop();
    interrupted.as_object_mut().unwrap().remove("checkedBatch");
    let outcome = run_campaign(&mut interrupted, &campaign, &save, true, &clock).unwrap();
    assert_eq!(outcome, "Finished batch 1.");
    assert_eq!(backend.replays.load(Ordering::SeqCst), replayed);
    assert_eq!(backend.tests.load(Ordering::SeqCst), tested);
    assert_eq!(interrupted["repositories"][0]["run"], json!(run_id));
    assert_eq!(interrupted["repositories"][0]["status"], json!("verified"));
    remove_worktree(&repo.to_string_lossy(), &run_id);
}

#[test]
fn local_campaign_replay_budget_ignores_time_before_campaign_start() {
    const WALL_TIME_MS: u64 = 5_000;
    const PRE_CAMPAIGN_DELAY_MS: u64 = WALL_TIME_MS + 400;

    let temp = TempDir::new("campaign-local-clock");
    let repo = temp.path.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let (_commit, recording) = setup_local_campaign_fixture(&repo);
    let config_path = repo.join(".offing.json");
    let mut config: Value =
        serde_json::from_str(&std::fs::read_to_string(&config_path).unwrap()).unwrap();
    config["autopilot"]["budget"] = json!({"run": {"wallTimeMs": WALL_TIME_MS}});
    write_file(&repo, ".offing.json", &config.to_string());
    campaign_support::git_command(&repo.to_string_lossy(), &["add", ".offing.json"]);
    campaign_support::git_command(
        &repo.to_string_lossy(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "set replay budget",
        ],
    );
    let commit = head_commit(&repo.to_string_lossy());

    let mut state = campaign_state(&commit);
    let mut inputs = RunInputs::new();
    inputs.insert(
        repository_key("https://github.com", "example/repo-0"),
        LocalInput {
            checkout: repo.to_string_lossy().into_owned(),
            recording,
            finding: "container.dockerfile.maintainer".into(),
        },
    );
    let backend = SyntheticBackend::new();
    let events = Arc::new(Mutex::new(Vec::new()));
    let run_backend = LocalRunBackend::with_autopilot(Arc::new(backend.clone()))
        .with_run_tests(fixture_run_tests(backend.clone()))
        .with_create_replay(local_create_replay(Arc::clone(&events)));
    let campaign = local_campaign(&state, &inputs, run_backend);
    let save = |_current: &Value| -> CoreResult<()> { Ok(()) };
    let clock = || 1_795_827_600_000.0f64;

    // Start the Autopilot clock before the Campaign does, and let it run past
    // the whole replay budget so a fresh Campaign-local clock would stop early.
    let _ = performance_now();
    thread::sleep(Duration::from_millis(PRE_CAMPAIGN_DELAY_MS));

    let outcome = run_campaign(&mut state, &campaign, &save, true, &clock).unwrap();
    let row = &state["repositories"][0];
    let run_id = row["run"].as_str().expect("campaign run recorded");
    let record = campaign_support::parse_json_file(
        &std::env::temp_dir()
            .join(format!("offing-autopilot-{run_id}"))
            .join("autopilot-run.v1.json"),
    );
    assert_eq!(row["status"], json!("verified"), "{record}");
    assert_eq!(record["state"], json!("done"), "{record}");
    assert!(
        record["replay"]["turn"].as_f64().unwrap_or(0.0) >= 1.0,
        "replay must run at least one turn: {record}"
    );
    assert_eq!(outcome, "Finished batch 1.");
    remove_worktree(&repo.to_string_lossy(), run_id);
}

#[test]
fn local_campaign_rejects_a_non_replay_driver_and_a_mismatched_pin_without_running() {
    for (label, break_driver, break_pin) in [("driver", true, false), ("pin", false, true)] {
        let temp = TempDir::new(&format!("campaign-local-refuse-{label}"));
        let repo = temp.path.join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        let (_commit, recording) = setup_local_campaign_fixture(&repo);
        if break_driver {
            write_file(
                &repo,
                ".offing.json",
                &json!({"autopilot": {"driver": "claude", "tests": [["node", "tests/check.cjs"]]}})
                    .to_string(),
            );
            campaign_support::git_command(&repo.to_string_lossy(), &["add", ".offing.json"]);
            campaign_support::git_command(
                &repo.to_string_lossy(),
                &[
                    "-c",
                    "user.name=Fixture",
                    "-c",
                    "user.email=fixture@example.invalid",
                    "-c",
                    "commit.gpgsign=false",
                    "commit",
                    "-qm",
                    "change driver",
                ],
            );
        }
        let commit = if break_pin {
            "b".repeat(40)
        } else {
            head_commit(&repo.to_string_lossy())
        };
        let state = campaign_state(&commit);
        let mut inputs = RunInputs::new();
        inputs.insert(
            repository_key("https://github.com", "example/repo-0"),
            LocalInput {
                checkout: repo.to_string_lossy().into_owned(),
                recording,
                finding: "container.dockerfile.maintainer".into(),
            },
        );
        let backend = SyntheticBackend::new();
        let events = Arc::new(Mutex::new(Vec::new()));
        let run_backend = LocalRunBackend::with_autopilot(Arc::new(backend.clone()))
            .with_run_tests(fixture_run_tests(backend.clone()))
            .with_create_replay(local_create_replay(Arc::clone(&events)));
        let campaign = local_campaign(&state, &inputs, run_backend);
        let mut row = state["repositories"][0].clone();
        let checkpoint = |_row: &mut Value, _run_id: &str| -> CoreResult<()> { Ok(()) };
        let outcome = campaign.execute(&mut row, &checkpoint).unwrap();
        assert_eq!(
            outcome,
            CampaignResult::Failed {
                reason: "local-execution-refused".into()
            },
            "{label}"
        );
        assert_eq!(backend.replays.load(Ordering::SeqCst), 0);
        assert_eq!(backend.tests.load(Ordering::SeqCst), 0);
        assert!(row.get("run").is_none());
        let branches = campaign_support::git_command(
            &repo.to_string_lossy(),
            &["branch", "--list", "offing/autopilot/*"],
        );
        assert!(branches.trim().is_empty(), "{label}: {branches}");
    }
}

#[test]
fn local_campaign_reports_missing_input_without_creating_a_worktree() {
    let state = campaign_state(&"a".repeat(40));
    let campaign = local_campaign(&state, &RunInputs::new(), LocalRunBackend::default());
    let mut row = state["repositories"][0].clone();
    let checkpoint = |_row: &mut Value, _run_id: &str| -> CoreResult<()> { Ok(()) };
    let outcome = campaign.execute(&mut row, &checkpoint).unwrap();
    assert_eq!(
        outcome,
        CampaignResult::Failed {
            reason: "missing-local-input".into()
        }
    );
}
