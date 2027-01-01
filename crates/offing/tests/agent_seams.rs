use offing::port::agent_hooks::pre_write::{
    SnippetAssessment, SnippetEvaluator, pre_write_response, pre_write_response_with,
};
use offing::port::agent_hooks::session_start::run_session_start_with;
use offing::port::agent_hooks::types::HookFinding;
use offing::port::answer_check::extract::extract_answer;
use offing::port::answer_check::scan::{AnswerScanners, scan_answer_block};
use offing::port::instruction_audit::index::AuditScanners;
use offing::port::offing_error::PortError;
use serde_json::json;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let unique = format!(
            "{prefix}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let path = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

struct ValidGuard;

impl SnippetEvaluator for ValidGuard {
    fn input_problem(&self, path: &str, content: &str) -> Option<String> {
        assert_eq!(path, "app.js");
        assert_eq!(content, "new Buffer(8);\n");
        None
    }

    fn assess(
        &self,
        path: &str,
        content: &str,
        gate: &str,
    ) -> offing::port::offing_error::PortResult<SnippetAssessment> {
        assert_eq!(path, "app.js");
        assert_eq!(content, "new Buffer(8);\n");
        assert_eq!(gate, "medium");
        Ok(SnippetAssessment {
            decision: "block".to_owned(),
            findings: vec![
                HookFinding::from_value(&json!({
                    "id": "rule:app.js:1",
                    "ruleId": "rule",
                    "detector": "test",
                    "title": "Buffer constructor is deprecated",
                    "summary": "",
                    "severity": "medium",
                    "confidence": "exact",
                    "location": { "path": "app.js", "line": 1 },
                    "replacement": "Buffer.alloc",
                    "sources": []
                }))
                .unwrap(),
            ],
        })
    }
}

#[test]
fn agent_guard_and_check_snippet_seams_accept_valid_injected_answers() {
    let temp = TempDir::new("offing-guard-seam");
    let root = temp.path.to_string_lossy().into_owned();
    let payload = json!({
        "hook_event_name": "PreToolUse",
        "cwd": root,
        "tool_name": "Write",
        "tool_input": { "file_path": "app.js", "content": "new Buffer(8);\n" }
    });
    let response = pre_write_response_with(
        "claude-code",
        &payload,
        &json!({}),
        "medium",
        None,
        &ValidGuard,
    )
    .unwrap();
    assert_eq!(response.exit_code, 2);
    assert_eq!(response.stdout, "");
    assert!(response.stderr.contains(
        "Offing found 1 lifecycle issue in app.js:\n1) [medium] Buffer constructor is deprecated — app.js:1\n   Replacement: Buffer.alloc\n\nFix this before continuing; nothing was changed automatically.\n"
    ));
    let deferred =
        pre_write_response("claude-code", &payload, &json!({}), "medium", None).unwrap_err();
    assert!(deferred.message.contains("injected snippet evaluator"));
}

#[test]
fn check_snippet_defaults_are_explicit_and_injected_scanners_accept_valid_answers() {
    let answer = (AnswerScanners::default_scanners().snippet)(&json!({})).unwrap_err();
    assert!(answer.message.contains("checkSnippet is not wired"));
    let audit = (AuditScanners::default_scanners().unwrap().snippet)(&json!({})).unwrap_err();
    assert!(audit.message.contains("checkSnippet is not wired"));

    let scanners = AnswerScanners::new(
        |input| {
            let path = input["path"].as_str().unwrap_or("");
            Ok(json!({
                "schemaVersion": "offing.check-snippet.v1",
                "path": path,
                "findings": [{
                    "ruleId": "container.node.eol-16",
                    "title": "Node 16 EOL",
                    "severity": "high",
                    "sources": [{"url": "https://example.test/node"}],
                    "location": {"path": path, "line": 1}
                }],
                "message": ""
            }))
        },
        |_| Ok(json!({ "status": "no-data", "findings": [] })),
    );
    let mut extracted = extract_answer("```dockerfile\nFROM node:16\n```").blocks;
    let block = extracted.remove(0);
    let scanned = scan_answer_block(&block, 300, Some(&scanners));
    assert_eq!(scanned.checks[0].outcome, "finding");
    assert_eq!(
        scanned.checks[0].findings[0].rule_id,
        "container.node.eol-16"
    );
}

#[test]
fn stack_context_local_seam_accepts_valid_injected_context_and_reports_read_errors() {
    let stack = json!({ "schemaVersion": "offing.stack-context.v1", "status": "known" });
    let mut read_ok = || Ok("{}\n".to_owned());
    let mut provider = || Ok(Some(stack.clone()));
    let response = run_session_start_with(&["claude-code".to_owned()], &mut read_ok, &mut provider);
    assert_eq!(response.exit_code, 0);
    assert_eq!(response.stderr, "");
    assert!(
        response
            .stdout
            .contains("\"hookEventName\":\"SessionStart\"")
    );
    assert!(response.stdout.contains("offing.stack-context.v1"));

    let mut read_error = || Err(PortError::plain("stdin failed"));
    let mut provider = || Ok(Some(stack.clone()));
    let failed =
        run_session_start_with(&["claude-code".to_owned()], &mut read_error, &mut provider);
    assert_eq!(failed.stdout, "");
    assert_eq!(
        failed.stderr,
        "Offing stack context unavailable: the local scan could not be read.\n"
    );
}
