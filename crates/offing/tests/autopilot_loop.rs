mod campaign_support;

use std::path::Path;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use campaign_support::{
    SyntheticBackend, TempDir, capture_from_evidence, configure_from_evidence,
    create_in_process_replay, head_commit, loop_options, loop_run_tests, publish_terminal_proof,
    setup_loop_fixture, write_recording,
};
use offing::port::autopilot::limits::budget::performance_now;
use offing::port::autopilot::replay::{ReplayBackend, resume_replay_loop, run_replay_loop};
use offing::port::autopilot::state::start_run;
use offing::port::autopilot::worktree::{
    ResumeOutcome, RunLocation, WorktreeBackend, resume_autopilot_worktree_with,
    with_autopilot_worktree_with,
};
use offing::port::github_action::autopilot_evidence::autopilot_evidence;
use offing::port::required::CoreResult;
use serde_json::{Value, json};

struct FinishedRun {
    location: RunLocation,
    record: Value,
    proof: Option<Value>,
}

fn green_turn() -> Value {
    json!({
        "tests/state.txt": "done\n",
        "package.json": format!(
            "{}\n",
            json!({"name": "loop-fixture", "scripts": {"test": "node tests/check.cjs"}})
        )
    })
}

fn phase_turn(phase: &str) -> Value {
    json!({"tests/state.txt": format!("{phase}\n")})
}

fn cleanup(root: &Path, location: &RunLocation) {
    let _ = std::process::Command::new("git")
        .args(["worktree", "remove", "--force"])
        .arg(&location.tree)
        .current_dir(root)
        .output();
    let _ = std::fs::remove_dir_all(&location.directory);
}

fn run_loop(
    temp: &TempDir,
    repo: &Path,
    turns: Vec<Value>,
    allowed: &[&str],
    publish: bool,
) -> FinishedRun {
    let base = head_commit(&repo.to_string_lossy());
    let recording = write_recording(temp.path.as_path(), turns);
    let backend = SyntheticBackend::new();
    let worktree_backend: Rc<dyn WorktreeBackend> = Rc::new(backend.clone());
    let replay_backend: Rc<dyn ReplayBackend> = Rc::new(backend.clone());
    let evidence = Arc::new(Mutex::new(autopilot_evidence(&json!({}), &[])));
    let mut run = start_run(&json!("prepare")).unwrap();
    let mut proof = None;
    let location = with_autopilot_worktree_with(
        &repo.to_string_lossy(),
        &mut run,
        worktree_backend.as_ref(),
        |tree, checkout, run| {
            let options = loop_options(
                recording.clone(),
                None,
                allowed,
                capture_from_evidence(&evidence),
                configure_from_evidence(&evidence),
                create_in_process_replay(None),
                performance_now(),
            );
            run_replay_loop(
                tree,
                checkout,
                run,
                &options,
                Some(loop_run_tests(backend.clone())),
                &replay_backend,
            )?;
            if publish && run["state"] == json!("done") {
                proof = Some(publish_terminal_proof(&evidence, checkout, run, tree)?);
            }
            Ok(())
        },
    )
    .unwrap();
    let record = campaign_support::parse_json_file(Path::new(&location.record));
    assert_eq!(record["checkout"]["baseCommit"], json!(base));
    FinishedRun {
        location,
        record,
        proof,
    }
}

fn resume_loop(
    repo: &Path,
    id: &str,
    recording: &str,
    allowed: &[&str],
) -> CoreResult<ResumeOutcome> {
    let backend = SyntheticBackend::new();
    let worktree_backend: Rc<dyn WorktreeBackend> = Rc::new(backend.clone());
    let replay_backend: Rc<dyn ReplayBackend> = Rc::new(backend.clone());
    let evidence = Arc::new(Mutex::new(autopilot_evidence(&json!({}), &[])));
    resume_autopilot_worktree_with(
        &repo.to_string_lossy(),
        id,
        worktree_backend.as_ref(),
        |tree, checkout, run, before| {
            let options = loop_options(
                recording.to_owned(),
                None,
                allowed,
                capture_from_evidence(&evidence),
                configure_from_evidence(&evidence),
                create_in_process_replay(None),
                performance_now(),
            );
            resume_replay_loop(
                tree,
                checkout,
                run,
                &options,
                before,
                Some(loop_run_tests(backend.clone())),
                &replay_backend,
            )?;
            Ok(())
        },
    )
}

