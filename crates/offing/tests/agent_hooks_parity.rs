use offing::port::agent_hooks::claude_code::{
    MAX_FEEDBACK_LINES, claude_code_feedback, parse_claude_code_payload,
};
use offing::port::agent_hooks::cline::{cline_feedback_text, cline_response, parse_cline_payload};
use offing::port::agent_hooks::codex::{
    codex_feedback_text, codex_response, parse_codex_payload, patch_file_names,
};
use offing::port::agent_hooks::copilot::{
    copilot_feedback_text, copilot_response, parse_copilot_payload,
};
use offing::port::agent_hooks::cursor::{cursor_audit_text, cursor_response, parse_cursor_payload};
use offing::port::agent_hooks::devin::{devin_feedback_text, devin_response, parse_devin_payload};
use offing::port::agent_hooks::gemini::{
    gemini_feedback_text, gemini_response, parse_gemini_payload,
};
use offing::port::agent_hooks::hosts;
use offing::port::agent_hooks::index::{FAIL_OPEN, fail_open, findings_for_edit};
use offing::port::agent_hooks::json_edit::{HookJson, insert_hook, remove_hook};
use offing::port::agent_hooks::pending_patch::{
    FilePatch, pending_patches, preview_patch, read_hunks,
};
use offing::port::agent_hooks::pre_write::{
    MAX_SNIPPET_CONTENT_BYTES, PendingFile, SnippetAssessment, SnippetEvaluator,
    meets_guard_threshold, original_content, pending_files, pre_write_response,
    pre_write_response_with, preview_edit, proposed_findings, replace_all_within_limit,
    snippet_input_problem, target_path,
};
use offing::port::agent_hooks::registry::{
    HostModuleEntry, built_in_host_hook, built_in_host_hooks, is_host_module,
    load_host_hooks_from_entries,
};
use offing::port::agent_hooks::session_start::{
    envelope, run_session_start, run_session_start_with,
};
use offing::port::agent_hooks::setup_report::hooks_file_report;
use offing::port::agent_hooks::types::{
    HookEdit, HookFinding, HookResponse, HostAdapter, HostHook, SetupOptions,
};
use offing::port::agent_instructions::{SECTION_BEGIN, SECTION_END, agent_section};
use offing::port::init_agents::{self, InitAgentsOptions, InitClaudeHooksOptions};
use offing::port::offing_error::{PortError, PortResult, js_resolve};
use serde_json::{Map, Value, json};
use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!(
            "offing-{prefix}-{}-{nanos}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn repository(files: &[(&str, &str)]) -> (TempDir, String) {
    let temp = TempDir::new("repo");
    let root = temp.path().join("project");
    fs::create_dir_all(&root).unwrap();
    for (name, contents) in files {
        let path = root.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, contents).unwrap();
    }
    (temp, root.to_string_lossy().into_owned())
}

fn fixture(group: &str, name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/agent-hooks")
        .join(group)
        .join(name);
    fs::read_to_string(path).unwrap()
}

fn payload(group: &str, name: &str) -> Value {
    serde_json::from_str(&fixture(group, name)).unwrap()
}

fn app_root() -> String {
    js_resolve(&["/Users/dev/app"])
}

fn finding_json(id: &str) -> Value {
    json!({
        "id": id,
        "ruleId": id.split(':').next().unwrap_or(id),
        "detector": "container",
        "title": format!("Rule {id}"),
        "summary": "",
        "severity": "high",
        "confidence": "exact",
        "location": { "path": "Dockerfile", "line": 1 },
        "replacement": "node:22",
        "sources": [{ "title": "Node.js end-of-life releases", "url": "https://nodejs.org/en/about/eol" }]
    })
}

fn finding_with(id: &str, overrides: Value) -> HookFinding {
    let mut base = finding_json(id);
    let object = base.as_object_mut().unwrap();
    if let Some(overrides) = overrides.as_object() {
        for (key, value) in overrides {
            if value.is_null() {
                object.remove(key);
            } else {
                object.insert(key.clone(), value.clone());
            }
        }
    }
    HookFinding::from_value(&base).unwrap()
}

fn finding(id: &str) -> HookFinding {
    finding_with(id, json!({}))
}

fn bare_replacement(id: &str) -> HookFinding {
    finding_with(
        id,
        json!({
            "replacement": null,
            "location": { "path": "Dockerfile", "line": 1 }
        }),
    )
}

fn hinted_finding() -> HookFinding {
    finding_with(
        "container.node.eol-21-and-older:Dockerfile:1",
        json!({
            "title": "Rule container.node.eol-21-and-older:Dockerfile:1",
            "suggestedVersion": "22",
            "fixCommand": "npm uninstall x && npm install y"
        }),
    )
}

fn json_object(value: &Value) -> &Map<String, Value> {
    value.as_object().unwrap()
}

type InitAgentsResultAlias = offing::port::init_agents::InitAgentsResult;

#[test]
fn findings_for_edit_orders_and_filters() {
    let findings = vec![
        finding("b.rule:Dockerfile"),
        finding_with(
            "a.rule:Dockerfile:line9",
            json!({ "location": { "path": "Dockerfile", "line": 9 } }),
        ),
        finding_with(
            "a.rule:Dockerfile",
            json!({ "location": { "path": "Dockerfile", "line": 1 } }),
        ),
        finding_with(
            "other.rule:README.md",
            json!({ "location": { "path": "README.md", "line": 1 } }),
        ),
    ]
    .into_iter()
    .map(|hook| hook.finding)
    .collect::<Vec<_>>();
    let all: Vec<_> = findings.into_iter().rev().collect();
    let edit = HookEdit {
        root: "/repo".into(),
        files: vec!["Dockerfile".into(), "README.md".into()],
    };
    let ids: Vec<_> = findings_for_edit(&all, &edit)
        .into_iter()
        .map(|finding| finding.id)
        .collect();
    assert_eq!(
        ids,
        [
            "a.rule:Dockerfile",
            "b.rule:Dockerfile",
            "a.rule:Dockerfile:line9",
            "other.rule:README.md"
        ]
    );
    let empty = HookEdit {
        root: "/repo".into(),
        files: vec![],
    };
    assert!(findings_for_edit(&all, &empty).is_empty());
    let readme = HookEdit {
        root: "/repo".into(),
        files: vec!["README.md".into()],
    };
    let only: Vec<_> = findings_for_edit(&all, &readme)
        .into_iter()
        .map(|finding| finding.id)
        .collect();
    assert_eq!(only, ["other.rule:README.md"]);
    assert_eq!(fail_open(), FAIL_OPEN);
}

