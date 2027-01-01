use offing::port::agent_hooks::json_edit::{HookJson, insert_hook, remove_hook};
use offing::port::answer_check::extract::extract_answer;
use offing::port::fix_hint::fix_hint_lines_value;
use offing::port::guard_parse::{parse_install, parse_npm_package};
use offing::port::instruction_audit::cli::run_instruction_audit;
use serde_json::json;

fn claude_spec() -> HookJson {
    serde_json::from_value(json!({
        "event": "PostToolUse",
        "entry": {
            "matcher": "Write|Edit|MultiEdit",
            "hooks": [{ "type": "command", "command": "offing hook claude-code", "timeout": 60 }]
        }
    }))
    .unwrap()
}

fn cursor_spec() -> HookJson {
    serde_json::from_value(json!({
        "event": "afterFileEdit",
        "versioned": true,
        "entry": { "command": "offing hook cursor", "timeout": 60 }
    }))
    .unwrap()
}

#[test]
fn duplicate_json_keys_are_refused_like_the_baseline_yaml_parse() {
    for text in [
        "{\"hooks\":{\"PostToolUse\":[]},\"hooks\":{}}\n",
        "{\"a\":1,\"a\":2}\n",
    ] {
        let error = insert_hook(text, &claude_spec()).unwrap_err();
        assert_eq!(error.name, "AgentFileError");
        assert_eq!(error.code.as_deref(), Some("invalid-agent-file"));
        assert_eq!(
            error.message,
            "Could not locate the hooks in the JSON config, so it was not changed."
        );
    }
    let error = remove_hook(
        "{\"hooks\":{\"afterFileEdit\":[]},\"hooks\":{}}\n",
        &cursor_spec(),
    )
    .unwrap_err();
    assert_eq!(
        error.message,
        "Could not locate the hooks in the JSON config, so it was not changed."
    );
}