#[test]
fn autopilot_loop_verifies_one_and_three_turn_replays_and_builds_proof() {
    for turns in [
        vec![green_turn()],
        vec![phase_turn("first"), phase_turn("second"), green_turn()],
    ] {
        let temp = TempDir::new("autopilot-loop-success");
        let repo = temp.path.join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        let base = setup_loop_fixture(&repo);
        let finished = run_loop(&temp, &repo, turns.clone(), &["baseline-red"], true);
        let record = &finished.record;
        assert_eq!(record["state"], json!("done"));
        assert_eq!(record["replay"]["turn"], json!(turns.len()));
        assert_eq!(record["replay"]["tests"], json!("passed"));
        assert_eq!(record["replay"]["remaining"], json!(0));
        assert_eq!(record["replay"]["introduced"], json!(0));
        let tree = finished.location.tree.clone();
        let subject = campaign_support::git_command(&tree, &["log", "-1", "--format=%s"])
            .trim()
            .to_owned();
        assert_eq!(
            subject,
            format!("chore: replay Autopilot turn {}", turns.len())
        );
        let history =
            campaign_support::git_command(&tree, &["log", "--format=%s", &format!("{base}..HEAD")]);
        let mut subjects: Vec<&str> = history.lines().collect();
        subjects.reverse();
        let mut expected = vec!["chore: apply Autopilot codemods".to_owned()];
        expected
            .extend((1..=turns.len()).map(|turn| format!("chore: replay Autopilot turn {turn}")));
        assert_eq!(subjects, expected);
        let verify = campaign_support::parse_json_file(
            Path::new(&finished.location.directory)
                .join("final-verify-result.json")
                .as_path(),
        );
        assert_eq!(verify["verdict"], json!("passed"));
        assert_eq!(verify["before"]["commit"], json!(base));
        assert_eq!(verify["after"]["commit"], json!(head_commit(&tree)));
        let proof = finished.proof.expect("proof published");
        let files = proof["files"].as_object().unwrap();
        let proof_text = files.get("offing-proof.json").unwrap().as_str().unwrap();
        let parsed: Value = serde_json::from_str(proof_text).unwrap();
        assert_eq!(parsed["outcome"], json!("done"));
        assert_eq!(parsed["range"]["base"], json!(base));
        assert_eq!(parsed["range"]["head"], json!(head_commit(&tree)));
        assert_eq!(parsed["verify"]["verdict"], json!("passed"));
        assert_eq!(parsed["verify"]["commands"][0]["status"], json!("passed"));
        assert_eq!(
            parsed["testRuns"].as_array().unwrap().len(),
            1,
            "terminal test evidence"
        );
        assert_eq!(parsed["agentRuns"].as_array().unwrap().len(), turns.len());
        assert!(files.keys().any(|name| name.starts_with("offing-log-")));
        assert!(!proof_text.contains("request\": \"2.88.2"));
        cleanup(&repo, &finished.location);
    }
}

#[test]
fn autopilot_loop_resumes_the_same_worktree_with_cumulative_budget() {
    let temp = TempDir::new("autopilot-loop-resume");
    let repo = temp.path.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let base = setup_loop_fixture(&repo);
    let stopped = run_loop(
        &temp,
        &repo,
        vec![phase_turn("first")],
        &["baseline-red"],
        false,
    );
    assert_eq!(stopped.record["state"], json!("stopped"));
    assert_eq!(stopped.record["stopReason"], json!("recording-exhausted"));
    let id = stopped.record["checkout"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let prior_head = head_commit(&stopped.location.tree);
    let state_path = Path::new(&stopped.location.tree).join("tests/state.txt");
    std::fs::write(&state_path, "uncommitted\n").unwrap();
    let dirty_recording = write_recording(temp.path.as_path(), vec![green_turn()]);
    let error = resume_loop(&repo, &id, &dirty_recording, &[]).unwrap_err();
    assert!(
        error.message.contains("unchanged recorded worktree"),
        "{}",
        error.message
    );
    std::fs::write(&state_path, "first\n").unwrap();
    let resumed = resume_loop(&repo, &id, &dirty_recording, &[]).unwrap();
    assert_eq!(resumed.location.tree, stopped.location.tree);
    assert_eq!(resumed.run["state"], json!("done"));
    assert_eq!(resumed.run["replay"]["turn"], json!(2));
    assert_eq!(
        resumed.run["replay"]["usage"],
        json!({"turns": 2, "tokens": 0, "costCents": 0})
    );
    assert_eq!(resumed.run["replay"]["resume"], json!(1));
    assert!(
        resumed.run["replay"]["elapsedMs"].as_f64().unwrap()
            >= stopped.record["replay"]["elapsedMs"].as_f64().unwrap()
    );
    let tree = &resumed.location.tree;
    assert_eq!(
        campaign_support::git_command(tree, &["rev-parse", "HEAD^"]).trim(),
        prior_head
    );
    assert_eq!(
        campaign_support::git_command(tree, &["log", "-1", "--format=%s"]).trim(),
        "chore: replay Autopilot turn 2"
    );
    let verify = campaign_support::parse_json_file(
        Path::new(&resumed.location.directory)
            .join("resume-1-verify-result.json")
            .as_path(),
    );
    assert_eq!(verify["verdict"], json!("passed"));
    assert_eq!(verify["before"]["commit"], json!(base));
    assert_eq!(verify["after"]["commit"], json!(head_commit(tree)));
    assert_eq!(resumed.run["checkout"]["id"], json!(id));
    assert_eq!(resumed.run["replay"]["head"], json!(head_commit(tree)));
    cleanup(&repo, &resumed.location);
}

#[test]
fn autopilot_loop_resume_does_not_replenish_the_turn_budget() {
    let temp = TempDir::new("autopilot-loop-budget");
    let repo = temp.path.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    setup_loop_fixture(&repo);
    let stopped = run_loop(
        &temp,
        &repo,
        vec![phase_turn("one"), phase_turn("two"), phase_turn("three")],
        &["baseline-red"],
        false,
    );
    assert_eq!(stopped.record["stopReason"], json!("recording-exhausted"));
    let id = stopped.record["checkout"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let recording = write_recording(temp.path.as_path(), vec![phase_turn("four"), green_turn()]);
    let resumed = resume_loop(&repo, &id, &recording, &[]).unwrap();
    assert_eq!(resumed.run["stopReason"], json!("run.turns"));
    assert_eq!(resumed.run["replay"]["usage"]["turns"], json!(4));
    let tree = &resumed.location.tree;
    assert_eq!(
        campaign_support::git_command(tree, &["log", "-1", "--format=%s"]).trim(),
        "chore: replay Autopilot turn 4"
    );
    assert_eq!(
        std::fs::read_to_string(Path::new(tree).join("tests/state.txt")).unwrap(),
        "four\n"
    );
    cleanup(&repo, &resumed.location);
}
