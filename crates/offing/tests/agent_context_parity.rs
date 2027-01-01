use indexmap::IndexMap;
use offing::port::agent_memory::events::{
    AGENT_EVENT_SCHEMA_VERSION, digest, is_agent_event, parse_js_time_ms,
};
use offing::port::agent_memory::index::{
    HookObservation, correlation, record_hook_outcome, record_session_end,
};
use offing::port::agent_memory::pending::{HookScan, settle_rejections};
use offing::port::agent_memory::replay::replay_events;
use offing::port::agent_memory::store::{
    StoreOptions, append_event, clear_memory, enable_memory, env_object, is_memory_enabled,
    memory_directory, project_id, read_events,
};
use offing::port::agent_memory::suggestions::{
    RuleVerdict, SuggestOptions, Suggestion, current_verdicts, suggestions,
};
use offing::port::answer_check::contracts::{AnswerBlock, answer_source_line};
use offing::port::answer_check::extract::extract_answer;
use offing::port::answer_check::report::{
    AnswerBlockReport, AnswerCounts, AnswerReport, inline as answer_inline, render_answer_markdown,
    render_check,
};
use offing::port::answer_check::scan::{AnswerCheck, AnswerScanners, scan_answer_block};
use offing::port::answer_check::virtual_path::{
    VirtualPath, infer_yaml_path, snippet_stage_path, valid_virtual_path, virtual_path,
};
use offing::port::instruction_audit::classify::{
    InstructionData, classify_instruction, shell_tokens,
};
use offing::port::instruction_audit::discover::discover_instructions;
use offing::port::instruction_audit::index::{
    AuditScanners, audit_instructions_with, mask_managed,
};
use offing::port::instruction_audit::report::{
    InstructionEvidence, InstructionReport, evidence_line, inline as audit_inline,
    render_instruction_audit,
};
use offing::port::offing_error::PortError;
use offing::port::prompt_segment::{
    PROMPT_MAX_AGE_MS, PromptOptions, parse_prompt_arguments, render_prompt_segment,
};
use offing::port::session_report::aggregate::{SessionInput, aggregate_session};
use offing::port::session_report::contracts::SessionRule;
use offing::port::session_report::redact::{public_token, session_label};
use offing::port::session_report::render::{
    SESSION_FORMATS, escape_markdown, escape_xml, render_session_report,
};
use serde_json::{Map, Value, json};
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let unique = format!(
            "{prefix}-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(unique);
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn string(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn fixed_now() -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::parse_from_rfc3339("2026-12-29T12:00:00Z")
        .unwrap()
        .with_timezone(&chrono::Utc)
}

fn store_env(root: &TempDir) -> Value {
    env_object(&[(
        "OFFING_DATA_DIR",
        &root.path().join("data").to_string_lossy(),
    )])
}

fn base_event(root: &str, event_id: &str, session: &str, at: &str, outcome: &str) -> Value {
    event_with_project(&project_id(root).unwrap(), event_id, session, at, outcome)
}

fn event_with_project(
    project: &str,
    event_id: &str,
    session: &str,
    at: &str,
    outcome: &str,
) -> Value {
    let mut value = json!({
        "schemaVersion": AGENT_EVENT_SCHEMA_VERSION,
        "eventId": event_id,
        "projectId": project,
        "sessionId": session,
        "action": "edit",
        "outcome": outcome,
        "at": at,
        "dataVersion": "bundled",
    });
    if outcome == "rejected" {
        value["dependency"] = json!({"ruleId": "rule.a", "verdict": digest(&["then"])});
    }
    value
}

#[test]
fn agent_event_schema_samples_match_runtime_validation() {
    let dir = repo_root().join("docs/spec/agent-memory/v1/examples");
    for (kind, expected) in [("valid", true), ("invalid", false)] {
        for entry in fs::read_dir(dir.join(kind)).unwrap() {
            let path = entry.unwrap().path();
            let value: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(is_agent_event(&value), expected, "{}", path.display());
        }
    }
    assert_eq!(
        parse_js_time_ms("2026-12-29T10:00:00.123Z"),
        parse_js_time_ms("2026-12-29T10:00:00.123Z")
    );
}

#[test]
fn agent_store_opt_in_concurrency_replay_expiry_and_permissions() {
    let base = TempDir::new("offing-memory-store");
    let first = base.path().join("first");
    let second = base.path().join("second");
    fs::create_dir_all(&first).unwrap();
    fs::create_dir_all(&second).unwrap();
    let first = first.to_string_lossy().into_owned();
    let second = second.to_string_lossy().into_owned();
    let env = store_env(&base);
    let now = fixed_now();
    let make_options = || StoreOptions {
        env: Some(env.clone()),
        now: Some(now),
    };
    let options = make_options();

    let sample = base_event(
        &first,
        "a",
        "session-1",
        "2026-12-29T10:00:00.000Z",
        "passed",
    );
    assert_eq!(append_event(&first, &sample, &options).unwrap(), "disabled");
    assert!(!Path::new(&memory_directory(&first, Some(&env)).unwrap()).exists());

    enable_memory(&first, Some(&env)).unwrap();
    enable_memory(&second, Some(&env)).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let dir = memory_directory(&first, Some(&env)).unwrap();
        assert_eq!(
            fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(
            fs::metadata(format!("{dir}/enabled"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }

    let events: Vec<Value> = (0..40)
        .map(|index| {
            base_event(
                &first,
                &format!("e-{index}"),
                "session-1",
                "2026-12-29T10:00:00.000Z",
                "passed",
            )
        })
        .collect();
    std::thread::scope(|scope| {
        let handles: Vec<_> = events
            .iter()
            .cloned()
            .map(|event| {
                let first = first.clone();
                let options = make_options();
                scope.spawn(move || append_event(&first, &event, &options).unwrap())
            })
            .collect();
        for handle in handles {
            assert_eq!(handle.join().unwrap(), "added");
        }
    });
    let replay = replay_events(&first, &events, &options).unwrap();
    assert_eq!(
        (
            replay.added,
            replay.duplicate,
            replay.disabled,
            replay.invalid
        ),
        (0, 40, 0, 0)
    );
    assert_eq!(read_events(&first, &options).unwrap().events.len(), 40);
    assert_eq!(read_events(&second, &options).unwrap().events.len(), 0);
    assert_eq!(
        append_event(&second, &events[0], &options).unwrap(),
        "invalid"
    );
    let own_second = base_event(
        &second,
        "y",
        "session-1",
        "2026-12-29T10:00:00.000Z",
        "passed",
    );
    assert_eq!(
        append_event(&second, &own_second, &options).unwrap(),
        "added"
    );
    assert!(clear_memory(&first, Some(&env)).unwrap());
    assert_eq!(read_events(&first, &options).unwrap().events.len(), 0);
    assert_eq!(read_events(&second, &options).unwrap().events.len(), 1);

    let expiry_base = TempDir::new("offing-memory-expiry");
    let root = expiry_base.string();
    let expiry_env = store_env(&expiry_base);
    let expiry_options = StoreOptions {
        env: Some(expiry_env.clone()),
        now: Some(now),
    };
    enable_memory(&root, Some(&expiry_env)).unwrap();
    append_event(
        &root,
        &base_event(
            &root,
            "old",
            "session-1",
            "2026-11-01T00:00:00.000Z",
            "passed",
        ),
        &expiry_options,
    )
    .unwrap();
    append_event(
        &root,
        &base_event(
            &root,
            "new",
            "session-1",
            "2026-12-29T10:00:00.000Z",
            "passed",
        ),
        &expiry_options,
    )
    .unwrap();
    let events_dir = Path::new(&memory_directory(&root, Some(&expiry_env)).unwrap()).join("events");
    fs::write(events_dir.join("broken.json"), "{").unwrap();
    let read = read_events(&root, &expiry_options).unwrap();
    assert_eq!(
        read.events
            .iter()
            .map(|event| event["eventId"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["new"]
    );
    assert_eq!(read.malformed, 1);
    let short_env = json!({
        "OFFING_DATA_DIR": expiry_env["OFFING_DATA_DIR"].clone(),
        "OFFING_AGENT_MEMORY_DAYS": "0.01",
    });
    let short = StoreOptions {
        env: Some(short_env),
        now: Some(now),
    };
    assert_eq!(read_events(&root, &short).unwrap().events.len(), 0);
    assert_eq!(read_events(&root, &expiry_options).unwrap().malformed, 1);
}

#[test]
fn agent_store_prune_keeps_rejections_longest() {
    let base = TempDir::new("offing-memory-prune");
    let root = base.string();
    let env = store_env(&base);
    let options = StoreOptions {
        env: Some(env.clone()),
        now: Some(fixed_now()),
    };
    enable_memory(&root, Some(&env)).unwrap();
    let rejected = base_event(
        &root,
        "rejected-oldest",
        "s",
        "2026-12-01T00:00:00.000Z",
        "rejected",
    );
    append_event(&root, &rejected, &options).unwrap();
    for index in 0..1000 {
        let event = base_event(
            &root,
            &format!("p-{index:04}"),
            "s",
            "2026-12-29T10:00:00.000Z",
            "passed",
        );
        append_event(&root, &event, &options).unwrap();
    }
    let read = read_events(&root, &options).unwrap();
    assert_eq!(read.events.len(), 1000);
    assert!(
        read.events
            .iter()
            .any(|event| event["eventId"] == "rejected-oldest")
    );
}

#[test]
fn suggestions_require_two_sessions_and_an_unchanged_verdict() {
    let base = TempDir::new("offing-memory-suggestions");
    let root = base.string();
    let env = store_env(&base);
    let now = fixed_now();
    let options = StoreOptions {
        env: Some(env.clone()),
        now: Some(now),
    };
    enable_memory(&root, Some(&env)).unwrap();
    let add = |event_id: &str, session: &str| {
        append_event(
            &root,
            &base_event(
                &root,
                event_id,
                session,
                "2026-12-29T10:00:00.000Z",
                "rejected",
            ),
            &options,
        )
        .unwrap();
    };
    let options_with = |verdict: Option<&str>| -> SuggestOptions {
        let entries: Vec<(String, RuleVerdict)> = verdict
            .map(|verdict| {
                vec![(
                    "rule.a".to_owned(),
                    RuleVerdict {
                        verdict: verdict.to_owned(),
                        title: "Rule A".to_owned(),
                        replacement: Some("rule.b".to_owned()),
                        source: Some("https://example.com".to_owned()),
                    },
                )]
            })
            .unwrap_or_default();
        let map: IndexMap<String, RuleVerdict> = entries.into_iter().collect();
        SuggestOptions {
            store: options.clone(),
            verdicts: Some(Box::new(move |_ids| Ok(map.clone()))),
        }
    };
    let found = |options: &SuggestOptions| suggestions(&root, options).unwrap().suggestions;
    add("1", "s1");
    add("1", "s1");
    add("2", "s1");
    assert_eq!(found(&options_with(Some(&digest(&["then"])))), vec![]);
    add("3", "s2");
    assert_eq!(
        found(&options_with(Some(&digest(&["then"])))),
        vec![Suggestion {
            rule_id: "rule.a".to_owned(),
            sessions: 2,
            title: "Rule A".to_owned(),
            replacement: Some("rule.b".to_owned()),
            source: Some("https://example.com".to_owned()),
        }]
    );
    assert_eq!(found(&options_with(Some(&digest(&["now"])))), vec![]);
    assert_eq!(found(&options_with(None)), vec![]);
    assert_eq!(read_events(&root, &options).unwrap().events.len(), 3);

    let bundled = offing::port::ebb_data::bundled_rules().unwrap();
    let rule = bundled[0]["id"].as_str().unwrap().to_owned();
    let verdicts = current_verdicts(&[rule.clone(), "no.such.rule".to_owned()]).unwrap();
    assert_eq!(verdicts.len(), 1);
    assert!(verdicts.contains_key(&rule));
    assert_eq!(verdicts[&rule].verdict.len(), 64);
}

#[test]
fn agent_hooks_record_session_end_hook_outcomes_and_pending_markers() {
    let base = TempDir::new("offing-memory-hooks");
    let root = base.string();
    let other = TempDir::new("offing-memory-off");
    let env = store_env(&base);
    let options = StoreOptions {
        env: Some(env.clone()),
        now: Some(fixed_now()),
    };
    enable_memory(&root, Some(&env)).unwrap();
    record_session_end(&json!({"invalid": true}), &root, &options).unwrap();
    assert_eq!(read_events(&root, &options).unwrap().events.len(), 0);
    let payload = json!({"session_id": "s1", "tool_use_id": "tool-1"});
    let ids = correlation(&payload).unwrap();
    assert_eq!(ids.session_id, "s1");
    assert_eq!(ids.change_id, digest(&["tool-1"]));

    record_session_end(&payload, &root, &options).unwrap();
    let events = read_events(&root, &options).unwrap().events;
    assert_eq!(events.len(), 1);
    let session_end = &events[0];
    assert_eq!(session_end["action"], "session-end");
    assert_eq!(session_end["sessionId"], "s1");
    let at = "2026-12-29T12:00:00.000Z";
    assert_eq!(session_end["at"], at);
    assert_eq!(session_end["eventId"], digest(&["s1", "session-end", at]));
    assert_eq!(
        session_end["dataVersion"],
        offing::port::ebb_data::get_active_data().unwrap().info()["version"]
    );

    let observed = HookObservation {
        root: root.clone(),
        outcome: "passed".to_owned(),
        findings: vec![json!({
            "ruleId": "x.rule.a",
            "location": {"path": "a.ts", "line": 1}
        })],
        scan: None,
    };
    record_hook_outcome(&payload, &observed, &options).unwrap();
    let events = read_events(&root, &options).unwrap().events;
    assert_eq!(events.len(), 2);
    let rejected = events
        .iter()
        .find(|event| event["outcome"] == "rejected")
        .unwrap();
    assert_eq!(
        rejected["eventId"],
        digest(&["s1", &ids.change_id, "x.rule.a"])
    );
    assert_eq!(rejected["dependency"], json!({"ruleId": "x.rule.a"}));
    let pending = Path::new(&memory_directory(&root, Some(&env)).unwrap()).join("pending");
    assert_eq!(fs::read_dir(&pending).unwrap().count(), 1);
    for entry in fs::read_dir(&pending).unwrap() {
        let entry = entry.unwrap();
        assert_eq!(fs::read_to_string(entry.path()).unwrap(), "x.rule.a");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                entry.metadata().unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
    }

    let fixed = HookObservation {
        root: root.clone(),
        outcome: "passed".to_owned(),
        findings: vec![],
        scan: Some(HookScan {
            files: vec!["a.ts".to_owned()],
            findings: vec![],
        }),
    };
    record_hook_outcome(&payload, &fixed, &options).unwrap();
    let events = read_events(&root, &options).unwrap().events;
    assert_eq!(events.len(), 3);
    let passed = events
        .iter()
        .find(|event| event["eventId"] == digest(&["s1", &ids.change_id, "x.rule.a", "passed"]))
        .unwrap();
    assert_eq!(passed["outcome"], "passed");
    assert_eq!(passed["dependency"], json!({"ruleId": "x.rule.a"}));
    assert_eq!(fs::read_dir(&pending).unwrap().count(), 0);

    let payload_without_tool = json!({"sessionId": "s2"});
    let fallback = HookObservation {
        root: root.clone(),
        outcome: "no-data".to_owned(),
        findings: vec![],
        scan: None,
    };
    record_hook_outcome(&payload_without_tool, &fallback, &options).unwrap();
    let events = read_events(&root, &options).unwrap().events;
    assert_eq!(events.len(), 4);
    let change = digest(&[serde_json::to_string(&payload_without_tool)
        .unwrap()
        .as_str()]);
    assert!(
        events
            .iter()
            .any(|event| event["eventId"] == digest(&["s2", &change]))
    );
    record_hook_outcome(&json!({}), &fallback, &options).unwrap();
    assert_eq!(read_events(&root, &options).unwrap().events.len(), 4);

    let off_env = store_env(&other);
    let off_options = StoreOptions {
        env: Some(off_env),
        now: Some(fixed_now()),
    };
    record_session_end(&payload, &other.string(), &off_options).unwrap();
    record_hook_outcome(&payload, &fixed, &off_options).unwrap();
    assert!(!is_memory_enabled(&other.string(), Some(&off_options.env.unwrap())).unwrap());

    let pending_base = TempDir::new("offing-memory-pending");
    let pending_root = pending_base.string();
    let pending_env = store_env(&pending_base);
    let pending_options = StoreOptions {
        env: Some(pending_env),
        now: Some(fixed_now()),
    };
    let rejected = vec![
        json!({"ruleId": "r1", "location": {"path": "a.ts"}}),
        json!({"ruleId": "r2", "location": {"path": "b.ts"}}),
        json!({"ruleId": "r3", "location": {"path": "a.ts"}}),
    ];
    let cleared = settle_rejections(
        &pending_root,
        "session-1",
        &rejected,
        Some(&HookScan {
            files: vec!["a.ts".to_owned()],
            findings: vec![json!({"ruleId": "r3", "location": {"path": "a.ts"}})],
        }),
        &pending_options,
    )
    .unwrap();
    assert_eq!(cleared, vec!["r1"]);
    let cleared = settle_rejections(
        &pending_root,
        "session-1",
        &[],
        Some(&HookScan {
            files: vec!["a.ts".to_owned(), "b.ts".to_owned()],
            findings: vec![],
        }),
        &pending_options,
    )
    .unwrap();
    assert_eq!(cleared, vec!["r2", "r3"]);
}

#[test]
fn answer_extraction_handles_fences_comments_headings_and_limits() {
    let mixed = fs::read_to_string(repo_root().join("tests/fixtures/ai-answer-check-03d/mixed.md"))
        .unwrap();
    let parsed = extract_answer(&mixed);
    assert_eq!(parsed, extract_answer(&mixed.replace('\n', "\r\n")));
    assert_eq!(parsed.blocks.len(), 4);
    let docker = &parsed.blocks[0];
    let workflow = &parsed.blocks[1];
    assert_eq!(docker.sections, vec!["Private acceptance fixture"]);
    assert_eq!(
        docker.virtual_path.as_deref(),
        Some("containers/Dockerfile")
    );
    assert_eq!(answer_source_line(docker, 1), 4);
    assert_eq!(
        workflow.virtual_path.as_deref(),
        Some(".github/workflows/example.yml")
    );
    assert_eq!(answer_source_line(workflow, 4), 11);
    assert_eq!(parsed.blocks[2].kind, "shell");
    assert_eq!(
        parsed.blocks[3].reason.as_deref(),
        Some("unsupported-language")
    );
    let incomplete = extract_answer("~~~sh\r\nnpm install request").blocks;
    assert_eq!(incomplete[0].reason.as_deref(), Some("unclosed-fence"));
    assert_eq!(incomplete[0].content_line, 2);

    let lf = [
        "# Setup",
        "~~~dockerfile file=containers/Dockerfile",
        "FROM node:16",
        "~~~",
        "````bash",
        "# shell",
        "$ npm install request@2.88.2",
        "````",
        "```json file=../escape.json",
        "{}",
        "```",
        "```haskell",
        "main = pure ()",
        "```",
        "```yaml",
        "kind: Deployment",
        "apiVersion: apps/v1",
        "```",
        "```bash",
        "git status",
    ]
    .join("\n");
    let lf_parsed = extract_answer(&lf);
    assert_eq!(lf_parsed, extract_answer(&lf.replace('\n', "\r\n")));
    let summary: Vec<(usize, i64, i64, &str)> = lf_parsed
        .blocks
        .iter()
        .map(|block| {
            (
                block.number,
                block.line,
                block.content_line,
                block.kind.as_str(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (1, 2, 3, "typed"),
            (2, 5, 6, "shell"),
            (3, 9, 10, "unavailable"),
            (4, 12, 13, "unavailable"),
            (5, 15, 16, "typed"),
            (6, 19, 20, "unavailable"),
        ]
    );
    assert_eq!(
        lf_parsed.blocks[0].virtual_path.as_deref(),
        Some("containers/Dockerfile")
    );
    assert_eq!(
        lf_parsed.blocks[2].reason.as_deref(),
        Some("invalid-virtual-path")
    );
    assert_eq!(
        lf_parsed.blocks[3].reason.as_deref(),
        Some("unsupported-language")
    );
    assert_eq!(
        lf_parsed.blocks[4].virtual_path.as_deref(),
        Some("deployment.yaml")
    );
    assert_eq!(
        lf_parsed.blocks[5].reason.as_deref(),
        Some("unclosed-fence")
    );
    let package = lf_parsed
        .blocks
        .iter()
        .flat_map(classify_instruction)
        .find(|instruction| instruction.kind() == "package")
        .unwrap();
    assert_eq!(package.line, 7);
    assert_eq!(package.dependency().unwrap()["purl"], "pkg:npm/request");
    assert_eq!(package.dependency().unwrap()["version"], "2.88.2");

    let hidden = [
        "<!-- npm install request@2.88.2 -->",
        "<!--",
        "npm install request@2.88.2",
        "-->",
        "> npm install request@2.88.2",
        "## Historical",
        "Use `npm install request@2.88.2`.",
        "## Current",
        "Install an npm dependency.",
        "```sh",
        "  ",
        "```",
        "~~~sh",
        "$ npm install 'request@2.88.2'",
        "~~~",
    ]
    .join("\n");
    let hidden_parsed = extract_answer(&hidden);
    assert_eq!(hidden_parsed.blocks.len(), 4);
    assert!(hidden_parsed.blocks[0].historical);
    assert_eq!(hidden_parsed.blocks[0].kind, "inline");
    assert_eq!(hidden_parsed.blocks[1].kind, "prose");
    assert_eq!(
        hidden_parsed.blocks[2].reason.as_deref(),
        Some("empty-block")
    );
    let shell_tokens_command = shell_tokens(&hidden_parsed.blocks[3].content);
    assert_eq!(
        shell_tokens_command,
        vec!["npm", "install", "request@2.88.2"]
    );
    assert!(
        classify_instruction(&hidden_parsed.blocks[0])[0]
            .reason()
            .is_some()
    );

    assert_eq!(
        extract_answer(&"x".repeat(1_000_001)).truncated.as_deref(),
        Some("byte-limit")
    );
    let capped = extract_answer(&"~~~sh\nnpm install request\n~~~\n".repeat(101));
    assert_eq!(capped.truncated.as_deref(), Some("block-limit"));
    assert_eq!(capped.blocks.len(), 100);
}

#[test]
fn answer_virtual_paths_and_classification_follow_the_contract() {
    for candidate in [
        "../test.js",
        "/absolute.js",
        "C:\\file.js",
        "C:drive.js",
        ".git/config",
        "nul",
        "x//file",
        ".",
    ] {
        assert!(!valid_virtual_path(candidate), "{candidate}");
    }
    assert!(valid_virtual_path(".github/workflows/test.yml"));
    assert_eq!(
        virtual_path("dockerfile", None, ""),
        VirtualPath::Path("Dockerfile".to_owned())
    );
    assert_eq!(
        virtual_path("haskell", Some("x.hs"), "main = pure ()"),
        VirtualPath::Reason("unsupported-language".to_owned())
    );
    assert_eq!(
        virtual_path("yaml", Some("file=../escape.json"), "kind: Deployment"),
        VirtualPath::Reason("invalid-virtual-path".to_owned())
    );
    assert_eq!(
        infer_yaml_path("jobs:\n  test:\n    steps:\n      - uses: actions/checkout@v2"),
        Some(".github/workflows/example.yml".to_owned())
    );
    assert_eq!(
        infer_yaml_path("apiVersion: v1\nkind: Deployment"),
        Some("deployment.yaml".to_owned())
    );
    assert_eq!(
        snippet_stage_path("yaml", ".github/workflows/test.yml", "name: x"),
        Some(".github/workflows/example.yml".to_owned())
    );
    assert_eq!(
        snippet_stage_path("yaml", ".gitlab-ci.yml", "name: x"),
        Some(".gitlab-ci.yml".to_owned())
    );
    assert_eq!(
        snippet_stage_path("yaml", "unknown.yml", "name: example"),
        None
    );

    let blocks = extract_answer(
        "```sh\n# comment\nnvm use 16\npyenv install 3.12.1\nnpm install --save request@2.88.2\npip3 install requests==2.31.0\nmake bootstrap\n```",
    )
    .blocks;
    let instructions = classify_instruction(&blocks[0]);
    assert_eq!(instructions.len(), 5);
    assert!(
        matches!(instructions[0].data, InstructionData::Runtime { ref path, ref content } if path == ".nvmrc" && content == "16\n")
    );
    assert!(
        matches!(instructions[1].data, InstructionData::Runtime { ref path, ref content } if path == ".python-version" && content == "3.12.1\n")
    );
    let request = instructions[2].dependency().unwrap();
    assert_eq!(request["purl"], "pkg:npm/request");
    assert_eq!(request["version"], "2.88.2");
    let requests = instructions[3].dependency().unwrap();
    assert_eq!(requests["purl"], "pkg:pypi/requests");
    assert_eq!(requests["version"], "2.31.0");
    assert_eq!(instructions[4].kind(), "unknown");
    assert_eq!(instructions[4].reason(), Some("unsupported-command"));
}

#[test]
fn answer_scan_and_report_use_injected_scanners_and_redact_errors() {
    let mixed = fs::read_to_string(repo_root().join("tests/fixtures/ai-answer-check-03d/mixed.md"))
        .unwrap();
    let blocks = extract_answer(&mixed).blocks;
    let seen_paths = Rc::new(RefCell::new(Vec::new()));
    let seen_clone = Rc::clone(&seen_paths);
    let scanners = AnswerScanners::new(
        move |input| {
            let path = input["path"].as_str().unwrap_or("").to_owned();
            seen_clone.borrow_mut().push(path.clone());
            match path.as_str() {
                "Dockerfile" => Ok(json!({
                    "schemaVersion": "offing.check-snippet.v1",
                    "path": path,
                    "findings": [{
                        "ruleId": "container.node.eol-21-and-older",
                        "title": "Node 21 EOL",
                        "severity": "critical",
                        "sources": [{"url": "https://example.com/node"}],
                        "location": {"path": path, "line": 1}
                    }],
                    "message": ""
                })),
                ".github/workflows/example.yml" => Ok(json!({
                    "schemaVersion": "offing.check-snippet.v1",
                    "path": path,
                    "findings": [{
                        "ruleId": "github-actions.checkout.node12",
                        "title": "checkout node12",
                        "severity": "high",
                        "sources": [{"url": "https://example.com/checkout"}],
                        "location": {"path": path, "line": 4},
                        "replacement": "actions/checkout@v4"
                    }],
                    "message": ""
                })),
                _ => Err(PortError::plain("unexpected snippet path")),
            }
        },
        |input| match input["purl"].as_str().unwrap_or("") {
            "pkg:npm/request" => Ok(json!({
                "schemaVersion": "offing.check.v1",
                "status": "affected",
                "findings": [{
                    "ruleId": "npm.package.request.deprecated",
                    "title": "request deprecated",
                    "severity": "medium",
                    "sources": [{"url": "https://example.com/request"}],
                    "suggestedVersion": "2.88.3",
                    "fixCommand": "upgrade-request@2.88.3"
                }]
            })),
            "pkg:npm/unique-offing-no-data-example" => Ok(json!({
                "schemaVersion": "offing.check.v1",
                "status": "no-data",
                "findings": []
            })),
            _ => Ok(json!({
                "schemaVersion": "offing.check.v1",
                "status": "not-affected",
                "findings": []
            })),
        },
    );

    let docker = scan_answer_block(&blocks[0], 300, Some(&scanners));
    assert!(!docker.truncated);
    let docker_finding = &docker.checks[0].findings[0];
    assert_eq!(docker_finding.rule_id, "container.node.eol-21-and-older");
    assert_eq!(docker_finding.line, 4);
    assert_eq!(docker_finding.local_line, 1);
    assert!(docker_finding.sources[0]["url"].as_str().is_some());
    let docker_json = serde_json::to_value(&docker.checks[0]).unwrap();
    let keys: Vec<&str> = docker_json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, vec!["line", "localLine", "outcome", "findings"]);
    let finding_json = serde_json::to_value(docker_finding).unwrap();
    assert_eq!(
        finding_json
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec![
            "localLine",
            "line",
            "ruleId",
            "title",
            "severity",
            "sources"
        ]
    );

    let workflow = scan_answer_block(&blocks[1], 300, Some(&scanners));
    assert_eq!(workflow.checks[0].line, 8);
    let workflow_finding = &workflow.checks[0].findings[0];
    assert_eq!(workflow_finding.line, 11);
    assert_eq!(workflow_finding.local_line, 4);
    assert_eq!(
        workflow_finding.replacement.as_deref(),
        Some("actions/checkout@v4")
    );

    let shell = scan_answer_block(&blocks[2], 300, Some(&scanners));
    assert_eq!(
        shell
            .checks
            .iter()
            .map(|check| check.outcome.as_str())
            .collect::<Vec<_>>(),
        vec!["finding", "no-data", "unsupported"]
    );
    assert_eq!(
        shell.checks[0].findings[0].suggested_version.as_deref(),
        Some("2.88.3")
    );
    assert_eq!(
        shell.checks[0].findings[0].fix_command.as_deref(),
        Some("upgrade-request@2.88.3")
    );
    assert_eq!(shell.checks[1].line, 16);
    assert_eq!(shell.checks[2].line, 17);
    assert_eq!(shell.checks[2].local_line, Some(3));
    assert_eq!(
        shell.checks[2].reason.as_deref(),
        Some("unsupported-command")
    );
    assert_eq!(
        seen_paths.borrow().as_slice(),
        ["Dockerfile", ".github/workflows/example.yml"]
    );

    let unsupported = scan_answer_block(&blocks[3], 300, Some(&scanners));
    assert_eq!(unsupported.checks[0].outcome, "unsupported");
    assert_eq!(
        unsupported.checks[0].reason.as_deref(),
        Some("unsupported-language")
    );
    assert_eq!(unsupported.checks[0].local_line, None);
    let unsupported_json = serde_json::to_value(&unsupported.checks[0]).unwrap();
    assert_eq!(
        unsupported_json
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["line", "outcome", "reason", "findings"]
    );

    let error_scanners = AnswerScanners::new(
        |_| Err(PortError::plain("PRIVATE_PAYLOAD")),
        |_| {
            Ok(json!({
                "schemaVersion": "offing.check.v1",
                "status": "not-affected",
                "findings": []
            }))
        },
    );
    let failed_docker = scan_answer_block(&blocks[0], 300, Some(&error_scanners));
    assert_eq!(failed_docker.checks[0].outcome, "error");
    assert_eq!(
        failed_docker.checks[0].reason.as_deref(),
        Some("evaluation-failed")
    );
    let failed_shell = scan_answer_block(&blocks[2], 300, Some(&error_scanners));
    assert_eq!(failed_shell.checks[0].outcome, "checked");
    assert_eq!(failed_shell.checks[2].outcome, "unsupported");
    assert!(
        !serde_json::to_string(&failed_docker)
            .unwrap()
            .contains("PRIVATE_PAYLOAD")
    );

    let report = AnswerReport {
        schema_version: "offing.answer-check.v1".to_owned(),
        ebb_data_version: "bundled".to_owned(),
        truncated: None,
        counts: AnswerCounts {
            checked: 3,
            with_findings: 3,
            skipped: 1,
            errors: 0,
        },
        blocks: vec![
            AnswerBlockReport {
                number: 1,
                kind: "typed".to_owned(),
                line: 3,
                content_line: 4,
                virtual_path: Some("containers/Dockerfile".to_owned()),
                checks: docker.checks,
            },
            AnswerBlockReport {
                number: 2,
                kind: "typed".to_owned(),
                line: 7,
                content_line: 8,
                virtual_path: Some(".github/workflows/example.yml".to_owned()),
                checks: workflow.checks,
            },
            AnswerBlockReport {
                number: 3,
                kind: "shell".to_owned(),
                line: 14,
                content_line: 15,
                virtual_path: None,
                checks: shell.checks,
            },
            AnswerBlockReport {
                number: 4,
                kind: "unavailable".to_owned(),
                line: 20,
                content_line: 21,
                virtual_path: None,
                checks: unsupported.checks,
            },
        ],
    };
    let markdown = render_answer_markdown(&report);
    assert!(
        markdown.contains("- Line 11 · checkout node12 (high, github-actions.checkout.node12)")
    );
    assert!(markdown.contains("Line 20 · unsupported · unsupported-language"));
    assert!(markdown.contains("github-actions.checkout.node12"));
    let serialized = serde_json::to_string(&report).unwrap() + &markdown;
    for leaked in [
        "Private acceptance fixture",
        "PRIVATE_PAYLOAD",
        "SENTINEL",
        "npm install",
    ] {
        assert!(!serialized.contains(leaked), "{leaked}");
    }
    assert_eq!(answer_inline("a`b<pre>|c\n"), "a\\`b\\<pre\\>\\|c ");
    assert_eq!(
        render_check(&AnswerCheck {
            line: 1,
            local_line: None,
            outcome: "unsupported".to_owned(),
            reason: Some("unsupported-language".to_owned()),
            findings: vec![],
        }),
        vec!["- Line 1 · unsupported · unsupported-language"]
    );

    let repeated = format!("~~~sh\n{}~~~\n", "npm install request@2.88.2\n".repeat(301));
    let caps = extract_answer(&repeated).blocks;
    let capped_scan = scan_answer_block(&caps[0], 300, Some(&error_scanners));
    assert!(capped_scan.truncated);
    assert_eq!(capped_scan.checks.len(), 300);
    assert_eq!(capped_scan.checks.last().unwrap().line, 301);

    let coverage = [
        "# Historical",
        "npm install request",
        "# Current",
        "~~~sh",
        "# comment only",
        "~~~",
        "```yaml file=unknown.yml",
        "name: example",
        "```",
        "```dockerfile",
        "FROM node:16",
    ]
    .join("\n");
    let coverage_blocks = extract_answer(&coverage).blocks;
    let reasons: Vec<Option<String>> = coverage_blocks
        .iter()
        .map(|block| {
            scan_answer_block(block, 300, Some(&scanners))
                .checks
                .into_iter()
                .next()
                .and_then(|check| check.reason)
        })
        .collect();
    assert_eq!(
        reasons,
        vec![
            Some("historical-or-negative-example".to_owned()),
            Some("no-recognized-command".to_owned()),
            Some("unsupported-virtual-file".to_owned()),
            Some("unclosed-fence".to_owned()),
        ]
    );
}

fn instruction_scanners() -> AuditScanners {
    AuditScanners::new(
        |input| {
            let path = input["path"].as_str().unwrap_or("");
            let finding = match path {
                ".nvmrc" => Some(json!({
                    "ruleId": "nodejs.eol-16",
                    "title": "Node 16 EOL",
                    "severity": "critical",
                    "sources": [{"url": "https://nodejs.org/eol"}],
                    "location": {"path": path, "line": 1}
                })),
                "Dockerfile" => Some(json!({
                    "ruleId": "container.node.eol-21-and-older",
                    "title": "Node image EOL",
                    "severity": "high",
                    "sources": [{"url": "https://example.com/container"}],
                    "location": {"path": path, "line": 1}
                })),
                _ => None,
            };
            Ok(json!({
                "schemaVersion": "offing.check-snippet.v1",
                "path": path,
                "findings": finding.into_iter().collect::<Vec<_>>(),
                "message": ""
            }))
        },
        |input| {
            if input["purl"] == "pkg:npm/request" {
                Ok(json!({
                    "schemaVersion": "offing.check.v1",
                    "status": "affected",
                    "findings": [{
                        "ruleId": "npm.package.request.deprecated",
                        "title": "request deprecated",
                        "severity": "high",
                        "sources": [{"url": "https://example.com/evidence"}],
                        "replacement": "@request/api"
                    }]
                }))
            } else {
                Ok(json!({
                    "schemaVersion": "offing.check.v1",
                    "status": "no-data",
                    "findings": []
                }))
            }
        },
    )
}

#[test]
fn instruction_discovery_and_audit_match_the_fixture_with_injected_scanners() {
    let fixture = repo_root().join("tests/fixtures/agent-instruction-audit-02d");
    let discovered = discover_instructions(&fixture.to_string_lossy()).unwrap();
    let candidates: Vec<&str> = discovered
        .candidates
        .iter()
        .map(|candidate| candidate.path.as_str())
        .collect();
    assert_eq!(
        candidates,
        vec![
            ".cursor/rules/worker.mdc",
            ".github/copilot-instructions.md",
            "AGENTS.md",
            "CLAUDE.md",
            "nested/SKILL.md"
        ]
    );
    assert!(discovered.issues.is_empty());

    let scanners = instruction_scanners();
    let report = audit_instructions_with(&fixture.to_string_lossy(), &scanners).unwrap();
    assert_eq!(report.schema_version, "offing.instruction-audit.v1");
    assert_eq!(
        report
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        candidates
    );
    let findings: Vec<String> = report
        .evidence
        .iter()
        .filter(|item| item.status == "finding")
        .map(|item| format!("{}:{}", item.path, item.line))
        .collect();
    assert_eq!(
        findings,
        vec![
            ".cursor/rules/worker.mdc:4",
            ".github/copilot-instructions.md:9",
            "AGENTS.md:5",
            "CLAUDE.md:4",
            "nested/SKILL.md:4"
        ]
    );
    for finding in report
        .evidence
        .iter()
        .filter(|item| item.status == "finding")
    {
        assert!(
            finding.source.as_ref().unwrap()["url"]
                .as_str()
                .unwrap()
                .starts_with("https://")
        );
    }
    let non_findings: Vec<(i64, Option<&str>)> = report
        .evidence
        .iter()
        .filter(|item| item.status != "finding")
        .map(|item| (item.line, item.reason.as_deref()))
        .collect();
    assert_eq!(
        non_findings,
        vec![
            (3, Some("ambiguous-prose")),
            (6, Some("unsupported-command")),
            (9, Some("historical-or-negative-example"))
        ]
    );

    let json = render_instruction_audit(&report, true);
    assert!(json.ends_with("\n"));
    assert!(json.starts_with("{\n  \"schemaVersion\""));
    let parsed: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed, serde_json::to_value(&report).unwrap());
    let markdown = render_instruction_audit(&report, false);
    for finding in report
        .evidence
        .iter()
        .filter(|item| item.status == "finding")
    {
        assert!(markdown.contains(&format!("{}:{}", finding.path, finding.line)));
    }
    for leaked in ["npm install", "FROM node", "nvm use"] {
        assert!(!json.contains(leaked));
        assert!(!markdown.contains(leaked));
    }
}

#[test]
fn instruction_discovery_reports_ignored_files_symlinks_and_bad_configs() {
    let base = TempDir::new("offing-instruction-issues");
    let project = base.path().join("project");
    let external = base.path().join("external");
    fs::create_dir_all(project.join(".cursor/rules")).unwrap();
    fs::create_dir_all(project.join("ignored")).unwrap();
    fs::create_dir_all(project.join("vendor")).unwrap();
    fs::create_dir_all(project.join("node_modules")).unwrap();
    fs::create_dir_all(project.join("nested")).unwrap();
    fs::create_dir_all(&external).unwrap();
    fs::write(project.join(".offing.json"), r#"{"ignore":["ignored/"]}"#).unwrap();
    fs::write(project.join("AGENTS.md"), "root").unwrap();
    fs::write(project.join("ignored/AGENTS.md"), "ignored").unwrap();
    fs::write(project.join("vendor/AGENTS.md"), "vendor").unwrap();
    fs::write(project.join("node_modules/AGENTS.md"), "modules").unwrap();
    fs::write(project.join("nested/AGENTS.md"), "nested").unwrap();
    fs::write(project.join("nested/.offing.json"), "{").unwrap();
    fs::write(project.join(".cursor/rules/notes.txt"), "notes").unwrap();
    fs::write(external.join("AGENTS.md"), "external").unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&external, project.join("external")).unwrap();
        std::os::unix::fs::symlink(external.join("AGENTS.md"), project.join("CLAUDE.md")).unwrap();
    }
    let discovered = discover_instructions(&project.to_string_lossy()).unwrap();
    assert_eq!(
        discovered
            .candidates
            .iter()
            .map(|candidate| candidate.path.as_str())
            .collect::<Vec<_>>(),
        vec!["AGENTS.md", "nested/AGENTS.md"]
    );
    let mut reasons: Vec<String> = discovered
        .issues
        .iter()
        .map(|issue| issue.reason.clone())
        .collect();
    reasons.sort();
    #[cfg(unix)]
    assert_eq!(
        reasons,
        vec![
            "invalid-ignore-config",
            "symlink",
            "symlink",
            "unsupported-format"
        ]
    );
    #[cfg(not(unix))]
    assert_eq!(reasons, vec!["invalid-ignore-config", "unsupported-format"]);
    assert!(discovered.issues.iter().any(|issue| {
        issue.reason == "invalid-ignore-config" && issue.path == "nested/.offing.json"
    }));

    assert_eq!(
        mask_managed("a\n<!-- offing:begin -->\nsecret\n<!-- offing:end -->\nb"),
        "a\n\n\n\nb"
    );
    assert_eq!(
        shell_tokens("$ npm install 'a'"),
        vec!["npm", "install", "a"]
    );
    assert!(
        format!(
            "{:?}",
            classify_instruction(&AnswerBlock {
                number: 1,
                kind: "prose".to_owned(),
                line: 1,
                content_line: 1,
                sections: vec![],
                historical: false,
                language: None,
                virtual_path: None,
                reason: None,
                content: String::new(),
            })
        )
        .contains("ambiguous-prose")
    );

    assert_eq!(audit_inline("a<b>|\x01"), "a\\<b\\>\\| ");
    let item = InstructionEvidence {
        path: "a|b.md".to_owned(),
        section: vec!["Sec<1>".to_owned()],
        line: 2,
        kind: "package".to_owned(),
        status: "finding".to_owned(),
        reason: None,
        rule_id: Some("r.1".to_owned()),
        title: Some("T*x".to_owned()),
        severity: None,
        source: Some(json!({"url": "https://example.com/a"})),
        replacement: Some("R_y".to_owned()),
    };
    let line = evidence_line(&item);
    assert_eq!(
        line,
        "- a\\|b.md:2 · Sec\\<1\\> · package · finding · T\\*x (info) · <https://example.com/a> · Replacement R\\_y"
    );
    let synthetic = InstructionReport {
        schema_version: "offing.instruction-audit.v1".to_owned(),
        ebb_data_version: "v1".to_owned(),
        files: vec![],
        evidence: vec![item],
        issues: vec![],
    };
    assert_eq!(
        render_instruction_audit(&synthetic, false),
        "# Offing instruction audit\n\n0 files, 1 findings · Ebb v1\n\n- a\\|b.md:2 · Sec\\<1\\> · package · finding · T\\*x (info) · <https://example.com/a> · Replacement R\\_y\n"
    );
}

fn fixture_session_events(project_id: &str) -> Vec<Value> {
    let raw =
        fs::read_to_string(repo_root().join("tests/fixtures/agent-session-report-05a/events.json"))
            .unwrap();
    let rows: Vec<Value> = serde_json::from_str(&raw).unwrap();
    rows.into_iter()
        .map(|row| {
            let object = row.as_object().unwrap();
            let mut event = Map::new();
            event.insert(
                "schemaVersion".to_owned(),
                Value::String(AGENT_EVENT_SCHEMA_VERSION.to_owned()),
            );
            event.insert(
                "eventId".to_owned(),
                object.get("eventId").cloned().unwrap(),
            );
            event.insert("projectId".to_owned(), Value::String(project_id.to_owned()));
            event.insert(
                "sessionId".to_owned(),
                object.get("sessionId").cloned().unwrap(),
            );
            if let Some(change) = object.get("changeId") {
                event.insert("changeId".to_owned(), change.clone());
            }
            event.insert(
                "action".to_owned(),
                object
                    .get("action")
                    .cloned()
                    .unwrap_or_else(|| Value::String("edit".to_owned())),
            );
            if let Some(outcome) = object.get("outcome") {
                event.insert("outcome".to_owned(), outcome.clone());
            }
            if let Some(rule) = object.get("rule") {
                event.insert(
                    "dependency".to_owned(),
                    json!({"ruleId": rule.as_str().unwrap()}),
                );
            }
            event.insert("at".to_owned(), object.get("at").cloned().unwrap());
            event.insert(
                "dataVersion".to_owned(),
                Value::String("bundled".to_owned()),
            );
            Value::Object(event)
        })
        .collect()
}

#[test]
fn session_report_aggregates_concurrent_sessions_and_redacts_identities() {
    let project_id = digest(&["project"]);
    let events = fixture_session_events(&project_id);
    let report = |session: &str, input: Vec<Value>| {
        aggregate_session(&SessionInput {
            project_id: project_id.clone(),
            session_id: session.to_owned(),
            events: input,
            malformed: None,
            suggested_rules: None,
        })
    };
    let a = report("a", events.clone());
    assert_eq!(a.status, "closed");
    assert_eq!(a.counts.preventions, 2);
    assert_eq!(a.counts.suggestions, 0);
    assert_eq!(a.counts.confirmed_fixes, 1);
    assert_eq!(a.counts.remaining, 1);
    assert_eq!(a.checks.passed, 2);
    assert_eq!(a.checks.rejected, 2);
    assert_eq!(a.coverage.events, 5);
    assert_eq!(a.coverage.duplicates, 1);
    assert_eq!(a.coverage.unattributed, 1);
    assert_eq!(a.coverage.malformed, 0);
    let b = report("b", events.clone());
    assert_eq!(b.status, "open");
    assert_eq!(b.counts.preventions, 1);
    assert_eq!(b.counts.remaining, 1);
    let mut reversed = events.clone();
    reversed.reverse();
    assert_eq!(report("a", reversed), a);

    let other = fixture_session_events(&digest(&["other"]));
    assert_eq!(report("a", other).status, "no-events");
    assert_eq!(report("missing", events.clone()).status, "no-events");
    let mut malformed = events.clone();
    malformed.push(json!({"sessionId": "a"}));
    malformed.push(Value::Null);
    assert_eq!(report("a", malformed).coverage.malformed, 2);

    let suggested = aggregate_session(&SessionInput {
        project_id: project_id.clone(),
        session_id: "a".to_owned(),
        events: events.clone(),
        malformed: Some(0),
        suggested_rules: Some(vec!["rule.fixed".to_owned()]),
    });
    assert_eq!(suggested.counts.suggestions, 1);
    assert!(suggested.rules.iter().any(|rule| rule.suggested));

    let session_id = "alice@example.com";
    let fix = events
        .iter()
        .find(|event| event["eventId"] == "a-fix")
        .unwrap()
        .clone();
    let mut redacted_event = fix;
    redacted_event["sessionId"] = Value::String(session_id.to_owned());
    redacted_event["dataVersion"] = Value::String("/Users/alice".to_owned());
    redacted_event["outcome"] = Value::String("rejected".to_owned());
    let redacted = aggregate_session(&SessionInput {
        project_id: project_id.clone(),
        session_id: session_id.to_owned(),
        events: vec![redacted_event],
        malformed: None,
        suggested_rules: None,
    });
    assert_eq!(redacted.status, "open");
    assert_eq!(redacted.counts.remaining, 1);
    let json = render_session_report(&redacted, "json");
    let markdown = render_session_report(&redacted, "markdown");
    let svg = render_session_report(&redacted, "svg");
    for output in [&json, &markdown, &svg] {
        assert!(!output.contains("alice"));
        assert!(!output.contains("Users"));
    }
    assert!(json.contains("\"remaining\": 1"));
    assert!(!json.ends_with('\n'));
    assert!(markdown.contains("| Remaining findings | 1 |"));
    assert!(markdown.contains("may be incomplete"));
    assert!(svg.contains(">Remaining findings: 1<"));
    assert_eq!(
        redacted.data_versions,
        vec![format!("redacted-{}", session_label("/Users/alice"))]
    );
    assert_eq!(public_token("rule.fixed"), "rule.fixed");
    assert_eq!(
        public_token("alice@example.com"),
        format!("redacted-{}", session_label("alice@example.com"))
    );
    assert_eq!(
        public_token("/Users/alice"),
        format!("redacted-{}", session_label("/Users/alice"))
    );
    assert_eq!(
        session_label("a"),
        digest(&["a"]).chars().take(12).collect::<String>()
    );

    let mut empty = aggregate_session(&SessionInput {
        project_id: project_id.clone(),
        session_id: "a".to_owned(),
        events: vec![],
        malformed: None,
        suggested_rules: None,
    });
    assert_eq!(empty.status, "no-events");
    empty.rules = vec![SessionRule {
        rule_id: "<script>|x".to_owned(),
        rejections: 1,
        status: "remaining".to_owned(),
        suggested: true,
    }];
    assert!(
        !render_session_report(&empty, "svg")
            .to_lowercase()
            .contains("<script>")
    );
    assert!(render_session_report(&empty, "markdown").contains("\\<script\\>\\|x"));
    assert_eq!(escape_markdown("#a[b]|c"), "\\#a\\[b\\]\\|c");
    assert_eq!(escape_xml("&<>\"'"), "&amp;&lt;&gt;&quot;&apos;");
    assert_eq!(SESSION_FORMATS, ["json", "markdown", "svg"]);

    let ended = vec![
        event_with_project(
            &project_id,
            "1",
            "s",
            "2026-12-29T10:00:00.000Z",
            "rejected",
        ),
        {
            let mut end =
                event_with_project(&project_id, "2", "s", "2026-12-29T10:01:00.000Z", "passed");
            end["action"] = json!("session-end");
            end.as_object_mut().unwrap().remove("outcome");
            end.as_object_mut().unwrap().remove("dependency");
            end
        },
        event_with_project(&project_id, "3", "s", "2026-12-29T10:02:00.000Z", "passed"),
    ];
    let resumed = aggregate_session(&SessionInput {
        project_id: project_id.clone(),
        session_id: "s".to_owned(),
        events: ended,
        malformed: None,
        suggested_rules: None,
    });
    assert_eq!(resumed.status, "open");
    let same_time = aggregate_session(&SessionInput {
        project_id: project_id.clone(),
        session_id: "s".to_owned(),
        events: vec![
            event_with_project(
                &project_id,
                "1",
                "s",
                "2026-12-29T10:00:00.000Z",
                "rejected",
            ),
            event_with_project(&project_id, "2", "s", "2026-12-29T10:00:00.000Z", "passed"),
        ],
        malformed: None,
        suggested_rules: None,
    });
    assert_eq!(same_time.counts.confirmed_fixes, 0);
}

fn write_prompt_cache(
    cache: &str,
    repo: &str,
    severities: &[&str],
    scanned_at: chrono::DateTime<chrono::Utc>,
) -> (PathBuf, PathBuf) {
    let scan = offing::port::cache_paths::scan_manifest_file(cache, repo).unwrap();
    fs::create_dir_all(Path::new(&scan).parent().unwrap()).unwrap();
    fs::write(
        &scan,
        serde_json::to_string(&json!({
            "root": repo,
            "scannedAt": scanned_at.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            "detectorSignatures": {}
        }))
        .unwrap(),
    )
    .unwrap();
    let manifest = offing::port::cache_paths::detector_manifest_file(cache, repo, "npm").unwrap();
    fs::create_dir_all(Path::new(&manifest).parent().unwrap()).unwrap();
    let findings: Vec<Value> = severities
        .iter()
        .enumerate()
        .map(|(index, severity)| json!({"id": format!("f{index}"), "severity": severity}))
        .collect();
    fs::write(
        &manifest,
        serde_json::to_string(&json!({
            "detectorId": "npm",
            "files": [{"path": "package.json", "hash": "x"}],
            "findings": findings,
            "unclassified": []
        }))
        .unwrap(),
    )
    .unwrap();
    (PathBuf::from(scan), PathBuf::from(manifest))
}

fn prompt_fixture() -> (TempDir, String, String, chrono::DateTime<chrono::Utc>) {
    let base = TempDir::new("offing-prompt");
    let repo = base.path().join("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    fs::write(repo.join("package.json"), "{}").unwrap();
    let now = chrono::Utc::now();
    let old = SystemTime::now() - Duration::from_secs(60);
    set_mtime(&repo.join("package.json"), old);
    (
        base,
        repo.to_string_lossy().into_owned(),
        repo.parent()
            .unwrap()
            .join("cache")
            .to_string_lossy()
            .into_owned(),
        now,
    )
}

fn set_mtime(path: &Path, time: SystemTime) {
    let file = fs::OpenOptions::new().write(true).open(path).unwrap();
    file.set_modified(time).unwrap();
}

#[test]
fn prompt_arguments_summary_freshness_and_formats_are_exact() {
    let args = |items: &[&str]| -> Result<_, String> {
        parse_prompt_arguments(
            &items
                .iter()
                .map(|item| item.to_string())
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(
        args(&["--format", "xml"]).unwrap_err(),
        "--format must be text or json."
    );
    assert_eq!(args(&["--symbol"]).unwrap_err(), "--symbol needs a value.");
    assert_eq!(args(&["--nope"]).unwrap_err(), "Unknown option: --nope");
    assert_eq!(args(&["a", "b"]).unwrap_err(), "Pass at most one path.");
    let parsed = args(&["--symbol", "X", "--format", "json"]).unwrap();
    assert_eq!(
        parsed.path,
        std::env::current_dir().unwrap().to_string_lossy()
    );
    assert_eq!(parsed.format, "json");
    assert_eq!(parsed.symbol, "X");
    assert_eq!(args(&[]).unwrap().symbol, "⏳");

    let (_base, repo, cache, now) = prompt_fixture();
    let options = |format: &str| PromptOptions {
        path: repo.clone(),
        format: format.to_owned(),
        symbol: "⏳".to_owned(),
        cache_directory: Some(cache.clone()),
        now: Some(now.timestamp_millis()),
    };
    assert_eq!(render_prompt_segment(&options("text")).unwrap(), "");
    assert_eq!(
        render_prompt_segment(&options("json")).unwrap(),
        "{\"schemaVersion\":\"offing.prompt.v1\",\"cached\":false}\n"
    );
    let outside = TempDir::new("offing-prompt-nogit");
    let outside_options = PromptOptions {
        path: outside.string(),
        format: "text".to_owned(),
        symbol: "⏳".to_owned(),
        cache_directory: Some(cache.clone()),
        now: Some(now.timestamp_millis()),
    };
    assert_eq!(render_prompt_segment(&outside_options).unwrap(), "");

    write_prompt_cache(&cache, &repo, &["low", "high", "critical", "medium"], now);
    assert_eq!(render_prompt_segment(&options("text")).unwrap(), "⏳2");
    assert_eq!(
        render_prompt_segment(&options("json")).unwrap(),
        "{\"schemaVersion\":\"offing.prompt.v1\",\"cached\":true,\"total\":4,\"urgent\":2,\"count\":2}\n"
    );

    fs::create_dir_all(Path::new(&repo).join("src")).unwrap();
    let subdir_options = PromptOptions {
        path: Path::new(&repo).join("src").to_string_lossy().into_owned(),
        format: "text".to_owned(),
        symbol: "EOL:".to_owned(),
        cache_directory: Some(cache.clone()),
        now: Some(now.timestamp_millis()),
    };
    assert_eq!(render_prompt_segment(&subdir_options).unwrap(), "EOL:2");

    write_prompt_cache(&cache, &repo, &["low", "medium", "info"], now);
    assert_eq!(render_prompt_segment(&options("text")).unwrap(), "⏳3");
    write_prompt_cache(&cache, &repo, &[], now);
    assert_eq!(render_prompt_segment(&options("text")).unwrap(), "");

    write_prompt_cache(
        &cache,
        &repo,
        &["high"],
        now - chrono::Duration::milliseconds(30_000),
    );
    assert_eq!(render_prompt_segment(&options("text")).unwrap(), "⏳1");
    set_mtime(&Path::new(&repo).join("package.json"), SystemTime::now());
    assert_eq!(render_prompt_segment(&options("text")).unwrap(), "");

    let stale = now - chrono::Duration::milliseconds(PROMPT_MAX_AGE_MS + 60_000);
    set_mtime(
        &Path::new(&repo).join("package.json"),
        SystemTime::now() - Duration::from_secs(600),
    );
    write_prompt_cache(&cache, &repo, &["high"], stale);
    assert_eq!(render_prompt_segment(&options("text")).unwrap(), "");

    fs::write(
        offing::port::cache_paths::scan_manifest_file(&cache, &repo).unwrap(),
        "not json",
    )
    .unwrap();
    assert_eq!(render_prompt_segment(&options("text")).unwrap(), "");
    assert_eq!(
        render_prompt_segment(&options("json")).unwrap(),
        "{\"schemaVersion\":\"offing.prompt.v1\",\"cached\":false}\n"
    );
}