#[test]
fn json_remove_keeps_signed_zero_and_sibling_bytes_like_node() {
    let spec: HookJson = serde_json::from_value(json!({
        "event": "PreToolUse",
        "entry": { "n": 0 }
    }))
    .unwrap();
    assert_eq!(
        remove_hook(r#"{"hooks":{"PreToolUse":[{"n":-0},{"n":0}]}}"#, &spec).unwrap(),
        r#"{"hooks":{"PreToolUse":[{"n":-0}]}}"#
    );
    let claude: HookJson = serde_json::from_value(json!({
        "event": "PostToolUse",
        "entry": {
            "matcher": "Write|Edit|MultiEdit",
            "hooks": [{ "type": "command", "command": "offing hook claude-code", "timeout": 60 }]
        }
    }))
    .unwrap();
    let text = "{\n  \"hooks\": {\n    \"PostToolUse\": [\n      {\n        \"matcher\": \"Read\",\n        \"hooks\": [{\"type\": \"command\", \"command\": \"echo read\", \"timeout\": 5}]\n      },\n      {\n        \"matcher\": \"Write|Edit|MultiEdit\",\n        \"hooks\": [{\"type\": \"command\", \"command\": \"npx --no-install offing hook claude-code\", \"timeout\": 60}]\n      }\n    ],\n    \"PreToolUse\": []\n  }\n}\n";
    assert_eq!(
        remove_hook(text, &claude).unwrap(),
        "{\n  \"hooks\": {\n    \"PostToolUse\": [\n      {\n        \"matcher\": \"Read\",\n        \"hooks\": [{\"type\": \"command\", \"command\": \"echo read\", \"timeout\": 5}]\n      }\n    ],\n    \"PreToolUse\": []\n  }\n}\n"
    );
}

#[test]
fn npm_ranges_accept_wildcard_patch_and_reject_unsafe_integers() {
    for (spec, version) in [
        ("demo@~1.x.3", "1.0.0"),
        ("demo@^1.x.3", "1.0.0"),
        ("demo@1.x.3", "1.0.0"),
        ("demo@~1.X.3", "1.0.0"),
        ("demo@^1.*.3", "1.0.0"),
        ("demo@9007199254740991.0.0", "9007199254740991.0.0"),
    ] {
        let package = parse_npm_package(spec).unwrap();
        let expected = if spec == "demo@1.x.3" {
            None
        } else {
            Some(version)
        };
        assert_eq!(package.version.as_deref(), expected, "{spec}");
    }
    assert_eq!(
        parse_npm_package("demo@9007199254740992.0.0")
            .unwrap()
            .version,
        None
    );
    let request = parse_install("npm", &["install".to_owned(), "demo@~1.x.3".to_owned()]).unwrap();
    let package = request.arguments[1].package.as_ref().unwrap();
    assert_eq!(package.version.as_deref(), Some("1.0.0"));
}

#[test]
fn npm_hyphen_ranges_accept_leading_equals_prefixes() {
    for (spec, version) in [
        ("demo@=1.2 - 2", "1.2.0"),
        ("demo@=1 - 1.2.3-0", "1.0.0"),
        ("demo@=* - 2", "0.0.0"),
        ("demo@=1.2 - =2", "1.2.0"),
        ("demo@= 1.2 - 2", "1.2.0"),
        ("demo@==1.2 - 2", "1.2.0"),
        ("demo@=1.x.3 - 2", "1.0.0"),
        ("demo@1 - =2.3.4-beta", "1.0.0"),
        ("demo@1 - =2", "1.0.0"),
        ("demo@1.2 - =2.3", "1.2.0"),
        ("demo@1.2.3 - =2.3.4-beta", "1.2.3"),
        ("demo@1.2.3 - v2.3.4", "1.2.3"),
        ("demo@1.2.3+meta - 2", "1.2.3"),
        ("demo@v1.2.3-beta - 2", "1.2.3-beta"),
    ] {
        let package = parse_npm_package(spec).unwrap();
        assert_eq!(package.version.as_deref(), Some(version), "{spec}");
    }
    for spec in [
        "demo@^1.2 - 2",
        "demo@~1.2 - 2",
        "demo@>=1.2 - 2",
        "demo@= - 2",
        "demo@1.2 - =",
        "demo@1.2 - 2.3 - 3",
        "demo@=1.2.3 - 2",
        "demo@1 - =2.3.4",
        "demo@vv1.2.3 - 2",
        "demo@=1.2.3-beta - 2",
        "demo@= 1.2.3 - 2",
        "demo@1 - vv2.3.4",
        "demo@=1.2.3 - =2",
        "demo@=1.2.3+meta - 2",
        "demo@1 - =2.3.4+meta",
        "demo@=1.2.3-beta - =2.0.0",
    ] {
        let package = parse_npm_package(spec).unwrap();
        assert_eq!(package.version, None, "{spec}");
    }
    let request =
        parse_install("npm", &["install".to_owned(), "demo@=1.2 - 2".to_owned()]).unwrap();
    let package = request.arguments[1].package.as_ref().unwrap();
    assert_eq!(package.version.as_deref(), Some("1.2.0"));
}

#[test]
fn inline_code_matches_the_baseline_backtick_regex() {
    let contents = |text: &str| -> Vec<String> {
        extract_answer(text)
            .blocks
            .into_iter()
            .map(|block| block.content)
            .collect()
    };
    assert_eq!(
        contents("Use ``npm install `x` `` now"),
        vec!["npm install ".to_owned()]
    );
    assert_eq!(
        contents("Use ``npm i a`b`` now"),
        vec!["npm i a".to_owned()]
    );
    assert_eq!(
        contents("Use ```npm install request`` now"),
        vec!["npm install request".to_owned()]
    );
    assert_eq!(
        contents("Use ` npm install ` now"),
        vec![" npm install ".to_owned()]
    );
}

#[test]
fn partial_semver_prereleases_do_not_claim_a_checkable_version() {
    for spec in ["pkg@1.2-beta", "pkg@~1.2-beta", "pkg@>=1.2-beta"] {
        let package = parse_npm_package(spec).unwrap();
        assert_eq!(package.version, None, "{spec}");
    }
    for (spec, version) in [
        ("pkg@1.2.3-beta", "1.2.3-beta"),
        ("pkg@^1.2.3-beta", "1.2.3-beta"),
        ("pkg@1.2.x-beta", "1.2.0"),
        ("pkg@1.x.x-beta", "1.0.0"),
    ] {
        let package = parse_npm_package(spec).unwrap();
        assert_eq!(package.version.as_deref(), Some(version), "{spec}");
    }
}

#[test]
fn fix_hint_lines_keep_null_values_like_json_stringify_fields() {
    assert_eq!(
        fix_hint_lines_value(&json!({
            "ruleId": "npm.package.x",
            "suggestedVersion": null,
            "fixCommand": null
        })),
        vec!["   Suggested version: null", "   Run: null"]
    );
    assert!(fix_hint_lines_value(&json!({ "ruleId": "npm.package.x" })).is_empty());
}

#[test]
fn instruction_audit_cli_reports_node_parse_args_errors() {
    let missing = run_instruction_audit(&["--format".to_owned()]).unwrap_err();
    assert_eq!(missing.name, "TypeError");
    assert_eq!(
        missing.code.as_deref(),
        Some("ERR_PARSE_ARGS_INVALID_OPTION_VALUE")
    );
    assert_eq!(
        missing.message,
        "Option '--format <value>' argument missing"
    );
    for (argument, name) in [
        ("--bogus", "--bogus"),
        ("--bogus=x", "--bogus"),
        ("-xyz", "-x"),
        ("-x=y", "-x"),
        ("--=x", "--=x"),
    ] {
        let unknown = run_instruction_audit(&[argument.to_owned()]).unwrap_err();
        assert_eq!(
            unknown.code.as_deref(),
            Some("ERR_PARSE_ARGS_UNKNOWN_OPTION")
        );
        assert!(
            unknown
                .message
                .starts_with(&format!("Unknown option '{name}'.")),
            "{}",
            unknown.message
        );
    }
}