#[test]
fn claude_code_parses_write_edit_and_multiedit_payloads() {
    for name in ["write.json", "edit.json", "multiedit.json"] {
        assert_eq!(
            parse_claude_code_payload(&payload("claude-code", name), &json!({})),
            Some(HookEdit {
                root: app_root(),
                files: vec!["Dockerfile".into()]
            }),
            "{name}"
        );
    }
    assert_eq!(
        parse_claude_code_payload(&payload("claude-code", "bash.json"), &json!({})),
        None
    );
    assert_eq!(
        parse_claude_code_payload(
            &json!({"tool_name":"Read","tool_input":{"file_path":"/Users/dev/app/a.ts"},"cwd":"/Users/dev/app"}),
            &json!({})
        ),
        None
    );
    assert_eq!(
        parse_claude_code_payload(
            &json!({"tool_name":"Write","tool_input":{},"cwd":"/Users/dev/app"}),
            &json!({})
        ),
        None
    );
    assert_eq!(
        parse_claude_code_payload(
            &json!({"tool_name":"Write","tool_input":{"file_path":"/Users/dev/app/a.ts"}}),
            &json!({})
        ),
        None
    );
    assert_eq!(
        parse_claude_code_payload(&Value::String("not an object".into()), &json!({})),
        None
    );
    assert_eq!(
        parse_claude_code_payload(
            &json!({"tool_name":"Write","tool_input":{"file_path":"packages/app/Dockerfile"}}),
            &json!({"CLAUDE_PROJECT_DIR":"/Users/dev/app"})
        ),
        Some(HookEdit {
            root: app_root(),
            files: vec!["packages/app/Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_claude_code_payload(
            &json!({"tool_name":"Write","tool_input":{"file_path":"/tmp/elsewhere/Dockerfile"},"cwd":"/Users/dev/app"}),
            &json!({})
        ),
        None
    );
}

#[test]
fn claude_code_feedback_is_exit_two_and_caps_lines() {
    let one = finding_with(
        "container.node.eol-21-and-older:Dockerfile:1",
        json!({ "title": "Rule container.node.eol-21-and-older:Dockerfile:1" }),
    );
    let response = claude_code_feedback(std::slice::from_ref(&one));
    assert_eq!(response.exit_code, 2);
    assert_eq!(response.stdout, "");
    assert_eq!(
        response.stderr,
        "Offing found 1 lifecycle issue in Dockerfile:\n1) [high] Rule container.node.eol-21-and-older:Dockerfile:1 — Dockerfile:1\n   Replacement: node:22\n   Evidence: https://nodejs.org/en/about/eol\n\nFix this before continuing; nothing was changed automatically.\n"
    );
    assert_eq!(claude_code_feedback(&[]), FAIL_OPEN);
    let bare = finding_with(
        "rule.bare:Dockerfile",
        json!({ "location": { "path": "Dockerfile" } }),
    );
    assert!(
        claude_code_feedback(&[bare])
            .stderr
            .contains("[high] Rule rule.bare:Dockerfile — Dockerfile\n")
    );
    let hinted = claude_code_feedback(&[hinted_finding()]);
    assert!(hinted.stderr.contains("   Suggested version: 22\n"));
    assert!(
        hinted
            .stderr
            .contains("   Run: npm uninstall x && npm install y\n")
    );
    let many: Vec<_> = (0..30)
        .map(|index| bare_replacement(&format!("rule-{index}:Dockerfile:{}", index + 1)))
        .collect();
    let response = claude_code_feedback(&many);
    let lines: Vec<_> = response.stderr.trim_end().split('\n').collect();
    assert!(lines.len() <= MAX_FEEDBACK_LINES, "{} lines", lines.len());
    assert!(
        response
            .stderr
            .contains("and 22 more findings; run `offing scan .` to see them all.")
    );
    assert!(!response.stderr.contains("Replacement:"));
}

#[test]
fn cline_parses_extension_and_cli_payloads() {
    assert_eq!(
        parse_cline_payload(&payload("cline", "post-tool-use.json"), &json!({})),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_cline_payload(&payload("cline", "replace-in-file.json"), &json!({})),
        Some(HookEdit {
            root: app_root(),
            files: vec!["packages/app/Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_cline_payload(&payload("cline", "tool-result.json"), &json!({})),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    let extension = json!({
        "hookName":"PostToolUse",
        "postToolUse":{"toolName":"write_to_file","parameters":{"path":"Dockerfile"},"success":true}
    });
    assert_eq!(
        parse_cline_payload(&extension, &json!({"PWD":"/Users/dev/app"})),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    let mut with_cwd = extension.clone();
    with_cwd["cwd"] = json!("/Users/dev/app");
    assert_eq!(
        parse_cline_payload(&with_cwd, &json!({})),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_cline_payload(&payload("cline", "execute-command.json"), &json!({})),
        None
    );
    let mut failed = extension.clone();
    failed["postToolUse"]["success"] = json!(false);
    assert_eq!(
        parse_cline_payload(&failed, &json!({"PWD":"/Users/dev/app"})),
        None
    );
    assert_eq!(
        parse_cline_payload(
            &json!({"hookName":"tool_result","tool_result":{"name":"write_file","input":{"filePath":"Dockerfile"},"error":"disk full"}}),
            &json!({"PWD":"/Users/dev/app"})
        ),
        None
    );
    let mut pre = extension.clone();
    pre["hookName"] = json!("PreToolUse");
    assert_eq!(
        parse_cline_payload(&pre, &json!({"PWD":"/Users/dev/app"})),
        None
    );
    assert_eq!(
        parse_cline_payload(
            &json!({
                "hookName":"PostToolUse",
                "workspaceRoots":["/Users/dev/app"],
                "postToolUse":{"toolName":"write_to_file","parameters":{"path":"/elsewhere/Dockerfile"},"success":true}
            }),
            &json!({})
        ),
        None
    );
    assert_eq!(
        parse_cline_payload(&Value::String("not an object".into()), &json!({})),
        None
    );
    assert_eq!(
        parse_cline_payload(&json!({"hookName":"PostToolUse"}), &json!({})),
        None
    );
    assert_eq!(
        parse_cline_payload(
            &json!({"hookName":"PostToolUse","postToolUse":{"toolName":"execute_command","parameters":{"path":"x"}}}),
            &json!({"PWD":"/Users/dev/app"})
        ),
        None
    );
    assert_eq!(
        parse_cline_payload(
            &json!({"hookName":"PostToolUse","postToolUse":{"toolName":"write_to_file","parameters":{},"success":true}}),
            &json!({"PWD":"/Users/dev/app"})
        ),
        None
    );
}

#[test]
fn cline_feedback_is_json_on_stdout_with_exit_zero() {
    let one = finding_with(
        "container.node.eol-21-and-older:Dockerfile:1",
        json!({ "title": "Rule container.node.eol-21-and-older:Dockerfile:1" }),
    );
    let response = cline_response(&[one]);
    assert_eq!(response.exit_code, 0);
    assert_eq!(response.stderr, "");
    let document: Value = serde_json::from_str(&response.stdout).unwrap();
    assert_eq!(document["cancel"], json!(false));
    assert_eq!(document["context"], document["contextModification"]);
    let text = document["contextModification"].as_str().unwrap();
    assert!(text.contains("Offing found 1 lifecycle issue in Dockerfile:"));
    assert!(text.contains("Replacement: node:22"));
    assert!(text.contains("Fix this before continuing; nothing was changed automatically."));
    assert_eq!(cline_response(&[]), FAIL_OPEN);
    assert_eq!(cline_feedback_text(&[]), "");
    let many: Vec<_> = (0..30)
        .map(|index| bare_replacement(&format!("rule-{index}:Dockerfile:{}", index + 1)))
        .collect();
    let response = cline_response(&many);
    let document: Value = serde_json::from_str(&response.stdout).unwrap();
    let text = document["context"].as_str().unwrap();
    assert!(text.split('\n').count() <= MAX_FEEDBACK_LINES);
    assert!(text.contains("and 22 more findings; run `offing scan .` to see them all."));
    assert!(!text.contains("Replacement:"));
}

#[test]
fn codex_parses_patches_and_writes_canonical_feedback() {
    assert_eq!(
        parse_codex_payload(&payload("codex", "patch-update.json"), &json!({})),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_codex_payload(&payload("codex", "patch-multi.json"), &json!({})),
        Some(HookEdit {
            root: app_root(),
            files: vec!["scripts/healthcheck.js".into(), "Dockerfile".into()]
        })
    );
    assert_eq!(
        patch_file_names(
            "*** Begin Patch\n*** Update File: a.ts\n*** Update File: a.ts\n*** Add File: b.ts\n*** Delete File: c.ts\n*** Update File:  \n*** End Patch"
        ),
        ["a.ts", "b.ts"]
    );
    assert!(
        patch_file_names("*** Begin Patch\n*** Delete File: only-removal.ts\n*** End Patch")
            .is_empty()
    );
    assert_eq!(
        parse_codex_payload(&payload("codex", "bash.json"), &json!({})),
        None
    );
    assert_eq!(
        parse_codex_payload(
            &json!({"tool_name":"apply_patch","tool_input":{},"cwd":"/Users/dev/app"}),
            &json!({})
        ),
        None
    );
    assert_eq!(
        parse_codex_payload(
            &json!({"tool_name":"apply_patch","cwd":"/Users/dev/app"}),
            &json!({})
        ),
        None
    );
    assert_eq!(
        parse_codex_payload(
            &json!({"tool_name":"WebSearch","tool_input":{"command":"*** Update File: Dockerfile"},"cwd":"/Users/dev/app"}),
            &json!({})
        ),
        None
    );
    assert_eq!(
        parse_codex_payload(&Value::String("not an object".into()), &json!({})),
        None
    );
    assert_eq!(
        parse_codex_payload(
            &json!({"tool_name":"Edit","tool_input":{"file_path":"Dockerfile"},"cwd":"/Users/dev/app"}),
            &json!({})
        ),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_codex_payload(
            &json!({"tool_name":"Write","tool_input":{"file_path":"packages/app/Dockerfile"}}),
            &json!({"CODEX_PROJECT_DIR":"/Users/dev/app"})
        ),
        Some(HookEdit {
            root: app_root(),
            files: vec!["packages/app/Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_codex_payload(
            &json!({
                "tool_name":"apply_patch",
                "tool_input":{"command":"*** Update File: ../outside/Dockerfile\n*** Add File: /etc/hosts"},
                "cwd":"/Users/dev/app"
            }),
            &json!({})
        ),
        None
    );
    assert_eq!(
        parse_codex_payload(
            &json!({
                "tool_name":"apply_patch",
                "tool_input":{"command":"*** Update File: ../outside/Dockerfile\n*** Add File: Dockerfile"},
                "cwd":"/Users/dev/app"
            }),
            &json!({})
        ),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    let response = codex_response(&[finding("container.node.eol-21-and-older:Dockerfile:1")]);
    assert_eq!(response.exit_code, 0);
    assert_eq!(response.stderr, "");
    let document: Value = serde_json::from_str(&response.stdout).unwrap();
    assert_eq!(
        document["hookSpecificOutput"]["hookEventName"],
        json!("PostToolUse")
    );
    assert_eq!(
        document["systemMessage"],
        json!("Offing found 1 lifecycle issue in the files just changed.")
    );
    assert!(
        document["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap()
            .contains("Replacement: node:22")
    );
    assert_eq!(codex_response(&[]), FAIL_OPEN);
    assert_eq!(codex_feedback_text(&[]), "");
    let hinted = codex_response(&[hinted_finding()]);
    assert!(hinted.stdout.contains("Suggested version: 22"));
    assert!(
        hinted
            .stdout
            .contains("Run: npm uninstall x && npm install y")
    );
    let many: Vec<_> = (0..30)
        .map(|index| bare_replacement(&format!("rule-{index}:Dockerfile:{}", index + 1)))
        .collect();
    let response = codex_response(&many);
    let document: Value = serde_json::from_str(&response.stdout).unwrap();
    let text = document["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(text.trim_end().split('\n').count() <= MAX_FEEDBACK_LINES);
    assert!(text.contains("and 22 more findings; run `offing scan .` to see them all."));
    assert!(!text.contains("Replacement:"));
}

#[test]
fn copilot_parses_native_and_vscode_payloads() {
    assert_eq!(
        parse_copilot_payload(&payload("copilot", "post-tool-use.json")),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_copilot_payload(&payload("copilot", "create-file.json")),
        Some(HookEdit {
            root: app_root(),
            files: vec!["packages/app/Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_copilot_payload(&payload("copilot", "post-tool-use-vscode.json")),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_copilot_payload(&payload("copilot", "run-shell.json")),
        None
    );
    assert_eq!(
        parse_copilot_payload(&json!({
            "hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"Dockerfile"},"cwd":"/Users/dev/app"
        })),
        None
    );
    assert_eq!(
        parse_copilot_payload(
            &json!({"toolName":"edit","toolArgs":{"path":"/elsewhere/Dockerfile"},"cwd":"/Users/dev/app"})
        ),
        None
    );
    assert_eq!(
        parse_copilot_payload(
            &json!({"toolName":"edit","toolArgs":"not json","cwd":"/Users/dev/app"})
        ),
        None
    );
    assert_eq!(
        parse_copilot_payload(&json!({"toolName":"edit","toolArgs":{"path":"Dockerfile"}})),
        None
    );
    assert_eq!(parse_copilot_payload(&json!("not an object")), None);
    let response = copilot_response(&[finding("container.node.eol-21-and-older:Dockerfile:1")]);
    assert_eq!(response.exit_code, 0);
    assert_eq!(response.stderr, "");
    assert!(!response.stdout.trim_end().contains('\n'));
    let document: Value = serde_json::from_str(&response.stdout).unwrap();
    assert!(
        document["additionalContext"]
            .as_str()
            .unwrap()
            .contains("Replacement: node:22")
    );
    assert_eq!(copilot_response(&[]), FAIL_OPEN);
    assert_eq!(copilot_feedback_text(&[]), "");
    let many: Vec<_> = (0..30)
        .map(|index| bare_replacement(&format!("rule-{index}:Dockerfile:{}", index + 1)))
        .collect();
    let document: Value = serde_json::from_str(&copilot_response(&many).stdout).unwrap();
    let text = document["additionalContext"].as_str().unwrap();
    assert!(text.split('\n').count() <= MAX_FEEDBACK_LINES);
    assert!(text.contains("and 22 more findings; run `offing scan .` to see them all."));
    assert!(!text.contains("Replacement:"));
}

#[test]
fn cursor_parses_after_file_edit_and_audits_on_stderr() {
    assert_eq!(
        parse_cursor_payload(&payload("cursor", "after-edit.json"), &json!({})),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_cursor_payload(&payload("cursor", "after-edit-relative.json"), &json!({})),
        Some(HookEdit {
            root: app_root(),
            files: vec!["packages/app/Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_cursor_payload(
            &json!({"file_path":"/Users/dev/app/Dockerfile","edits":[]}),
            &json!({"CURSOR_PROJECT_DIR":"/Users/dev/app"})
        ),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_cursor_payload(&payload("cursor", "session-start.json"), &json!({})),
        None
    );
    assert_eq!(
        parse_cursor_payload(
            &json!({"file_path":"/Users/dev/app/Dockerfile","edits":[]}),
            &json!({})
        ),
        None
    );
    assert_eq!(
        parse_cursor_payload(
            &json!({
                "hook_event_name":"afterFileEdit","file_path":"/elsewhere/Dockerfile","workspace_roots":["/Users/dev/app"]
            }),
            &json!({})
        ),
        None
    );
    assert_eq!(
        parse_cursor_payload(&json!("not an object"), &json!({})),
        None
    );
    let response = cursor_response(&[finding("container.node.eol-21-and-older:Dockerfile:1")]);
    assert_eq!(response.exit_code, 0);
    assert_eq!(response.stdout, "");
    assert!(
        response
            .stderr
            .contains("Offing found 1 lifecycle issue in Dockerfile:")
    );
    assert!(response.stderr.contains("Replacement: node:22"));
    assert_eq!(cursor_response(&[]), FAIL_OPEN);
    assert_eq!(cursor_audit_text(&[]), "");
    let hinted = cursor_response(&[hinted_finding()]);
    assert!(hinted.stderr.contains("Suggested version: 22"));
    let many: Vec<_> = (0..30)
        .map(|index| bare_replacement(&format!("rule-{index}:Dockerfile:{}", index + 1)))
        .collect();
    let response = cursor_response(&many);
    let lines: Vec<_> = response.stderr.trim_end().split('\n').collect();
    assert!(lines.len() <= MAX_FEEDBACK_LINES);
    assert!(
        response
            .stderr
            .contains("and 22 more findings; run `offing scan .` to see them all.")
    );
    assert!(!response.stderr.contains("Replacement:"));
}

#[test]
fn devin_and_gemini_parse_payloads_and_format_feedback() {
    let env = json!({"DEVIN_PROJECT_DIR":"/Users/dev/app"});
    assert_eq!(
        parse_devin_payload(&payload("devin", "write.json"), &env),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_devin_payload(&payload("devin", "edit.json"), &env),
        Some(HookEdit {
            root: app_root(),
            files: vec!["packages/app/Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_devin_payload(&payload("devin", "apply-patch.json"), &env),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_devin_payload(&payload("devin", "write.json"), &json!({})),
        None
    );
    assert_eq!(
        parse_devin_payload(&payload("devin", "exec.json"), &env),
        None
    );
    assert_eq!(
        parse_devin_payload(
            &json!({"hook_event_name":"PreToolUse","tool_name":"write","tool_input":{"file_path":"Dockerfile"}}),
            &env
        ),
        None
    );
    assert_eq!(
        parse_devin_payload(
            &json!({"hook_event_name":"PostToolUse","tool_name":"write","tool_input":{"file_path":"/elsewhere/Dockerfile"},"tool_response":{"success":true}}),
            &env
        ),
        None
    );
    assert_eq!(
        parse_devin_payload(
            &json!({"hook_event_name":"PostToolUse","tool_name":"write","tool_input":{"file_path":"Dockerfile"},"tool_response":{"success":false}}),
            &env
        ),
        None
    );
    assert_eq!(parse_devin_payload(&json!("not an object"), &env), None);
    let devin = devin_response(&[finding("container.node.eol-21-and-older:Dockerfile:1")]);
    assert_eq!(devin.exit_code, 0);
    assert_eq!(devin.stderr, "");
    let document: Value = serde_json::from_str(&devin.stdout).unwrap();
    assert_eq!(
        document["hookSpecificOutput"]["hookEventName"],
        json!("PostToolUse")
    );
    assert!(
        document["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap()
            .contains("Replacement: node:22")
    );
    assert_eq!(devin_response(&[]), FAIL_OPEN);
    assert_eq!(devin_feedback_text(&[]), "");
    let many: Vec<_> = (0..30)
        .map(|index| bare_replacement(&format!("rule-{index}:Dockerfile:{}", index + 1)))
        .collect();
    let document: Value = serde_json::from_str(&devin_response(&many).stdout).unwrap();
    let text = document["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(text.split('\n').count() <= MAX_FEEDBACK_LINES);
    assert!(text.contains("and 22 more findings; run `offing scan .` to see them all."));
    assert!(!text.contains("Replacement:"));

    assert_eq!(
        parse_gemini_payload(&payload("gemini", "write-file.json"), &json!({})),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_gemini_payload(&payload("gemini", "replace.json"), &json!({})),
        Some(HookEdit {
            root: app_root(),
            files: vec!["packages/app/Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_gemini_payload(
            &json!({"hook_event_name":"AfterTool","tool_name":"write_file","tool_input":{"file_path":"Dockerfile"}}),
            &json!({"GEMINI_PROJECT_DIR":"/Users/dev/app"})
        ),
        Some(HookEdit {
            root: app_root(),
            files: vec!["Dockerfile".into()]
        })
    );
    assert_eq!(
        parse_gemini_payload(&payload("gemini", "run-shell.json"), &json!({})),
        None
    );
    assert_eq!(
        parse_gemini_payload(
            &json!({"hook_event_name":"BeforeTool","tool_name":"write_file","tool_input":{"file_path":"Dockerfile"},"cwd":"/a"}),
            &json!({})
        ),
        None
    );
    assert_eq!(
        parse_gemini_payload(
            &json!({"hook_event_name":"AfterTool","tool_name":"write_file","tool_input":{"file_path":"/elsewhere/Dockerfile"},"cwd":"/Users/dev/app"}),
            &json!({})
        ),
        None
    );
    assert_eq!(
        parse_gemini_payload(&json!("not an object"), &json!({})),
        None
    );
    let gemini = gemini_response(&[finding("container.node.eol-21-and-older:Dockerfile:1")]);
    assert_eq!(gemini.exit_code, 0);
    assert_eq!(gemini.stderr, "");
    let document: Value = serde_json::from_str(&gemini.stdout).unwrap();
    assert_eq!(
        document["systemMessage"],
        json!("Offing found 1 lifecycle issue in the files just changed.")
    );
    assert_eq!(
        document["hookSpecificOutput"]["hookEventName"],
        json!("AfterTool")
    );
    assert!(
        document["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap()
            .contains("Replacement: node:22")
    );
    assert_eq!(gemini_response(&[]), FAIL_OPEN);
    assert_eq!(gemini_feedback_text(&[]), "");
    let many: Vec<_> = (0..30)
        .map(|index| bare_replacement(&format!("rule-{index}:Dockerfile:{}", index + 1)))
        .collect();
    let document: Value = serde_json::from_str(&gemini_response(&many).stdout).unwrap();
    let text = document["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(text.split('\n').count() <= MAX_FEEDBACK_LINES);
    assert!(text.contains("and 22 more findings; run `offing scan .` to see them all."));
    assert!(!text.contains("Replacement:"));
}

#[test]
fn json_edit_preserves_compact_and_pretty_formatting_bytes() {
    let claude_entry = json!({
        "matcher":"Write|Edit|MultiEdit",
        "hooks":[{"type":"command","command":"offing hook claude-code","timeout":60}]
    });
    let claude_spec: HookJson = serde_json::from_value(json!({
        "event":"PostToolUse","entry":claude_entry
    }))
    .unwrap();
    assert_eq!(
        insert_hook("{}\n", &claude_spec).unwrap(),
        "{\n  \"hooks\": {\"PostToolUse\":[{\"matcher\":\"Write|Edit|MultiEdit\",\"hooks\":[{\"type\":\"command\",\"command\":\"offing hook claude-code\",\"timeout\":60}]}]}}\n"
    );
    let cursor_spec: HookJson = serde_json::from_value(json!({
        "event":"afterFileEdit","versioned":true,
        "entry":{"command":"offing hook cursor","timeout":60}
    }))
    .unwrap();
    assert_eq!(
        insert_hook("{}\n", &cursor_spec).unwrap(),
        "{\n  \"hooks\": {\"afterFileEdit\":[{\"command\":\"offing hook cursor\",\"timeout\":60}]},\n  \"version\" : 1}\n"
    );
    let devin_spec: HookJson = serde_json::from_value(json!({
        "event":"PostToolUse","wrapped":false,
        "entry":{"matcher":"^(write|edit|apply_patch)$","hooks":[{"type":"command","command":"npx --no-install offing hook devin","timeout":60}]}
    }))
    .unwrap();
    assert_eq!(
        insert_hook("{}\n", &devin_spec).unwrap(),
        "{\n  \"PostToolUse\": [{\"matcher\":\"^(write|edit|apply_patch)$\",\"hooks\":[{\"type\":\"command\",\"command\":\"npx --no-install offing hook devin\",\"timeout\":60}]}]}\n"
    );
    let compact = "{\"hooks\":{\"PostToolUse\":[{\"matcher\":\"Read\",\"hooks\":[{\"type\":\"command\",\"command\":\"echo read\"}]}]}}";
    assert_eq!(
        insert_hook(compact, &claude_spec).unwrap(),
        "{\"hooks\":{\"PostToolUse\":[{\"matcher\":\"Read\",\"hooks\":[{\"type\":\"command\",\"command\":\"echo read\"}]},\n  {\"matcher\":\"Write|Edit|MultiEdit\",\"hooks\":[{\"type\":\"command\",\"command\":\"offing hook claude-code\",\"timeout\":60}]}]}}"
    );
    let settings = fixture("claude-code", "settings-with-guard.json");
    let inserted = insert_hook(&settings, &claude_spec).unwrap();
    assert!(inserted.contains(
        "      },\n  {\"matcher\":\"Write|Edit|MultiEdit\",\"hooks\":[{\"type\":\"command\",\"command\":\"offing hook claude-code\",\"timeout\":60}]}\n    ]"
    ));
    assert!(inserted.contains("\"permissions\": {\n    \"allow\": [\"Bash(npm test)\"]\n  }"));
    let error = insert_hook("{not json", &claude_spec).unwrap_err();
    assert_eq!(error.name, "AgentFileError");
    assert_eq!(error.code.as_deref(), Some("invalid-agent-file"));
    assert_eq!(
        error.message,
        "Could not locate the hooks in the JSON config, so it was not changed."
    );
    assert_eq!(
        insert_hook("[]", &claude_spec).unwrap_err().message,
        "Could not locate the hooks in the JSON config, so it was not changed."
    );

    let remove_text = "{\n  \"version\": 1,\n  \"hooks\": {\n    \"afterFileEdit\": [\n      {\n        \"command\": \"offing hook cursor\",\n        \"timeout\": 60\n      }\n    ]\n  }\n}\n";
    let expected_after_remove =
        "{\n  \"version\": 1,\n  \"hooks\": {\n    \"afterFileEdit\": [\n      \n    ]\n  }\n}\n";
    assert_eq!(
        remove_hook(remove_text, &cursor_spec).unwrap(),
        expected_after_remove
    );
    let legacy = remove_text.replace("offing hook cursor", "npx --no-install offing hook cursor");
    assert_eq!(
        remove_hook(&legacy, &cursor_spec).unwrap(),
        expected_after_remove
    );
    let unversioned: HookJson = serde_json::from_value(json!({
        "event":"afterFileEdit","versioned":false,
        "entry":{"command":"offing hook cursor","timeout":60}
    }))
    .unwrap();
    let unversioned_removed = remove_hook(remove_text, &unversioned).unwrap();
    assert!(unversioned_removed.contains("\"version\": 1,"));
    assert!(unversioned_removed.contains("afterFileEdit"));
    assert_eq!(remove_hook("{}\n", &cursor_spec).unwrap(), "{}\n");
    let wrapped = fixture("claude-code", "settings-with-guard.json");
    assert_eq!(remove_hook(&wrapped, &claude_spec).unwrap(), wrapped);
    let compact_after = "{\"hooks\":{\"PostToolUse\":[{\"matcher\":\"Write|Edit|MultiEdit\",\"hooks\":[{\"type\":\"command\",\"command\":\"offing hook claude-code\",\"timeout\":60}]}]}}\n";
    assert_eq!(
        remove_hook(compact_after, &claude_spec).unwrap(),
        "{\"hooks\":{\"PostToolUse\":[]}}\n"
    );
    let exact_removed = remove_hook(compact_after.trim_end(), &claude_spec).unwrap();
    assert_eq!(exact_removed, "{\"hooks\":{\"PostToolUse\":[]}}");
}

fn temp_repo() -> (TempDir, String) {
    repository(&[])
}

#[test]
fn init_claude_code_creates_merges_refuses_and_is_idempotent() {
    let (_temp, root) = temp_repo();
    let created = init_agents::init_claude_hooks(&InitClaudeHooksOptions {
        root: root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(
        (
            created.file.as_str(),
            created.change.as_str(),
            created.written
        ),
        (init_agents::CLAUDE_CODE_SETTINGS_FILE, "created", true)
    );
    let text =
        fs::read_to_string(Path::new(&root).join(init_agents::CLAUDE_CODE_SETTINGS_FILE)).unwrap();
    let written: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        written["hooks"]["PreToolUse"],
        written["hooks"]["PostToolUse"]
    );
    assert_eq!(written["hooks"]["PostToolUse"].as_array().unwrap().len(), 1);
    assert_eq!(
        written["hooks"]["PostToolUse"][0]["matcher"],
        json!(init_agents::CLAUDE_CODE_HOOK_MATCHER)
    );
    assert!(text.contains("offing hook session-start claude-code"));
    assert!(text.contains("offing hook session-end claude-code"));
    let again = init_agents::init_claude_hooks(&InitClaudeHooksOptions {
        root: root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(
        (again.change.as_str(), again.written, again.diff.as_str()),
        ("unchanged", false, "")
    );
    assert_eq!(
        fs::read_to_string(Path::new(&root).join(init_agents::CLAUDE_CODE_SETTINGS_FILE)).unwrap(),
        text
    );

    let (_merge_temp, merge_root) = repository(&[(
        init_agents::CLAUDE_CODE_SETTINGS_FILE,
        &fixture("claude-code", "settings-with-guard.json"),
    )]);
    let before =
        fs::read_to_string(Path::new(&merge_root).join(init_agents::CLAUDE_CODE_SETTINGS_FILE))
            .unwrap();
    let dry = init_agents::init_claude_hooks(&InitClaudeHooksOptions {
        root: merge_root.clone(),
        dry_run: true,
        remove: false,
    })
    .unwrap();
    assert_eq!((dry.change.as_str(), dry.written), ("updated", false));
    assert!(
        dry.diff
            .starts_with("--- a/.claude/settings.json\n+++ b/.claude/settings.json")
    );
    assert!(dry.diff.contains("offing hook claude-code"));
    assert_eq!(
        fs::read_to_string(Path::new(&merge_root).join(init_agents::CLAUDE_CODE_SETTINGS_FILE))
            .unwrap(),
        before
    );
    let merged = init_agents::init_claude_hooks(&InitClaudeHooksOptions {
        root: merge_root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(merged.change, "updated");
    let written_text =
        fs::read_to_string(Path::new(&merge_root).join(init_agents::CLAUDE_CODE_SETTINGS_FILE))
            .unwrap();
    let written: Value = serde_json::from_str(&written_text).unwrap();
    assert_eq!(written["permissions"], json!({"allow":["Bash(npm test)"]}));
    assert_eq!(written["hooks"]["PreToolUse"].as_array().unwrap().len(), 2);
    assert_eq!(written["hooks"]["PostToolUse"].as_array().unwrap().len(), 2);
    let entry = &written["hooks"]["PostToolUse"][1];
    assert_eq!(
        entry["matcher"],
        json!(init_agents::CLAUDE_CODE_HOOK_MATCHER)
    );
    assert_eq!(
        entry["hooks"][0]["command"],
        json!(init_agents::CLAUDE_CODE_HOOK_COMMAND)
    );
    let repeat = init_agents::init_claude_hooks(&InitClaudeHooksOptions {
        root: merge_root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(repeat.change, "unchanged");
    assert_eq!(
        fs::read_to_string(Path::new(&merge_root).join(init_agents::CLAUDE_CODE_SETTINGS_FILE))
            .unwrap(),
        written_text
    );
    for contents in [
        "{not json",
        "[]",
        "{\"hooks\": []}",
        "{\"hooks\": {\"PostToolUse\": {}}}",
    ] {
        let (_bad_temp, bad_root) =
            repository(&[(init_agents::CLAUDE_CODE_SETTINGS_FILE, contents)]);
        let error = init_agents::init_claude_hooks(&InitClaudeHooksOptions {
            root: bad_root.clone(),
            dry_run: false,
            remove: false,
        })
        .unwrap_err();
        assert_eq!(error.name, "AgentFileError");
        assert!(error.message.contains("not changed"));
        assert_eq!(
            fs::read_to_string(Path::new(&bad_root).join(init_agents::CLAUDE_CODE_SETTINGS_FILE))
                .unwrap(),
            contents
        );
    }
}

#[test]
fn init_json_hosts_merge_existing_fixtures_and_refuse_bad_shapes() {
    let (_codex_temp, codex_root) = repository(&[(
        init_agents::CODEX_HOOKS_FILE,
        &fixture("codex", "hooks-with-existing.json"),
    )]);
    let before =
        fs::read_to_string(Path::new(&codex_root).join(init_agents::CODEX_HOOKS_FILE)).unwrap();
    let result = init_agents::init_codex_hooks(&InitClaudeHooksOptions {
        root: codex_root.clone(),
        dry_run: true,
        remove: false,
    })
    .unwrap();
    assert_eq!((result.change.as_str(), result.written), ("updated", false));
    assert!(
        result
            .diff
            .starts_with("--- a/.codex/hooks.json\n+++ b/.codex/hooks.json")
    );
    assert!(result.diff.contains("offing hook codex"));
    assert_eq!(
        fs::read_to_string(Path::new(&codex_root).join(init_agents::CODEX_HOOKS_FILE)).unwrap(),
        before
    );
    init_agents::init_codex_hooks(&InitClaudeHooksOptions {
        root: codex_root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    let written: Value = serde_json::from_str(
        &fs::read_to_string(Path::new(&codex_root).join(init_agents::CODEX_HOOKS_FILE)).unwrap(),
    )
    .unwrap();
    assert_eq!(
        written["description"],
        json!("Optional lifecycle hooks for this workspace.")
    );
    assert_eq!(written["hooks"]["PreToolUse"].as_array().unwrap().len(), 2);
    assert_eq!(written["hooks"]["PostToolUse"].as_array().unwrap().len(), 2);
    assert_eq!(
        written["hooks"]["PostToolUse"][1]["matcher"],
        json!(init_agents::CODEX_HOOK_MATCHER)
    );

    let (_cursor_temp, cursor_root) = repository(&[(
        init_agents::CURSOR_HOOKS_FILE,
        &fixture("cursor", "hooks-with-existing.json"),
    )]);
    let cursor = init_agents::init_cursor_hooks(&InitClaudeHooksOptions {
        root: cursor_root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(cursor.hooks.change, "updated");
    assert!(
        cursor
            .hooks
            .diff
            .starts_with("--- a/.cursor/hooks.json\n+++ b/.cursor/hooks.json")
    );
    assert_eq!(cursor.rule.change, "created");
    let cursor_written: Value = serde_json::from_str(
        &fs::read_to_string(Path::new(&cursor_root).join(init_agents::CURSOR_HOOKS_FILE)).unwrap(),
    )
    .unwrap();
    assert_eq!(cursor_written["version"], json!(1));
    assert_eq!(
        cursor_written["description"],
        json!("Optional lifecycle hooks for this workspace.")
    );
    assert_eq!(
        cursor_written["hooks"]["beforeSubmitPrompt"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        cursor_written["hooks"]["afterFileEdit"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        cursor_written["hooks"]["afterFileEdit"][1]["command"],
        json!(init_agents::CURSOR_HOOK_COMMAND)
    );
    let rule_path = Path::new(&cursor_root).join(init_agents::CURSOR_RULES_FILE);
    let rule_text = fs::read_to_string(&rule_path).unwrap();
    assert_eq!(
        rule_text,
        format!("{}{}\n", init_agents::CURSOR_RULE_PREFIX, agent_section())
    );
    assert!(rule_text.contains("alwaysApply: true"));
    let (_dry_cursor_temp, dry_cursor_root) = repository(&[(
        init_agents::CURSOR_HOOKS_FILE,
        &fixture("cursor", "hooks-with-existing.json"),
    )]);
    let cursor_before =
        fs::read_to_string(Path::new(&dry_cursor_root).join(init_agents::CURSOR_HOOKS_FILE))
            .unwrap();
    let dry = init_agents::init_cursor_hooks(&InitClaudeHooksOptions {
        root: dry_cursor_root.clone(),
        dry_run: true,
        remove: false,
    })
    .unwrap();
    assert_eq!((dry.hooks.written, dry.rule.written), (false, false));
    assert_eq!(dry.rule.change, "created");
    assert_eq!(
        fs::read_to_string(Path::new(&dry_cursor_root).join(init_agents::CURSOR_HOOKS_FILE))
            .unwrap(),
        cursor_before
    );
    assert!(
        !Path::new(&dry_cursor_root)
            .join(init_agents::CURSOR_RULES_FILE)
            .exists()
    );

    let (_copilot_temp, copilot_root) = repository(&[
        (
            init_agents::COPILOT_HOOKS_FILE,
            &fixture("copilot", "hooks-with-existing.json"),
        ),
        (
            ".github/copilot-instructions.md",
            "# Project instructions\n\nUse Offing.\n",
        ),
    ]);
    let copilot = init_agents::init_copilot_hooks(&InitClaudeHooksOptions {
        root: copilot_root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(copilot.change, "updated");
    assert!(
        copilot
            .diff
            .starts_with("--- a/.github/hooks/offing.json\n+++ b/.github/hooks/offing.json")
    );
    let copilot_written: Value = serde_json::from_str(
        &fs::read_to_string(Path::new(&copilot_root).join(init_agents::COPILOT_HOOKS_FILE))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(copilot_written["version"], json!(1));
    assert_eq!(
        copilot_written["hooks"]["sessionStart"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        copilot_written["hooks"]["postToolUse"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        fs::read_to_string(Path::new(&copilot_root).join(".github/copilot-instructions.md"))
            .unwrap(),
        "# Project instructions\n\nUse Offing.\n"
    );

    let (_gemini_temp, gemini_root) = repository(&[(
        init_agents::GEMINI_SETTINGS_FILE,
        &fixture("gemini", "settings-with-existing.json"),
    )]);
    let gemini = init_agents::init_gemini_hooks(&InitClaudeHooksOptions {
        root: gemini_root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(gemini.change, "updated");
    assert!(
        gemini
            .diff
            .starts_with("--- a/.gemini/settings.json\n+++ b/.gemini/settings.json")
    );
    let gemini_written: Value = serde_json::from_str(
        &fs::read_to_string(Path::new(&gemini_root).join(init_agents::GEMINI_SETTINGS_FILE))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(gemini_written["theme"], json!("Default"));
    assert_eq!(
        gemini_written["mcpServers"]["offing"]["command"],
        json!("npx")
    );
    assert_eq!(
        gemini_written["hooks"]["BeforeTool"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        gemini_written["hooks"]["AfterTool"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let gemini_entry = &gemini_written["hooks"]["AfterTool"][1];
    assert_eq!(
        gemini_entry["matcher"],
        json!(init_agents::GEMINI_HOOK_MATCHER)
    );
    assert_eq!(
        gemini_entry["hooks"][0],
        json!({
            "name":"offing","type":"command","command":init_agents::GEMINI_HOOK_COMMAND,"timeout":init_agents::GEMINI_HOOK_TIMEOUT_MS
        })
    );

    let (_devin_temp, devin_root) = repository(&[(
        init_agents::DEVIN_HOOKS_FILE,
        &fixture("devin", "hooks-with-existing.json"),
    )]);
    let devin = init_agents::init_devin_hooks(&InitClaudeHooksOptions {
        root: devin_root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(devin.change, "updated");
    assert!(
        devin
            .diff
            .starts_with("--- a/.devin/hooks.v1.json\n+++ b/.devin/hooks.v1.json")
    );
    let devin_written: Value = serde_json::from_str(
        &fs::read_to_string(Path::new(&devin_root).join(init_agents::DEVIN_HOOKS_FILE)).unwrap(),
    )
    .unwrap();
    assert_eq!(devin_written["PreToolUse"].as_array().unwrap().len(), 1);
    assert_eq!(devin_written["PostToolUse"].as_array().unwrap().len(), 2);
    assert_eq!(
        devin_written["PostToolUse"][1]["matcher"],
        json!(init_agents::DEVIN_HOOK_MATCHER)
    );
    assert_eq!(
        devin_written["PostToolUse"][1]["hooks"][0],
        json!({
            "type":"command","command":init_agents::DEVIN_HOOK_COMMAND,"timeout":init_agents::DEVIN_HOOK_TIMEOUT_SEC
        })
    );

    type InitFn = fn(&InitClaudeHooksOptions) -> PortResult<init_agents::InitAgentsResult>;
    type BadCase<'a> = (&'a str, &'a [&'a str], InitFn);
    let bad_cases: Vec<BadCase<'_>> = vec![
        (
            init_agents::CODEX_HOOKS_FILE,
            &[
                "{not json",
                "[]",
                "{\"hooks\": []}",
                "{\"hooks\": {\"PostToolUse\": {}}}",
            ],
            init_agents::init_codex_hooks,
        ),
        (
            init_agents::CURSOR_HOOKS_FILE,
            &[
                "{not json",
                "[]",
                "{\"hooks\": []}",
                "{\"hooks\": {\"afterFileEdit\": {}}}",
            ],
            |options| init_agents::init_cursor_hooks(options).map(|result| result.hooks),
        ),
        (
            init_agents::COPILOT_HOOKS_FILE,
            &[
                "{not json",
                "[]",
                "{\"version\": 2}",
                "{\"hooks\": []}",
                "{\"hooks\": {\"postToolUse\": {}}}",
            ],
            init_agents::init_copilot_hooks,
        ),
        (
            init_agents::GEMINI_SETTINGS_FILE,
            &[
                "{not json",
                "[]",
                "{\"hooks\": []}",
                "{\"hooks\": {\"AfterTool\": {}}}",
            ],
            init_agents::init_gemini_hooks,
        ),
        (
            init_agents::DEVIN_HOOKS_FILE,
            &["{not json", "[]", "{\"PostToolUse\": {}}"],
            init_agents::init_devin_hooks,
        ),
    ];
    for (file, contents_list, init) in bad_cases {
        for &contents in contents_list {
            let (_bad_temp, bad_root) = repository(&[(file, contents)]);
            let error = init(&InitClaudeHooksOptions {
                root: bad_root.clone(),
                dry_run: false,
                remove: false,
            })
            .unwrap_err();
            assert_eq!(error.name, "AgentFileError", "{file}");
            assert!(
                error.message.contains("not changed"),
                "{file}: {}",
                error.message
            );
            assert_eq!(
                fs::read_to_string(Path::new(&bad_root).join(file)).unwrap(),
                contents
            );
        }
    }
}

#[test]
fn init_cline_scripts_are_executable_and_foreign_hooks_stay_untouched() {
    let (_temp, root) = temp_repo();
    let options = InitClaudeHooksOptions {
        root: root.clone(),
        dry_run: false,
        remove: false,
    };
    let created = init_agents::init_cline_hooks(&options).unwrap();
    assert_eq!(
        (
            created.file.as_str(),
            created.change.as_str(),
            created.written
        ),
        (init_agents::CLINE_HOOKS_FILE, "created", true)
    );
    let path = Path::new(&root).join(init_agents::CLINE_HOOKS_FILE);
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        init_agents::CLINE_HOOK_SCRIPT
    );
    assert!(
        init_agents::CLINE_HOOK_SCRIPT
            .contains(&format!("exec {}", init_agents::CLINE_HOOK_COMMAND))
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_ne!(fs::metadata(&path).unwrap().permissions().mode() & 0o111, 0);
    }
    let again = init_agents::init_cline_hooks(&options).unwrap();
    assert_eq!(
        (again.change.as_str(), again.written, again.diff.as_str()),
        ("unchanged", false, "")
    );
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        init_agents::CLINE_HOOK_SCRIPT
    );

    let session = init_agents::init_cline_session_start(&options).unwrap();
    assert_eq!(
        (session.change.as_str(), session.written),
        ("created", true)
    );
    let session_path = Path::new(&root).join(".clinerules/hooks/TaskStart");
    assert_eq!(
        fs::read_to_string(&session_path).unwrap(),
        format!(
            "{}exec offing hook session-start cline\n",
            "#!/usr/bin/env bash\n"
        )
    );
    let session_again = init_agents::init_cline_session_start(&options).unwrap();
    assert_eq!(session_again.change, "unchanged");

    let (_dry_temp, dry_root) = temp_repo();
    let dry = init_agents::init_cline_hooks(&InitClaudeHooksOptions {
        root: dry_root.clone(),
        dry_run: true,
        remove: false,
    })
    .unwrap();
    assert_eq!((dry.change.as_str(), dry.written), ("created", false));
    assert!(
        dry.diff.starts_with(
            "--- a/.clinerules/hooks/PostToolUse\n+++ b/.clinerules/hooks/PostToolUse"
        )
    );
    assert!(
        dry.diff
            .contains("+exec npx --no-install offing hook cline")
    );
    assert!(
        !Path::new(&dry_root)
            .join(init_agents::CLINE_HOOKS_FILE)
            .exists()
    );

    let foreign = "#!/usr/bin/env bash\necho custom\n";
    let pre_tool_use = "#!/usr/bin/env bash\necho before\n";
    let (_foreign_temp, foreign_root) = repository(&[
        (init_agents::CLINE_HOOKS_FILE, foreign),
        (".clinerules/hooks/PreToolUse", pre_tool_use),
    ]);
    let error = init_agents::init_cline_hooks(&InitClaudeHooksOptions {
        root: foreign_root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap_err();
    assert!(
        error
            .message
            .contains("already holds a hook Offing did not write")
    );
    assert_eq!(
        fs::read_to_string(Path::new(&foreign_root).join(init_agents::CLINE_HOOKS_FILE)).unwrap(),
        foreign
    );
    let (_fresh_temp, fresh_root) = repository(&[(".clinerules/hooks/PreToolUse", pre_tool_use)]);
    init_agents::init_cline_hooks(&InitClaudeHooksOptions {
        root: fresh_root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(
        fs::read_to_string(Path::new(&fresh_root).join(".clinerules/hooks/PreToolUse")).unwrap(),
        pre_tool_use
    );
    let removed = init_agents::init_cline_hooks(&InitClaudeHooksOptions {
        root: root.clone(),
        dry_run: false,
        remove: true,
    })
    .unwrap();
    assert_eq!(removed.change, "removed");
    assert_eq!(fs::read_to_string(&path).unwrap(), "#!/usr/bin/env bash\n");
}

#[test]
fn hosts_setup_reports_and_setup_report_strings_match() {
    let result = InitAgentsResultAlias {
        file: ".claude/settings.json".into(),
        change: "created".into(),
        written: true,
        diff: "DIFF".into(),
    };
    assert_eq!(
        hooks_file_report(&result, true, false, "Done."),
        "Would create .claude/settings.json:\n\nDIFF\n"
    );
    assert_eq!(
        hooks_file_report(&result, false, false, "Done."),
        "Created .claude/settings.json; Done.\n"
    );
    let updated = InitAgentsResultAlias {
        change: "updated".into(),
        ..result.clone()
    };
    assert_eq!(
        hooks_file_report(&updated, true, false, "Done."),
        "Would update .claude/settings.json:\n\nDone.\n"
    );
    assert_eq!(
        hooks_file_report(&updated, false, false, "Done."),
        "Updated .claude/settings.json; Done.\n"
    );
    let unchanged = InitAgentsResultAlias {
        change: "unchanged".into(),
        written: false,
        diff: String::new(),
        ..result.clone()
    };
    assert_eq!(
        hooks_file_report(&unchanged, false, false, "Done."),
        ".claude/settings.json already has the current Offing post-edit hook; nothing to change.\n"
    );
    assert_eq!(hooks_file_report(&unchanged, false, true, "Done."), "");
    assert_eq!(
        hooks_file_report(&result, true, true, "Done."),
        "Would remove the Offing post-edit hook from .claude/settings.json.\n"
    );
    assert_eq!(
        hooks_file_report(&result, false, true, "Done."),
        "Removed the Offing post-edit hook from .claude/settings.json.\n"
    );

    assert_eq!(
        hosts::cursor::rule_report(&unchanged, false),
        ".claude/settings.json already has the current Offing section; nothing to change.\n"
    );
    assert_eq!(
        hosts::cursor::rule_report(&result, true),
        "Would create .claude/settings.json: Offing dependency-check instructions.\n"
    );
    assert_eq!(
        hosts::cursor::rule_report(&result, false),
        "Created .claude/settings.json.\n"
    );
    let added = InitAgentsResultAlias {
        file: ".cursor/rules/offing.mdc".into(),
        change: "added".into(),
        ..result.clone()
    };
    assert_eq!(
        hosts::cursor::rule_report(&added, true),
        "Would add the Offing section to .cursor/rules/offing.mdc: Offing dependency-check instructions.\n"
    );
    assert_eq!(
        hosts::cursor::rule_report(&added, false),
        "Added the Offing section to .cursor/rules/offing.mdc.\n"
    );
    let updated_rule = InitAgentsResultAlias {
        change: "updated".into(),
        ..added.clone()
    };
    assert_eq!(
        hosts::cursor::rule_report(&updated_rule, true),
        "Would update .cursor/rules/offing.mdc: Offing dependency-check instructions.\n"
    );
    assert_eq!(
        hosts::cursor::rule_report(&updated_rule, false),
        "Updated the Offing section in .cursor/rules/offing.mdc.\n"
    );

    let (_temp, root) = temp_repo();
    let dry = hosts::claude_code::setup(&SetupOptions {
        root: root.clone(),
        dry_run: true,
        remove: false,
    })
    .unwrap();
    assert!(dry.starts_with("Would create .claude/settings.json:\n\n--- a/.claude/settings.json"));
    assert!(
        !Path::new(&root)
            .join(init_agents::CLAUDE_CODE_SETTINGS_FILE)
            .exists()
    );
    let real = hosts::claude_code::setup(&SetupOptions {
        root: root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(
        real,
        "Created .claude/settings.json; Claude Code now runs Offing after Write, Edit, and MultiEdit.\n"
    );
    let again = hosts::claude_code::setup(&SetupOptions {
        root: root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(
        again,
        ".claude/settings.json already has the current Offing post-edit hook; nothing to change.\n"
    );
    let removed = hosts::claude_code::setup(&SetupOptions {
        root: root.clone(),
        dry_run: false,
        remove: true,
    })
    .unwrap();
    assert_eq!(
        removed,
        "Removed the Offing post-edit hook from .claude/settings.json.\n"
    );

    let (_cline_temp, cline_root) = temp_repo();
    let cline_dry = hosts::cline::setup(&SetupOptions {
        root: cline_root.clone(),
        dry_run: true,
        remove: false,
    })
    .unwrap();
    assert!(cline_dry.starts_with("Would create .clinerules/hooks/PostToolUse:\n\n"));
    assert!(
        cline_dry.contains(
            "Would install Offing session-start context at .clinerules/hooks/TaskStart.\n"
        )
    );
    let cline_real = hosts::cline::setup(&SetupOptions {
        root: cline_root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(
        cline_real,
        "Created .clinerules/hooks/PostToolUse; Cline now runs Offing after write_to_file and replace_in_file; turn on Hooks in Cline's feature settings.\nInstalled Offing session-start context at .clinerules/hooks/TaskStart.\n"
    );
    let cline_again = hosts::cline::setup(&SetupOptions {
        root: cline_root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert_eq!(
        cline_again,
        ".clinerules/hooks/PostToolUse already has the current Offing post-edit hook; nothing to change.\n"
    );

    let (_cursor_temp, cursor_root) = temp_repo();
    let cursor_dry = hosts::cursor::setup(&SetupOptions {
        root: cursor_root.clone(),
        dry_run: true,
        remove: false,
    })
    .unwrap();
    assert!(cursor_dry.starts_with("Would create .cursor/hooks.json:\n\n"));
    assert!(cursor_dry.contains(
        "Would create .cursor/rules/offing.mdc: Offing dependency-check instructions.\n"
    ));
    let cursor_real = hosts::cursor::setup(&SetupOptions {
        root: cursor_root.clone(),
        dry_run: false,
        remove: false,
    })
    .unwrap();
    assert!(
        cursor_real.starts_with("Created .cursor/hooks.json; Cursor now runs Offing afterFileEdit")
    );
    assert!(cursor_real.ends_with("Created .cursor/rules/offing.mdc.\n"));

    for (host, file, done, setup) in [
        (
            "codex",
            init_agents::CODEX_HOOKS_FILE,
            "Codex now runs Offing after apply_patch.",
            hosts::codex::setup as fn(&SetupOptions) -> PortResult<String>,
        ),
        (
            "copilot",
            init_agents::COPILOT_HOOKS_FILE,
            "GitHub Copilot now runs Offing after create and edit.",
            hosts::copilot::setup,
        ),
        (
            "devin",
            init_agents::DEVIN_HOOKS_FILE,
            "Devin Local now runs Offing after write, edit, and apply_patch.",
            hosts::devin::setup,
        ),
        (
            "gemini",
            init_agents::GEMINI_SETTINGS_FILE,
            "Gemini CLI now runs Offing after write_file and replace.",
            hosts::gemini::setup,
        ),
    ] {
        let (_temp, root) = temp_repo();
        let report = setup(&SetupOptions {
            root: root.clone(),
            dry_run: false,
            remove: false,
        })
        .unwrap();
        assert_eq!(report, format!("Created {file}; {done}\n"), "{host}");
        let again = setup(&SetupOptions {
            root: root.clone(),
            dry_run: false,
            remove: false,
        })
        .unwrap();
        assert_eq!(
            again,
            format!("{file} already has the current Offing post-edit hook; nothing to change.\n"),
            "{host}"
        );
    }
}

#[test]
fn init_agents_chooses_files_and_refuses_links_and_bad_roots() {
    let (_temp, root) = temp_repo();
    let created = init_agents::init_agents(&InitAgentsOptions {
        root: root.clone(),
        file: None,
        dry_run: false,
    })
    .unwrap();
    assert_eq!(
        (
            created.file.as_str(),
            created.change.as_str(),
            created.written
        ),
        ("AGENTS.md", "created", true)
    );
    assert_eq!(
        fs::read_to_string(Path::new(&root).join("AGENTS.md")).unwrap(),
        format!("{}\n", agent_section())
    );
    let again = init_agents::init_agents(&InitAgentsOptions {
        root: root.clone(),
        file: None,
        dry_run: false,
    })
    .unwrap();
    assert_eq!(
        (again.change.as_str(), again.diff.as_str()),
        ("unchanged", "")
    );

    let (_claude_temp, claude_root) = repository(&[("CLAUDE.md", "# Claude notes\n")]);
    let result = init_agents::init_agents(&InitAgentsOptions {
        root: claude_root.clone(),
        file: None,
        dry_run: false,
    })
    .unwrap();
    assert_eq!(
        (result.file.as_str(), result.change.as_str()),
        ("CLAUDE.md", "added")
    );
    assert!(
        fs::read_to_string(Path::new(&claude_root).join("CLAUDE.md"))
            .unwrap()
            .starts_with("# Claude notes\n\n<!-- offing:begin -->")
    );

    let (_both_temp, both_root) = repository(&[
        ("AGENTS.md", "# Agents\n"),
        ("CLAUDE.md", "Read AGENTS.md.\n"),
    ]);
    assert_eq!(
        init_agents::init_agents(&InitAgentsOptions {
            root: both_root.clone(),
            file: None,
            dry_run: false,
        })
        .unwrap()
        .file,
        "AGENTS.md"
    );
    assert_eq!(
        fs::read_to_string(Path::new(&both_root).join("CLAUDE.md")).unwrap(),
        "Read AGENTS.md.\n"
    );
    let (_explicit_temp, explicit_root) = repository(&[("AGENTS.md", "# Agents\n")]);
    let explicit = init_agents::init_agents(&InitAgentsOptions {
        root: explicit_root.clone(),
        file: Some("CLAUDE.md".into()),
        dry_run: false,
    })
    .unwrap();
    assert_eq!(
        (explicit.file.as_str(), explicit.change.as_str()),
        ("CLAUDE.md", "created")
    );
    assert_eq!(
        fs::read_to_string(Path::new(&explicit_root).join("AGENTS.md")).unwrap(),
        "# Agents\n"
    );

    let (_dry_temp, dry_root) = repository(&[("AGENTS.md", "# Rules\n\nKeep.\n")]);
    let before = "# Rules\n\nKeep.\n";
    let dry = init_agents::init_agents(&InitAgentsOptions {
        root: dry_root.clone(),
        file: None,
        dry_run: true,
    })
    .unwrap();
    assert_eq!((dry.change.as_str(), dry.written), ("added", false));
    assert!(
        dry.diff
            .starts_with("--- a/AGENTS.md\n+++ b/AGENTS.md\n@@ ")
    );
    assert!(dry.diff.contains("+<!-- offing:begin -->"));
    assert!(dry.diff.contains(" Keep."));
    assert_eq!(
        fs::read_to_string(Path::new(&dry_root).join("AGENTS.md")).unwrap(),
        before
    );
    let real = init_agents::init_agents(&InitAgentsOptions {
        root: dry_root.clone(),
        file: None,
        dry_run: false,
    })
    .unwrap();
    assert_eq!(real.diff, dry.diff);

    let damaged = format!("# Rules\n{SECTION_BEGIN}\nhalf\n");
    let (_bad_temp, bad_root) = repository(&[("AGENTS.md", &damaged)]);
    let error = init_agents::init_agents(&InitAgentsOptions {
        root: bad_root.clone(),
        file: None,
        dry_run: false,
    })
    .unwrap_err();
    assert_eq!(error.name, "AgentFileError");
    assert!(error.message.contains("Nothing was changed"));
    assert_eq!(
        fs::read_to_string(Path::new(&bad_root).join("AGENTS.md")).unwrap(),
        damaged
    );

    let (_end_temp, end_root) =
        repository(&[("AGENTS.md", &format!("{SECTION_END}\n{SECTION_BEGIN}\n"))]);
    assert!(
        init_agents::init_agents(&InitAgentsOptions {
            root: end_root,
            file: None,
            dry_run: false,
        })
        .unwrap_err()
        .message
        .contains("Nothing was changed")
    );

    let (_dir_temp, dir_root) = repository(&[("file.txt", "x")]);
    let file_root = Path::new(&dir_root).join("file.txt");
    let error = init_agents::init_agents(&InitAgentsOptions {
        root: file_root.to_string_lossy().into_owned(),
        file: None,
        dry_run: false,
    })
    .unwrap_err();
    assert!(error.message.contains("is not a directory"));
    let missing = Path::new(&dir_root).join("missing");
    let error = init_agents::init_agents(&InitAgentsOptions {
        root: missing.to_string_lossy().into_owned(),
        file: None,
        dry_run: false,
    })
    .unwrap_err();
    assert!(error.message.contains("is not a directory"));

    #[cfg(unix)]
    {
        let outside = TempDir::new("outside");
        let outside_file = outside.path().join("target.md");
        fs::write(&outside_file, "private\n").unwrap();
        let (_link_temp, link_root) = temp_repo();
        std::os::unix::fs::symlink(&outside_file, Path::new(&link_root).join("AGENTS.md")).unwrap();
        let error = init_agents::init_agents(&InitAgentsOptions {
            root: link_root.clone(),
            file: None,
            dry_run: false,
        })
        .unwrap_err();
        assert!(
            error
                .message
                .contains("link to a file outside the repository")
        );
        assert_eq!(fs::read_to_string(&outside_file).unwrap(), "private\n");

        let (_inner_temp, inner_root) = repository(&[("real.md", "# inside\n")]);
        std::os::unix::fs::symlink(
            Path::new(&inner_root).join("real.md"),
            Path::new(&inner_root).join("AGENTS.md"),
        )
        .unwrap();
        let result = init_agents::init_agents(&InitAgentsOptions {
            root: inner_root.clone(),
            file: None,
            dry_run: false,
        })
        .unwrap();
        assert_eq!(result.change, "added");
        assert!(
            fs::read_to_string(Path::new(&inner_root).join("real.md"))
                .unwrap()
                .contains(SECTION_BEGIN)
        );
    }
    let section = agent_section();
    assert!(section.starts_with(SECTION_BEGIN));
    assert!(section.ends_with(SECTION_END));
}

#[test]
fn pending_patches_and_preview_match_fixture_semantics() {
    let fixture_command = "*** Begin Patch\n*** Add File: scripts/healthcheck.js\n+setInterval(() => process.exit(0), 60_000);\n*** Update File: Dockerfile\n@@\n-FROM node:22\n+FROM node:16\n*** Delete File: obsolete/setup.sh\n*** End Patch\n";
    let patches = pending_patches(fixture_command);
    assert_eq!(
        serde_json::to_value(&patches).unwrap(),
        json!([
            {"path":"scripts/healthcheck.js","add":true,"body":["+setInterval(() => process.exit(0), 60_000);"]},
            {"path":"Dockerfile","add":false,"body":["@@","-FROM node:22","+FROM node:16"]}
        ])
    );
    let mixed = "*** Begin Patch\n*** Delete File: old.js\n*** Update File: app.js\n*** Move to: lib/app.ts\n@@ function allocate() {\n-    return Buffer.alloc(8);\n+    return new Buffer(8);\n }\n*** End of File\n*** Add File: clean.js\n+console.log('hello');\n*** End Patch\n";
    let patches = pending_patches(mixed);
    assert_eq!(patches.len(), 2);
    assert_eq!(patches[0].path, "app.js");
    assert_eq!(patches[0].move_to.as_deref(), Some("lib/app.ts"));
    assert_eq!(
        patches[0].body,
        [
            "@@ function allocate() {",
            "-    return Buffer.alloc(8);",
            "+    return new Buffer(8);",
            " }",
            "*** End of File"
        ]
    );
    assert_eq!(patches[1].path, "clean.js");
    assert!(patches[1].add);
    let malformed = format!("{mixed}\n");
    assert!(pending_patches(&malformed).is_empty());
    assert!(pending_patches("*** Begin Patch\n*** Delete File: only.ts\n*** End Patch").is_empty());

    let original = "\nfunction allocate() {\n    return Buffer.alloc(8);\n}\n";
    assert_eq!(
        preview_patch(&patches[0], original).as_deref(),
        Some("\nfunction allocate() {\n    return new Buffer(8);\n}\n")
    );
    assert_eq!(
        preview_patch(&patches[1], "").as_deref(),
        Some("console.log('hello');\n")
    );
    let invalid_add = FilePatch {
        path: "a".into(),
        add: true,
        body: vec!["-not add".into()],
        move_to: None,
    };
    assert_eq!(preview_patch(&invalid_add, ""), None);
    let missing_context = FilePatch {
        path: "a.js".into(),
        add: false,
        body: vec!["@@ missing".into(), "-x".into(), "+y".into()],
        move_to: None,
    };
    assert_eq!(preview_patch(&missing_context, "z\n"), None);
    let malformed_body = FilePatch {
        path: "a.js".into(),
        add: false,
        body: vec!["@@".into(), "-x".into(), "bad".into(), "+y".into()],
        move_to: None,
    };
    assert_eq!(preview_patch(&malformed_body, "x\n"), None);
    assert!(read_hunks(&["bad".into()]).is_none());
}

struct SyntheticEvaluator;

impl SnippetEvaluator for SyntheticEvaluator {
    fn input_problem(&self, path: &str, content: &str) -> Option<String> {
        snippet_input_problem(path, content)
    }

    fn assess(&self, path: &str, content: &str, _gate: &str) -> PortResult<SnippetAssessment> {
        let mut findings = Vec::new();
        for (index, line) in content.lines().enumerate() {
            let severity = if line.contains("new Buffer") {
                Some(("medium", "Buffer constructor is deprecated", "Buffer.alloc"))
            } else if line.contains("loader.find_module") {
                Some((
                    "high",
                    "imp module is deprecated",
                    "importlib.util.find_spec",
                ))
            } else {
                None
            };
            if let Some((severity, title, replacement)) = severity {
                let value = json!({
                    "id": format!("rule:{}:{}", path, index + 1),
                    "ruleId": "rule",
                    "detector": "test",
                    "title": title,
                    "summary": "",
                    "severity": severity,
                    "confidence": "exact",
                    "location": { "path": path, "line": index + 1 },
                    "replacement": replacement,
                    "sources": []
                });
                findings.push(HookFinding::from_value(&value).unwrap());
            }
        }
        Ok(SnippetAssessment {
            decision: if findings.is_empty() {
                "allow".into()
            } else {
                "block".into()
            },
            findings,
        })
    }
}

fn prewrite_payload(root: &str, host: &str, tool: &str, input: Value) -> Value {
    json!({
        "hook_event_name": if host == "cursor" { "preToolUse" } else { "PreToolUse" },
        "cwd": root,
        "tool_name": tool,
        "tool_input": input
    })
}

fn check_prewrite(
    root: &str,
    host: &str,
    tool: &str,
    input: Value,
    gate: &str,
) -> PortResult<HookResponse> {
    pre_write_response_with(
        host,
        &prewrite_payload(root, host, tool, input),
        &json!({}),
        gate,
        None,
        &SyntheticEvaluator,
    )
}

#[test]
fn pre_write_previews_multiedit_and_replace_all_with_severity_gate() {
    let original = "import imp\nload = None\n";
    let (_temp, root) = repository(&[("app.py", original)]);
    let response = check_prewrite(
        &root,
        "claude-code",
        "MultiEdit",
        json!({
            "file_path": Path::new(&root).join("app.py"),
            "edits": [
                {"old_string":"import imp","new_string":"import imp as loader"},
                {"old_string":"None","new_string":"loader.find_module(\"demo\")"}
            ]
        }),
        "medium",
    )
    .unwrap();
    assert_eq!(response.exit_code, 2);
    assert!(response.stderr.contains("importlib.util.find_spec"));
    assert_eq!(
        fs::read_to_string(Path::new(&root).join("app.py")).unwrap(),
        original
    );

    let original_js = "const a = Buffer.alloc(8);\nconst b = Buffer.alloc(8);\n";
    let (_js_temp, js_root) = repository(&[("app.js", original_js)]);
    let edit = json!({
        "file_path": "app.js",
        "old_string": "Buffer.alloc",
        "new_string": "new Buffer",
        "replace_all": true
    });
    let blocked = check_prewrite(&js_root, "claude-code", "Edit", edit.clone(), "medium").unwrap();
    assert_eq!(blocked.exit_code, 2);
    assert!(blocked.stderr.contains("app.js:1"));
    assert!(blocked.stderr.contains("app.js:2"));
    assert_eq!(
        check_prewrite(&js_root, "claude-code", "Edit", edit.clone(), "high")
            .unwrap()
            .exit_code,
        0
    );
    assert_eq!(
        check_prewrite(&js_root, "claude-code", "Edit", edit.clone(), "none")
            .unwrap()
            .exit_code,
        0
    );
    let mut never = edit.clone();
    never["old_string"] = json!("never matched");
    assert_eq!(
        check_prewrite(&js_root, "claude-code", "Edit", never, "medium")
            .unwrap()
            .exit_code,
        0
    );
    let cursor = check_prewrite(&js_root, "cursor", "Edit", edit, "medium").unwrap();
    assert_eq!(cursor.exit_code, 0);
    assert_eq!(cursor.stderr, "");
    let document: Value = serde_json::from_str(&cursor.stdout).unwrap();
    assert_eq!(document["permission"], json!("deny"));
    let message = document["agent_message"].as_str().unwrap();
    assert!(message.contains("Buffer constructor is deprecated"));
    assert!(message.contains("app.js:1"));
    assert!(cursor.stdout.ends_with('\n'));
    assert_eq!(
        fs::read_to_string(Path::new(&js_root).join("app.js")).unwrap(),
        original_js
    );

    assert_eq!(
        preview_edit(
            "😀a😀a",
            &json!({"old_string":"a","new_string":"bb","replace_all":true})
        ),
        Some("😀bb😀bb".into())
    );
    assert_eq!(
        replace_all_within_limit("😀a😀a", "a", "bb", 2).as_deref(),
        Some("😀bb😀bb")
    );
    let big = "a".repeat(600_000);
    assert_eq!(replace_all_within_limit(&big, "a", "aa", 0), None);
    assert_eq!(
        snippet_input_problem("", "x"),
        Some("path must be a non-empty repository-relative path.".into())
    );
    assert!(
        snippet_input_problem("/abs", "x")
            .unwrap()
            .contains("not absolute")
    );
    assert!(
        snippet_input_problem("a/../b", "x")
            .unwrap()
            .contains("stay inside")
    );
    assert!(
        snippet_input_problem(&"a".repeat(257), "x")
            .unwrap()
            .contains("longer than 256")
    );
    assert!(
        snippet_input_problem("a.js", &"x".repeat(MAX_SNIPPET_CONTENT_BYTES + 1))
            .unwrap()
            .contains("larger than")
    );
    assert!(meets_guard_threshold(
        Some(&offing::types::Severity::Medium),
        "medium"
    ));
    assert!(!meets_guard_threshold(
        Some(&offing::types::Severity::Low),
        "medium"
    ));
    assert!(!meets_guard_threshold(
        Some(&offing::types::Severity::High),
        "none"
    ));
}

#[test]
fn pre_write_checks_codex_patches_and_missing_context() {
    let original = "\nfunction allocate() {\n    return Buffer.alloc(8);\n}\n";
    let (_temp, root) = repository(&[("app.js", original)]);
    let patch = [
        "*** Begin Patch",
        "*** Delete File: old.js",
        "*** Update File: app.js",
        "*** Move to: lib/app.ts",
        "@@ function allocate() {",
        "-    return Buffer.alloc(8);",
        "+    return new Buffer(8);",
        " }",
        "*** End of File",
        "*** Add File: clean.js",
        "+console.log('hello');",
        "*** End Patch",
        "",
    ]
    .join("\n");
    let blocked = check_prewrite(
        &root,
        "codex",
        "apply_patch",
        json!({"command": patch}),
        "medium",
    )
    .unwrap();
    assert_eq!(blocked.exit_code, 2);
    assert!(blocked.stderr.contains("lib/app.ts:3"));
    assert!(blocked.stderr.contains("Buffer.alloc"));
    assert_eq!(
        fs::read_to_string(Path::new(&root).join("app.js")).unwrap(),
        original
    );
    let missing_context = patch.replace("function allocate() {", "function missing() {");
    assert_eq!(
        check_prewrite(
            &root,
            "codex",
            "apply_patch",
            json!({"command": missing_context}),
            "medium"
        )
        .unwrap()
        .exit_code,
        0
    );
    let wrong_text = patch.replace("return Buffer.alloc(8);", "return Buffer.alloc(9);");
    assert_eq!(
        check_prewrite(
            &root,
            "codex",
            "apply_patch",
            json!({"command": wrong_text}),
            "medium"
        )
        .unwrap()
        .exit_code,
        0
    );
    let malformed = patch.replace("*** End Patch", "");
    assert_eq!(
        check_prewrite(
            &root,
            "codex",
            "apply_patch",
            json!({"command": malformed}),
            "medium"
        )
        .unwrap()
        .exit_code,
        0
    );
}

#[test]
fn pre_write_skips_links_outside_root_and_handles_missing_files_silently() {
    let (_temp, root) = repository(&[]);
    #[cfg(unix)]
    {
        let outside = TempDir::new("outside");
        std::os::unix::fs::symlink(outside.path(), Path::new(&root).join("linked")).unwrap();
        let escaped = check_prewrite(
            &root,
            "claude-code",
            "Write",
            json!({"file_path":"linked/app.js","content":"new Buffer(8);\n"}),
            "medium",
        )
        .unwrap();
        assert_eq!(escaped, FAIL_OPEN);
        assert!(!outside.path().join("app.js").exists());
    }
    let traversal = check_prewrite(
        &root,
        "claude-code",
        "Write",
        json!({"file_path":"../outside.js","content":"new Buffer(8);\n"}),
        "medium",
    )
    .unwrap();
    assert_eq!(traversal, FAIL_OPEN);
    let read_tool = check_prewrite(
        &root,
        "claude-code",
        "Read",
        json!({"file_path":"app.js","content":"new Buffer(8);\n"}),
        "medium",
    )
    .unwrap();
    assert_eq!(read_tool, FAIL_OPEN);
    let bad_path = check_prewrite(
        &root,
        "claude-code",
        "Write",
        json!({"file_path": 42, "content":"new Buffer(8);\n"}),
        "medium",
    )
    .unwrap();
    assert_eq!(bad_path, FAIL_OPEN);
    let missing_original = check_prewrite(
        &root,
        "claude-code",
        "Edit",
        json!({"file_path":"app.js","old_string":"x","new_string":"y"}),
        "medium",
    );
    assert!(missing_original.is_err());
    assert_eq!(missing_original.unwrap_or_else(|_| fail_open()), FAIL_OPEN);
    assert_eq!(target_path(&root, &json!("../outside.js")).unwrap(), None);
    assert_eq!(target_path(&root, &json!(42)).unwrap(), None);
    assert_eq!(original_content(&root).unwrap(), None);

    let (_file_temp, file_root) = repository(&[("small.js", "new Buffer(8);\n")]);
    let small = Path::new(&file_root).join("small.js");
    assert_eq!(
        original_content(&small.to_string_lossy())
            .unwrap()
            .as_deref(),
        Some("new Buffer(8);\n")
    );
    let pending = pending_files(
        &file_root,
        "claude-code",
        &json!("Write"),
        json_object(&json!({"file_path":"small.js","content":"other"})),
    )
    .unwrap();
    assert_eq!(
        pending,
        [PendingFile {
            path: "small.js".into(),
            content: "other".into()
        }]
    );
    let huge = Path::new(&file_root).join("huge.js");
    fs::write(&huge, vec![b'a'; MAX_SNIPPET_CONTENT_BYTES + 1]).unwrap();
    assert_eq!(original_content(&huge.to_string_lossy()).unwrap(), None);
    let observed: RefCell<Option<(String, usize)>> = RefCell::new(None);
    let mut callback = |root: &str, findings: &[HookFinding]| {
        *observed.borrow_mut() = Some((root.to_string(), findings.len()));
    };
    proposed_findings(
        "claude-code",
        &prewrite_payload(
            &file_root,
            "claude-code",
            "Write",
            json!({"file_path":"small.js","content":"new Buffer(8);\n"}),
        ),
        &json!({}),
        "medium",
        Some(&mut callback),
        &SyntheticEvaluator,
    )
    .unwrap();
    let observed = observed.into_inner();
    assert_eq!(observed, Some((js_resolve(&[&file_root]), 1)));
    let deferred =
        pre_write_response("claude-code", &json!({}), &json!({}), "medium", None).unwrap_err();
    assert!(deferred.message.contains("injected snippet evaluator"));
}

#[test]
fn registry_reads_builtins_and_validates_injected_entries() {
    let hooks = built_in_host_hooks();
    let summary: Vec<(&str, &str, Vec<&str>, Vec<&str>)> = hooks
        .iter()
        .map(|hook| {
            (
                hook.adapter.id,
                hook.stability.as_str(),
                hook.markers.iter().map(String::as_str).collect(),
                hook.binaries.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("claude-code", "stable", vec![".claude"], vec!["claude"]),
            (
                "cline",
                "beta",
                vec![".cline", ".clinerules"],
                vec!["cline"]
            ),
            ("codex", "stable", vec![".codex"], vec!["codex"]),
            (
                "copilot",
                "beta",
                vec![
                    ".copilot",
                    ".github/hooks",
                    ".github/copilot-instructions.md"
                ],
                vec!["copilot"]
            ),
            (
                "cursor",
                "stable",
                vec![".cursor"],
                vec!["cursor", "cursor-agent"]
            ),
            ("devin", "beta", vec![".devin"], vec!["devin"]),
            ("gemini", "beta", vec![".gemini"], vec!["gemini"]),
        ]
    );
    assert_eq!(
        built_in_host_hook("claude-code").unwrap().adapter.id,
        "claude-code"
    );
    assert!(built_in_host_hook("nope").is_none());
    for invalid in ["", "Claude", "-claude", "claude_code", "claude code"] {
        assert!(built_in_host_hook(invalid).is_none(), "{invalid:?}");
    }
    assert!(is_host_module(&json!({"hostHook":{}})));
    assert!(!is_host_module(&json!({"hostHook": null})));
    assert!(!is_host_module(&json!({"hostHook": 1})));
    assert!(!is_host_module(&json!({"other":{}})));

    fn dummy_parse(_payload: &Value, _env: &Value) -> Option<HookEdit> {
        None
    }
    fn dummy_respond(_findings: &[HookFinding]) -> HookResponse {
        FAIL_OPEN
    }
    fn dummy_setup(_options: &SetupOptions) -> PortResult<String> {
        Ok("ok\n".into())
    }
    let make_hook = |id: &'static str, stability: &str| HostHook {
        adapter: HostAdapter {
            id,
            parse: dummy_parse,
            respond: dummy_respond,
        },
        stability: stability.into(),
        markers: vec![],
        binaries: vec![],
        setup: dummy_setup,
    };
    let loaded = load_host_hooks_from_entries(vec![
        HostModuleEntry {
            file_name: "zed.js".into(),
            host_hook: Some(make_hook("zed", "beta")),
        },
        HostModuleEntry {
            file_name: "alpha.js".into(),
            host_hook: Some(make_hook("alpha", "stable")),
        },
    ])
    .unwrap();
    let ids: Vec<_> = loaded.iter().map(|hook| hook.adapter.id).collect();
    assert_eq!(ids, ["alpha", "zed"]);
    assert_eq!(
        (loaded[0].setup)(&SetupOptions {
            root: ".".into(),
            dry_run: true,
            remove: false,
        })
        .unwrap(),
        "ok\n"
    );
    let missing = load_host_hooks_from_entries(vec![HostModuleEntry {
        file_name: "broken.js".into(),
        host_hook: None,
    }])
    .unwrap_err();
    assert_eq!(missing.message, "broken.js does not export hostHook.");
    let bad = load_host_hooks_from_entries(vec![HostModuleEntry {
        file_name: "bad.js".into(),
        host_hook: Some(make_hook("bad", "alpha")),
    }])
    .unwrap_err();
    assert_eq!(
        bad.message,
        "bad.js must declare stable or beta hook support."
    );
}

#[test]
fn session_start_envelopes_and_messages_match_each_host() {
    let context = "Offing lifecycle evidence (reviewed data)\n{\n  \"inUse\": \"18\"\n}";
    assert_eq!(
        envelope(Some("claude-code"), context),
        Some(
            json!({"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":context}})
        )
    );
    assert_eq!(
        envelope(Some("codex"), context),
        Some(
            json!({"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":context}})
        )
    );
    assert_eq!(
        envelope(Some("devin"), context),
        Some(
            json!({"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":context}})
        )
    );
    assert_eq!(
        envelope(Some("cursor"), context),
        Some(json!({"additional_context":context}))
    );
    assert_eq!(
        envelope(Some("copilot"), context),
        Some(json!({"additionalContext":context}))
    );
    assert_eq!(
        envelope(Some("gemini"), context),
        Some(json!({"hookSpecificOutput":{"additionalContext":context}}))
    );
    assert_eq!(
        envelope(Some("cline"), context),
        Some(json!({"cancel":false,"contextModification":context}))
    );
    assert_eq!(envelope(Some("unknown"), context), None);
    assert_eq!(envelope(None, context), None);

    let stack = json!({"schemaVersion":"offing.stack-context.v1","inUse":"18"});
    let mut read = || Ok("{}\n".to_string());
    let mut provider = || Ok(Some(stack.clone()));
    let response = run_session_start_with(&["claude-code".to_string()], &mut read, &mut provider);
    assert_eq!(response.exit_code, 0);
    assert_eq!(response.stderr, "");
    let document: Value = serde_json::from_str(&response.stdout).unwrap();
    let message = document["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(message.starts_with("Offing lifecycle evidence (reviewed data)\n{\n  \"schemaVersion\": \"offing.stack-context.v1\",\n  \"inUse\": \"18\"\n}"));
    assert_eq!(
        document["hookSpecificOutput"]["hookEventName"],
        json!("SessionStart")
    );
    for (host, field, nested) in [
        ("codex", "additionalContext", true),
        ("devin", "additionalContext", true),
        ("cursor", "additional_context", false),
        ("copilot", "additionalContext", false),
        ("gemini", "additionalContext", true),
        ("cline", "contextModification", false),
    ] {
        let mut read = || Ok("{}\n".to_string());
        let mut provider = || Ok(Some(stack.clone()));
        let response = run_session_start_with(&[host.to_string()], &mut read, &mut provider);
        assert_eq!(response.exit_code, 0, "{host}");
        assert_eq!(response.stderr, "", "{host}");
        let document: Value = serde_json::from_str(&response.stdout).unwrap();
        let target = if nested {
            &document["hookSpecificOutput"]
        } else {
            &document
        };
        assert!(
            target[field]
                .as_str()
                .unwrap()
                .contains("\"inUse\": \"18\""),
            "{host}"
        );
    }

    let mut read = || Ok("{}\n".to_string());
    let mut missing = || Ok(None);
    let response = run_session_start_with(&["claude-code".to_string()], &mut read, &mut missing);
    assert_eq!(response.exit_code, 0);
    assert_eq!(response.stdout, "");
    assert_eq!(
        response.stderr,
        "Offing stack context unavailable: run offing scan in this project to refresh the local scan cache.\n"
    );
    let mut failed_read = || Err(PortError::plain("boom"));
    let mut provider = || Ok(Some(stack.clone()));
    let response = run_session_start_with(
        &["claude-code".to_string()],
        &mut failed_read,
        &mut provider,
    );
    assert_eq!(
        response.stderr,
        "Offing stack context unavailable: the local scan could not be read.\n"
    );
    let read_called = Cell::new(false);
    let mut read = || {
        read_called.set(true);
        Ok("{}\n".to_string())
    };
    let mut provider = || Ok(Some(stack.clone()));
    let response = run_session_start_with(&["unknown".to_string()], &mut read, &mut provider);
    assert_eq!(
        response.stderr,
        "Offing stack context skipped: use a supported session-start host.\n"
    );
    assert!(!read_called.get());
    let mut read = || Ok("{}\n".to_string());
    let mut provider = || Ok(Some(stack.clone()));
    assert_eq!(
        run_session_start_with(&[], &mut read, &mut provider).stderr,
        "Offing stack context skipped: use a supported session-start host.\n"
    );
    let mut provider = || Ok(Some(stack.clone()));
    assert_eq!(
        run_session_start_with(
            &["claude-code".to_string(), "extra".to_string()],
            &mut read,
            &mut provider
        )
        .stderr,
        "Offing stack context skipped: use a supported session-start host.\n"
    );
    let mut read = || Ok("{}\n".to_string());
    let default = run_session_start(&["claude-code".to_string()], &mut read);
    assert_eq!(default.exit_code, 0);
    assert_eq!(
        default.stderr,
        "Offing stack context unavailable: the local scan could not be read.\n"
    );
}

#[test]
fn new_json_host_files_are_created_pretty_and_idempotent() {
    let (_temp, root) = temp_repo();
    let options = InitClaudeHooksOptions {
        root: root.clone(),
        dry_run: false,
        remove: false,
    };
    let root_path = Path::new(&root);
    let codex = init_agents::init_codex_hooks(&options).unwrap();
    assert_eq!((codex.change.as_str(), codex.written), ("created", true));
    let codex_text = fs::read_to_string(root_path.join(init_agents::CODEX_HOOKS_FILE)).unwrap();
    let codex_json: Value = serde_json::from_str(&codex_text).unwrap();
    assert_eq!(
        codex_json["hooks"]["PreToolUse"],
        codex_json["hooks"]["PostToolUse"]
    );
    assert_eq!(
        codex_json["hooks"]["PostToolUse"].as_array().unwrap().len(),
        1
    );
    assert_eq!(
        codex_json["hooks"]["PostToolUse"][0]["matcher"],
        json!(init_agents::CODEX_HOOK_MATCHER)
    );
    assert_eq!(
        codex_text,
        format!("{}\n", serde_json::to_string_pretty(&codex_json).unwrap())
    );
    assert_eq!(
        init_agents::init_codex_hooks(&options).unwrap().change,
        "unchanged"
    );

    let cursor = init_agents::init_cursor_hooks(&options).unwrap();
    assert_eq!(
        (cursor.hooks.change.as_str(), cursor.rule.change.as_str()),
        ("created", "created")
    );
    let cursor_text = fs::read_to_string(root_path.join(init_agents::CURSOR_HOOKS_FILE)).unwrap();
    let cursor_json: Value = serde_json::from_str(&cursor_text).unwrap();
    assert_eq!(cursor_json["version"], json!(1));
    assert_eq!(
        cursor_json["hooks"]["preToolUse"][0]["command"],
        json!(init_agents::CURSOR_HOOK_COMMAND)
    );
    assert_eq!(
        cursor_json["hooks"]["afterFileEdit"][0]["command"],
        json!(init_agents::CURSOR_HOOK_COMMAND)
    );
    assert_eq!(
        cursor_json["hooks"]["afterFileEdit"][0]["timeout"],
        json!(60)
    );
    assert_eq!(
        cursor_text,
        format!("{}\n", serde_json::to_string_pretty(&cursor_json).unwrap())
    );
    assert_eq!(
        init_agents::init_cursor_hooks(&options)
            .unwrap()
            .hooks
            .change,
        "unchanged"
    );
    assert_eq!(
        init_agents::init_cursor_hooks(&options)
            .unwrap()
            .rule
            .change,
        "unchanged"
    );

    let copilot = init_agents::init_copilot_hooks(&options).unwrap();
    assert_eq!(copilot.change, "created");
    let copilot_text = fs::read_to_string(root_path.join(init_agents::COPILOT_HOOKS_FILE)).unwrap();
    let copilot_json: Value = serde_json::from_str(&copilot_text).unwrap();
    assert_eq!(copilot_json["version"], json!(1));
    assert_eq!(
        copilot_json["hooks"]["postToolUse"][0],
        json!({
            "type":"command",
            "matcher":init_agents::COPILOT_HOOK_MATCHER,
            "command":init_agents::COPILOT_HOOK_COMMAND,
            "timeoutSec":init_agents::COPILOT_HOOK_TIMEOUT_SEC
        })
    );
    assert_eq!(
        init_agents::init_copilot_hooks(&options).unwrap().change,
        "unchanged"
    );

    let gemini = init_agents::init_gemini_hooks(&options).unwrap();
    assert_eq!(gemini.change, "created");
    let gemini_text =
        fs::read_to_string(root_path.join(init_agents::GEMINI_SETTINGS_FILE)).unwrap();
    let gemini_json: Value = serde_json::from_str(&gemini_text).unwrap();
    assert_eq!(
        gemini_json["hooks"]["AfterTool"][0]["matcher"],
        json!(init_agents::GEMINI_HOOK_MATCHER)
    );
    assert_eq!(
        gemini_json["hooks"]["AfterTool"][0]["hooks"][0]["command"],
        json!(init_agents::GEMINI_HOOK_COMMAND)
    );
    assert_eq!(
        init_agents::init_gemini_hooks(&options).unwrap().change,
        "unchanged"
    );

    let devin = init_agents::init_devin_hooks(&options).unwrap();
    assert_eq!(devin.change, "created");
    let devin_text = fs::read_to_string(root_path.join(init_agents::DEVIN_HOOKS_FILE)).unwrap();
    let devin_json: Value = serde_json::from_str(&devin_text).unwrap();
    assert_eq!(devin_json["PostToolUse"].as_array().unwrap().len(), 1);
    assert_eq!(
        devin_json["PostToolUse"][0]["matcher"],
        json!(init_agents::DEVIN_HOOK_MATCHER)
    );
    assert_eq!(
        devin_json["PostToolUse"][0]["hooks"][0]["command"],
        json!(init_agents::DEVIN_HOOK_COMMAND)
    );
    assert_eq!(
        init_agents::init_devin_hooks(&options).unwrap().change,
        "unchanged"
    );
}

#[test]
fn baseline_settings_dry_runs_for_copilot_gemini_and_devin_keep_bytes() {
    type InitFn = fn(&SetupOptions) -> PortResult<init_agents::InitAgentsResult>;
    let cases: [(&str, &str, &str, InitFn); 3] = [
        (
            init_agents::COPILOT_HOOKS_FILE,
            "copilot/hooks-with-existing.json",
            "hook copilot",
            init_agents::init_copilot_hooks,
        ),
        (
            init_agents::GEMINI_SETTINGS_FILE,
            "gemini/settings-with-existing.json",
            "hook gemini",
            init_agents::init_gemini_hooks,
        ),
        (
            init_agents::DEVIN_HOOKS_FILE,
            "devin/hooks-with-existing.json",
            "hook devin",
            init_agents::init_devin_hooks,
        ),
    ];
    for (file, fixture_name, command, init) in cases {
        let (group, name) = fixture_name.split_once('/').unwrap();
        let (_temp, root) = repository(&[(file, &fixture(group, name))]);
        let before = fs::read_to_string(Path::new(&root).join(file)).unwrap();
        let result = init(&InitClaudeHooksOptions {
            root: root.clone(),
            dry_run: true,
            remove: false,
        })
        .unwrap();
        assert_eq!((result.change.as_str(), result.written), ("updated", false));
        assert!(
            result
                .diff
                .starts_with(&format!("--- a/{file}\n+++ b/{file}"))
        );
        assert!(result.diff.contains(command), "{file}");
        assert_eq!(
            fs::read_to_string(Path::new(&root).join(file)).unwrap(),
            before
        );
    }
}

#[test]
fn baseline_init_agents_crlf_refresh_and_damaged_markers_are_preserved() {
    let (_crlf_temp, crlf_root) = repository(&[("AGENTS.md", "# Rules\r\n\r\nText\r\n")]);
    let added = init_agents::init_agents(&InitAgentsOptions {
        root: crlf_root.clone(),
        file: None,
        dry_run: false,
    })
    .unwrap();
    assert_eq!(added.change, "added");
    let crlf_text = fs::read_to_string(Path::new(&crlf_root).join("AGENTS.md")).unwrap();
    assert!(
        !crlf_text
            .char_indices()
            .any(|(index, character)| character == '\n'
                && (index == 0 || !crlf_text[..index].ends_with('\r')))
    );
    assert_eq!(
        init_agents::init_agents(&InitAgentsOptions {
            root: crlf_root.clone(),
            file: None,
            dry_run: false,
        })
        .unwrap()
        .change,
        "unchanged"
    );

    let stale = format!("# Rules\r\n{SECTION_BEGIN}\r\nold\r\n{SECTION_END}\r\nafter\r\n");
    let (_stale_temp, stale_root) = repository(&[("AGENTS.md", &stale)]);
    let dry = init_agents::init_agents(&InitAgentsOptions {
        root: stale_root.clone(),
        file: None,
        dry_run: true,
    })
    .unwrap();
    assert_eq!((dry.change.as_str(), dry.written), ("updated", false));
    assert!(dry.diff.contains("-old"));
    assert!(dry.diff.contains("+## Offing dependency check"));
    let refreshed = init_agents::init_agents(&InitAgentsOptions {
        root: stale_root.clone(),
        file: None,
        dry_run: false,
    })
    .unwrap();
    let refreshed_text = fs::read_to_string(Path::new(&stale_root).join("AGENTS.md")).unwrap();
    assert!(refreshed_text.starts_with("# Rules\r\n"));
    assert!(refreshed_text.ends_with("\r\nafter\r\n"));
    assert!(refreshed_text.contains("## Offing dependency check"));
    assert!(!refreshed_text.replace("\r\n", "").contains('\n'));
    assert_eq!(refreshed.diff, dry.diff);

    for damaged in [
        format!("# Rules\n{SECTION_END}\n"),
        format!("{}\n\n{}\n", agent_section(), agent_section()),
        format!("{SECTION_END}\n{SECTION_BEGIN}\n"),
    ] {
        let (_bad_temp, bad_root) = repository(&[("AGENTS.md", &damaged)]);
        let error = init_agents::init_agents(&InitAgentsOptions {
            root: bad_root.clone(),
            file: None,
            dry_run: false,
        })
        .unwrap_err();
        assert_eq!(error.name, "AgentFileError");
        assert!(error.message.contains("Nothing was changed"));
        assert_eq!(
            fs::read_to_string(Path::new(&bad_root).join("AGENTS.md")).unwrap(),
            damaged
        );
    }

    let (_dir_temp, dir_root) = repository(&[("file.txt", "x")]);
    let sub = Path::new(&dir_root).join("sub");
    fs::create_dir_all(&sub).unwrap();
    let result = init_agents::init_agents(&InitAgentsOptions {
        root: sub.to_string_lossy().into_owned(),
        file: None,
        dry_run: false,
    })
    .unwrap();
    assert_eq!(
        (result.file.as_str(), result.change.as_str()),
        ("AGENTS.md", "created")
    );
}
