use offing::port::autopilot::limits::{config, secrets};
use offing::port::offing_error::{JsObject, JsValue, PortError, classify_error, failure_class_of};
use offing::port::{
    config as root_config, config_action, i18n, mcp, offing_error, pull_request_limits, why_red,
};
use serde_json::{Map, Value, json};

fn answer(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => panic!("answer must be an object"),
    }
}

fn answer_js(value: Value) -> JsObject {
    match JsValue::from_json(&value) {
        JsValue::Object(map) => map,
        _ => panic!("answer must be an object"),
    }
}

fn js_object_to_value(answer: &JsObject) -> Map<String, Value> {
    match JsValue::Object(answer.clone()).to_json_value() {
        Some(Value::Object(map)) => map,
        _ => panic!("answer must be a JSON object"),
    }
}

fn limit_value(answer: &mut Map<String, Value>, schema: &Value, hint: &str) {
    let mut js = answer_js(Value::Object(answer.clone()));
    mcp::limit::limit_tool_answer(&mut js, schema, hint).unwrap();
    *answer = js_object_to_value(&js);
}

fn answer_schema() -> Value {
    let text = json!({ "type": "string" });
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "status": text.clone(),
            "replacement": text.clone(),
            "note": text.clone(),
            "detail": text.clone(),
            "findings": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {
                        "id": text.clone(),
                        "severity": { "enum": ["info", "low", "medium", "high", "critical"] },
                        "steps": { "type": "array", "items": text.clone() },
                        "usages": { "type": "array", "items": text.clone() }
                    }
                }
            },
            "sources": { "type": "array", "minItems": 1, "items": text.clone() },
            "constraints": { "type": "array", "minItems": 8, "items": text.clone() },
            "files": { "type": "array", "items": text.clone() },
            "more": { "type": "object" }
        }
    })
}

fn finding(id: &str, severity: &str, steps: usize) -> Value {
    json!({
        "id": id,
        "severity": severity,
        "steps": (0..steps).map(|index| format!("step {index} of {id}: rewrite the call and its tests")).collect::<Vec<_>>()
    })
}

fn many_findings(count: usize) -> Vec<Value> {
    (0..count)
        .map(|index| finding(&format!("rule.{index:04}:src/file{index}.ts"), "high", 3))
        .collect()
}

fn omitted(cut: &Map<String, Value>, path: &str) -> Option<Value> {
    cut.get("more")?
        .get("omitted")?
        .as_array()?
        .iter()
        .find(|entry| entry.get("path").and_then(Value::as_str) == Some(path))
        .cloned()
}

#[test]
fn mcp_limit_leaves_a_small_answer_unchanged_and_cuts_a_large_one() {
    let schema = answer_schema();
    let small = answer(json!({
        "status": "affected",
        "findings": many_findings(2),
        "sources": ["https://example.com/a"]
    }));
    let before = mcp::limit::serialized(&Value::Object(small.clone()));
    let mut cut = small;
    limit_value(&mut cut, &schema, "Run the CLI for the complete answer.");
    assert_eq!(mcp::limit::serialized(&Value::Object(cut.clone())), before);
    assert!(!cut.contains_key("more"));

    let mut cut = answer(json!({
        "status": "affected",
        "findings": many_findings(300),
        "sources": ["https://example.com/a"]
    }));
    limit_value(&mut cut, &schema, "Run the CLI for the complete answer.");
    let more = cut.get("more").unwrap();
    assert_eq!(more.get("truncated"), Some(&Value::Bool(true)));
    assert_eq!(
        more.get("hint").and_then(Value::as_str),
        Some("Run the CLI for the complete answer.")
    );
    let estimated = more.get("estimatedTokens").and_then(Value::as_f64).unwrap();
    assert_eq!(
        estimated,
        mcp::limit::estimate_tokens(&mcp::limit::serialized(&Value::Object(cut.clone())))
    );
    let kept = cut.get("findings").and_then(Value::as_array).unwrap();
    assert!(kept.len() > 5 && kept.len() < 300);
    assert_eq!(
        omitted(&cut, "findings"),
        Some(json!({ "path": "findings", "shown": kept.len(), "total": 300 }))
    );
    let steps_shown: usize = kept
        .iter()
        .map(|item| {
            item.get("steps")
                .and_then(Value::as_array)
                .map_or(0, Vec::len)
        })
        .sum();
    assert_eq!(
        omitted(&cut, "findings[].steps"),
        Some(json!({ "path": "findings[].steps", "shown": steps_shown, "total": 900 }))
    );
    let omitted_paths: Vec<&str> = more
        .get("omitted")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .filter_map(|entry| entry.get("path").and_then(Value::as_str))
        .collect();
    assert_eq!(omitted_paths, vec!["findings", "findings[].steps"]);
    assert!(more.get("clipped").is_none());
}

#[test]
fn mcp_limit_keeps_most_severe_elements_in_original_order() {
    let schema = answer_schema();
    let order = ["low", "critical", "info", "high", "medium", "info", "high"];
    let findings: Vec<Value> = order
        .iter()
        .enumerate()
        .map(|(index, severity)| finding(&format!("rule.{index}"), severity, 20))
        .collect();
    let mut cut = answer(json!({
        "status": "affected",
        "findings": findings,
        "sources": ["https://example.com/a"]
    }));
    limit_value(&mut cut, &schema, "Run the CLI for the complete answer.");
    let kept = cut.get("findings").and_then(Value::as_array).unwrap();
    assert!(kept.len() >= 2 && kept.len() < order.len());
    let rank = |severity: &str| match severity {
        "info" => 0,
        "low" => 1,
        "medium" => 2,
        "high" => 3,
        "critical" => 4,
        _ => -1,
    };
    let mut ranked: Vec<(usize, &str)> = order.iter().copied().enumerate().collect();
    ranked.sort_by_key(|(index, severity)| (std::cmp::Reverse(rank(severity)), *index));
    let mut expected: Vec<usize> = ranked
        .into_iter()
        .take(kept.len())
        .map(|(index, _)| index)
        .collect();
    expected.sort_unstable();
    let kept_ids: Vec<String> = kept
        .iter()
        .map(|item| item.get("id").and_then(Value::as_str).unwrap().to_string())
        .collect();
    assert_eq!(
        kept_ids,
        expected
            .iter()
            .map(|index| format!("rule.{index}"))
            .collect::<Vec<_>>()
    );
    assert!(
        kept.iter()
            .all(|item| item.get("steps").and_then(Value::as_array).unwrap().len() == 20)
    );
    assert_eq!(
        omitted(&cut, "findings[].steps"),
        Some(json!({
            "path": "findings[].steps",
            "shown": 20 * kept.len(),
            "total": 140
        }))
    );
}

#[test]
fn mcp_limit_shows_the_first_element_cut_and_protects_fixed_fields() {
    let schema = answer_schema();
    let mut findings = vec![finding("rule.huge", "critical", 500)];
    findings.extend(many_findings(3));
    let mut cut = answer(json!({
        "status": "affected",
        "findings": findings,
        "sources": ["https://example.com/a"]
    }));
    limit_value(&mut cut, &schema, "Run the CLI for the complete answer.");
    let kept = cut.get("findings").and_then(Value::as_array).unwrap();
    assert_eq!(kept[0].get("id").and_then(Value::as_str), Some("rule.huge"));
    let first_steps = kept[0]
        .get("steps")
        .and_then(Value::as_array)
        .unwrap()
        .len();
    assert!(first_steps > 0 && first_steps < 500);
    assert!(
        kept[1..]
            .iter()
            .all(|item| item.get("steps").and_then(Value::as_array).unwrap().len() == 3)
    );
    assert!(omitted(&cut, "findings").is_none());
    assert_eq!(
        omitted(&cut, "findings[].steps"),
        Some(json!({
            "path": "findings[].steps",
            "shown": first_steps + 9,
            "total": 509
        }))
    );
    assert!(omitted(&cut, "findings[].usages").is_none());

    let note = (0..300)
        .map(|index| format!("Line {index} of the note is long enough to use the budget."))
        .collect::<Vec<_>>()
        .join("\n");
    let mut cut = answer(json!({
        "status": "version-dependent",
        "replacement": "Use the maintained client instead.",
        "note": note,
        "findings": [],
        "sources": ["https://example.com/a"]
    }));
    limit_value(&mut cut, &schema, "Run the CLI for the complete answer.");
    assert_eq!(
        cut.get("status").and_then(Value::as_str),
        Some("version-dependent")
    );
    assert_eq!(
        cut.get("replacement").and_then(Value::as_str),
        Some("Use the maintained client instead.")
    );
    assert_eq!(
        cut.get("more")
            .and_then(|more| more.get("clipped"))
            .cloned(),
        Some(json!(["note"]))
    );
    let note_text = cut.get("note").and_then(Value::as_str).unwrap();
    assert!(note_text.ends_with(&format!("use the budget.{}", mcp::limit::TRUNCATION_MARKER)));

    let replacement = "x".repeat(12_000);
    let mut cut = answer(json!({
        "status": "affected",
        "replacement": replacement,
        "findings": [],
        "sources": ["a"]
    }));
    limit_value(&mut cut, &schema, "Run the CLI for the complete answer.");
    assert_eq!(
        cut.get("replacement").and_then(Value::as_str).map(str::len),
        Some(12_000)
    );
    let estimated = cut
        .get("more")
        .and_then(|more| more.get("estimatedTokens"))
        .and_then(Value::as_f64)
        .unwrap();
    assert!(estimated > mcp::limit::MAX_TOOL_TOKENS);
    assert_eq!(
        estimated,
        mcp::limit::estimate_tokens(&mcp::limit::serialized(&Value::Object(cut.clone())))
    );
}

#[test]
fn mcp_limit_restores_short_lists_and_is_deterministic() {
    let schema = answer_schema();
    let constraints: Vec<String> = (0..8).map(|index| format!("constraint {index}")).collect();
    let mut cut = answer(json!({
        "status": "affected",
        "findings": many_findings(120),
        "sources": (0..150).map(|index| format!("https://example.com/source-{index}")).collect::<Vec<_>>(),
        "constraints": constraints
    }));
    limit_value(&mut cut, &schema, "Run the CLI for the complete answer.");
    assert_eq!(
        cut.get("constraints").cloned(),
        Some(json!(
            (0..8)
                .map(|index| format!("constraint {index}"))
                .collect::<Vec<_>>()
        ))
    );
    assert!(omitted(&cut, "constraints").is_none());
    assert!(
        cut.get("sources")
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
            >= 1
    );

    let original = answer(json!({
        "status": "affected",
        "findings": many_findings(100),
        "sources": ["a"]
    }));
    let mut first = original.clone();
    let mut second = original;
    limit_value(&mut first, &schema, "Run the CLI for the complete answer.");
    limit_value(&mut second, &schema, "Run the CLI for the complete answer.");
    assert_eq!(first, second);

    assert_eq!(mcp::limit::clip_text("short", 10.0), "short");
    let once = mcp::limit::clip_text("first line\nsecond line\nthird line", 30.0);
    assert_eq!(
        once,
        format!("first line\nsecond line{}", mcp::limit::TRUNCATION_MARKER)
    );
    assert_eq!(mcp::limit::clip_js_string(&once, 30.0), once);
    assert_eq!(
        mcp::limit::clip_js_string(&once, 18.0),
        format!("first line{}", mcp::limit::TRUNCATION_MARKER)
    );
}

#[test]
fn mcp_limit_uses_the_injected_output_schema_boundary() {
    struct CountingBoundary<'a> {
        calls: &'a std::cell::RefCell<Vec<String>>,
        fail: bool,
    }
    impl mcp::limit::OutputSchemaBoundary for CountingBoundary<'_> {
        fn resolve_pointer(
            &self,
            document: &Value,
            pointer: &str,
        ) -> Result<Option<Value>, PortError> {
            self.calls.borrow_mut().push(pointer.to_string());
            if self.fail {
                return Err(PortError {
                    name: "URIError".into(),
                    message: "URI malformed".into(),
                    code: None,
                });
            }
            Ok(mcp::limit::resolve_pointer(document, pointer)?
                .and_then(|value| value.to_json_value()))
        }
    }
    let calls = std::cell::RefCell::new(Vec::new());
    let schema = json!({
        "type": "object",
        "properties": {
            "findings": { "$ref": "#/$defs/findings" },
            "sources": { "type": "array", "items": { "type": "string" } }
        },
        "$defs": {
            "findings": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "id": { "type": "string" },
                        "severity": { "enum": ["info", "low", "medium", "high", "critical"] },
                        "steps": { "type": "array", "items": { "type": "string" } }
                    }
                }
            }
        }
    });
    let mut cut = answer_js(json!({
        "status": "affected",
        "findings": many_findings(300),
        "sources": ["a"]
    }));
    mcp::limit::limit_tool_answer_with_boundary(
        &CountingBoundary {
            calls: &calls,
            fail: false,
        },
        &mut cut,
        &schema,
        "hint",
    )
    .unwrap();
    let cut = js_object_to_value(&cut);
    assert!(
        calls
            .borrow()
            .iter()
            .any(|pointer| pointer == "/$defs/findings")
    );
    assert!(cut.get("more").is_some());

    let mut untouched = answer_js(json!({
        "status": "affected",
        "findings": many_findings(300),
        "sources": ["a"]
    }));
    let before = untouched.clone();
    let error = mcp::limit::limit_tool_answer_with_boundary(
        &CountingBoundary {
            calls: &calls,
            fail: true,
        },
        &mut untouched,
        &schema,
        "hint",
    )
    .unwrap_err();
    assert_eq!(error.name, "URIError");
    assert_eq!(untouched, before);
}

#[test]
fn secrets_redact_synthetic_values_and_private_keys() {
    let env = secrets::child_environments(
        &json!({ "SECRET_A": "abc", "SECRET_B": "bcdef" }),
        "codex",
        &["SECRET_A".into(), "SECRET_B".into()],
    );
    assert_eq!(
        env.redact("prefix abcdef suffix"),
        "prefix [REDACTED] suffix"
    );
    assert!(env.contains_secret("prefix bcdef suffix"));
    assert!(!env.contains_secret("ordinary output"));

    let synthetic = format!("ghp_{}", "x".repeat(36));
    let private_key =
        "-----BEGIN OPENSSH PRIVATE KEY-----\ntest\n-----END OPENSSH PRIVATE KEY-----";
    let env = secrets::child_environments(
        &json!({ "MARKED": "value-from-parent-env" }),
        "replay",
        &["MARKED".into()],
    );
    let report = format!("value-from-parent-env {synthetic} {private_key} normal");
    assert!(env.contains_secret(&report));
    assert_eq!(
        env.redact(&report),
        "[REDACTED] [REDACTED] [REDACTED] normal"
    );

    let text = format!("😀 {synthetic} tail");
    let ranges = secrets::secret_ranges(&text, &[]);
    assert_eq!(ranges, vec![(3.0, 43.0)]);
    assert_eq!(
        secrets::redact("one secret two secret", &["secret".into()]),
        "one [REDACTED] two [REDACTED]"
    );

    assert!(config::is_autopilot_path(
        "project with spaces/tests.good.js"
    ));
    for invalid in [
        "../unsafe",
        "a/./b",
        "/absolute",
        "c:/x",
        "a\\b",
        "a//b",
        " ",
        "a\nb",
    ] {
        assert!(!config::is_autopilot_path(invalid), "{invalid}");
    }
}

#[test]
fn review_regressions_match_the_recorded_baseline() {
    // Secrets next to non-ASCII letters still match ASCII JavaScript word boundaries.
    let env = secrets::child_environments(&json!({}), "replay", &[]);
    let token = "AKIAIOSFODNN7EXAMPLE";
    for text in [
        format!("é{token}"),
        format!("{token}é"),
        format!("éghp_{}", "x".repeat(36)),
        format!("éAIza{}", "a".repeat(35)),
        format!("éxoxb-{}", "a".repeat(12)),
    ] {
        assert!(env.contains_secret(&text), "{text}");
        assert!(env.redact(&text).contains("[REDACTED]"), "{text}");
    }
    assert_eq!(env.redact(&format!("é{token}")), "é[REDACTED]");

    // Action list settings accept one non-blank string as the baseline does.
    let parsed = config_action::parse_action_key(Some(&json!({
        "fix-pr-labels": "bug",
        "agent-authors": "bot,human"
    })))
    .unwrap();
    assert_eq!(
        serde_json::Value::Object(parsed),
        json!({ "action": { "fix-pr-labels": "bug", "agent-authors": "bot,human" } })
    );

    // Autopilot's absent value defaults; explicit null is still invalid.
    let default = config::parse_autopilot_config(None).unwrap();
    assert_eq!(
        default.get("driver").and_then(Value::as_str),
        Some("replay")
    );
    let null = config::parse_autopilot_config(Some(&Value::Null)).unwrap_err();
    assert!(null.message.contains("Invalid autopilot configuration"));

    // JS whitespace includes U+FEFF.
    for raw in [
        json!({ "ignore": "\u{FEFF}" }),
        json!({ "dataVersion": "\u{FEFF}" }),
        json!({ "selfHostedLabels": ["\u{FEFF}"] }),
        json!({ "ignore": ["\u{FEFF}"] }),
    ] {
        let error = root_config::validate_config(&raw, None).unwrap_err();
        assert_eq!(error.name, "ConfigError");
    }
    assert!(!config::is_autopilot_path("\u{FEFF}"));
    assert!(config::is_autopilot_path("a\u{FEFF}"));

    // Ignore patterns match JavaScript UTF-16 units and dot line terminators.
    assert!(!root_config::matches_ignore_pattern(
        &["a?b".into()],
        "a😀b"
    ));
    assert!(root_config::matches_ignore_pattern(
        &["a??b".into()],
        "a😀b"
    ));
    assert!(root_config::matches_ignore_pattern(&["a?b".into()], "a\nb"));
    assert!(root_config::matches_ignore_pattern(&["a*b".into()], "a\nb"));
    assert!(root_config::matches_ignore_pattern(&["*".into()], "a\nb"));
    assert!(!root_config::matches_ignore_pattern(&["**".into()], "a\nb"));
    assert_eq!(
        root_config::pattern_to_regexp_source("\n"),
        "^(?:.*\\/)?\\n(?:\\/.*)?$"
    );
    assert_eq!(
        root_config::pattern_to_regexp_source("\r"),
        "^(?:.*\\/)?\\r(?:\\/.*)?$"
    );
    assert_eq!(
        root_config::pattern_to_regexp_source("\u{2028}"),
        "^(?:.*\\/)?\\u2028(?:\\/.*)?$"
    );
    assert_eq!(
        root_config::pattern_to_regexp_source("\u{2029}"),
        "^(?:.*\\/)?\\u2029(?:\\/.*)?$"
    );
    assert!(
        !root_config::pattern_to_reg_exp("a?b")
            .unwrap()
            .is_match("a😀b")
    );
    assert!(
        !root_config::pattern_to_reg_exp("**")
            .unwrap()
            .is_match("a\rb")
    );
    assert!(
        !root_config::pattern_to_reg_exp("**")
            .unwrap()
            .is_match("a\u{2028}b")
    );

    // JavaScript number text and MCP serialization.
    assert_eq!(mcp::limit::serialized(&json!(0.000001)), "0.000001");
    assert_eq!(
        mcp::limit::serialized(&json!(9007199254740993u64)),
        "9007199254740992"
    );
    assert_eq!(
        mcp::limit::serialized(&json!(165608339453512.62f64)),
        "165608339453512.62"
    );
    assert_eq!(
        mcp::limit::serialized(&json!(-34042031100719.062f64)),
        "-34042031100719.062"
    );
    assert_eq!(
        mcp::limit::serialized(&json!(1951282996848240.2f64)),
        "1951282996848240.2"
    );
    assert_eq!(mcp::limit::serialized(&json!("\u{E000}")), "\"\u{E000}\"");
    assert_eq!(
        mcp::limit::serialized(&offing_error::js_json_parse("1e400").unwrap()),
        "null"
    );
    assert_eq!(mcp::limit::estimate_tokens("0.000001"), 3.0);
    assert_eq!(
        i18n::t("n={n}", Some(&json!({ "n": 0.000001 }))),
        "n=0.000001"
    );
    for (limit, expected) in [(-2.0, "hel"), (-0.5, ""), (-3.0, "h"), (-2.5, "he")] {
        assert_eq!(
            mcp::limit::clip_text("hello", limit),
            format!("{expected}{}", mcp::limit::TRUNCATION_MARKER),
            "limit {limit}"
        );
    }
    assert_eq!(
        mcp::limit::clip_text("hello\u{FEFF}", 5.0),
        format!("hello{}", mcp::limit::TRUNCATION_MARKER)
    );

    // Non-finite JSON numbers stay non-null for agent validation.
    let parsed = offing_error::js_json_parse(
        "{\"schemaVersion\":\"offing.agent-run.v1\",\"status\":\"completed\",\"summary\":\"x\",\"filesTouched\":[\"a\"],\"turns\":1e400,\"usage\":{\"inputTokens\":null,\"outputTokens\":null,\"costUsd\":null},\"driver\":{\"name\":\"x\",\"version\":null}}",
    )
    .unwrap();
    let error = offing::port::agent_drivers::result::checked_result(&parsed).unwrap_err();
    assert_eq!(error.message, "Invalid offing.agent-run.v1 result.");

    // Zone validation matches ICU rather than every system zoneinfo file.
    assert!(!pull_request_limits::known_zone("Factory"));
    assert!(!pull_request_limits::known_zone("posixrules"));
    assert!(pull_request_limits::known_zone("SystemV/EST5"));
    assert!(pull_request_limits::known_zone("Canada/East-Saskatchewan"));
    assert!(pull_request_limits::known_zone("asia/kamchatka"));
    assert!(pull_request_limits::known_zone("ASIA/KAMCHATKA"));
    assert!(pull_request_limits::known_zone("canada/east-saskatchewan"));
    let invalid_window = json!({ "days": [], "timezone": "Mars/Base" });
    let error = pull_request_limits::window_refusal(Some(&invalid_window), 0.0).unwrap_err();
    assert_eq!(error.name, "RangeError");
    assert_eq!(error.message, "Invalid time zone specified: Mars/Base");

    // resolvePointer matches JavaScript arrays, lengths, escapes, and URI errors.
    let document = json!({ "a": [10, 20], "s": "abc", "x": 1 });
    assert_eq!(
        mcp::limit::resolve_pointer(&document, "/a/01").unwrap(),
        None
    );
    assert_eq!(
        mcp::limit::resolve_pointer(&document, "/a/+1").unwrap(),
        None
    );
    assert_eq!(
        mcp::limit::resolve_pointer(&document, "/a/1").unwrap(),
        Some(JsValue::from_json(&json!(20)))
    );
    assert_eq!(
        mcp::limit::resolve_pointer(&document, "/a/length").unwrap(),
        Some(JsValue::from_json(&json!(2)))
    );
    assert_eq!(
        mcp::limit::resolve_pointer(&document, "/s/1").unwrap(),
        Some(JsValue::from_json(&json!("b")))
    );
    let bad = mcp::limit::resolve_pointer(&document, "/x%ZZ").unwrap_err();
    assert_eq!(bad.name, "URIError");
    assert_eq!(bad.message, "URI malformed");
    let bad = mcp::limit::resolve_pointer(&document, "/%aé").unwrap_err();
    assert_eq!(bad.name, "URIError");
    let bad = mcp::limit::resolve_pointer(&document, "/%E0%A4").unwrap_err();
    assert_eq!(bad.name, "URIError");

    // whyRedText falls back when the only declared location string is empty.
    let causes = vec![why_red::RedCause {
        subject: "actions/upload-artifact v3".into(),
        evidence: why_red::RedCauseEvidence {
            file: "run.log".into(),
            position: "line 1".into(),
            text: "x".into(),
        },
        declared_at: vec![String::new()],
    }];
    assert!(
        why_red::why_red_text(&causes)
            .contains("Declared at: no matching finding in this checkout")
    );

    // V8's JSON.parse error messages.
    for (input, expected) in [
        ("", "Unexpected end of JSON input"),
        (
            "{",
            "Expected property name or '}' in JSON at position 1 (line 1 column 2)",
        ),
        (
            "{\"a\":1,}",
            "Expected double-quoted property name in JSON at position 7 (line 1 column 8)",
        ),
        ("[1,]", "Unexpected token ']', \"[1,]\" is not valid JSON"),
        (
            "{\"a\":}",
            "Unexpected token '}', \"{\"a\":}\" is not valid JSON",
        ),
        (
            "{\"a\" 1}",
            "Expected ':' after property name in JSON at position 5 (line 1 column 6)",
        ),
        (
            "{\"a\":1 \"b\":2}",
            "Expected ',' or '}' after property value in JSON at position 7 (line 1 column 8)",
        ),
        (
            "{\"a\":1} extra",
            "Unexpected non-whitespace character after JSON at position 8 (line 1 column 9)",
        ),
        (
            "{\"a\":1}{}",
            "Unexpected non-whitespace character after JSON at position 7 (line 1 column 8)",
        ),
        ("nul", "Unexpected end of JSON input"),
        ("True", "Unexpected token 'T', \"True\" is not valid JSON"),
        (
            "\"abc",
            "Unterminated string in JSON at position 4 (line 1 column 5)",
        ),
        (
            "\"\\q\"",
            "Bad escaped character in JSON at position 2 (line 1 column 3)",
        ),
        (
            "\"\\u12\"",
            "Bad Unicode escape in JSON at position 5 (line 1 column 6)",
        ),
        (
            "\"a\nb\"",
            "Bad control character in string literal in JSON at position 2 (line 1 column 3)",
        ),
        (
            "123abc",
            "Unexpected non-whitespace character after JSON at position 3 (line 1 column 4)",
        ),
        (
            "01",
            "Unexpected number in JSON at position 1 (line 1 column 2)",
        ),
        (
            "1.",
            "Unterminated fractional number in JSON at position 2 (line 1 column 3)",
        ),
        (
            "1e",
            "Exponent part is missing a number in JSON at position 2 (line 1 column 3)",
        ),
        (
            "-",
            "No number after minus sign in JSON at position 1 (line 1 column 2)",
        ),
        ("+1", "Unexpected token '+', \"+1\" is not valid JSON"),
        (".5", "Unexpected token '.', \".5\" is not valid JSON"),
        (
            "[1 2]",
            "Expected ',' or ']' after array element in JSON at position 3 (line 1 column 4)",
        ),
        ("[,]", "Unexpected token ',', \"[,]\" is not valid JSON"),
        (
            "{\"a\":1",
            "Expected ',' or '}' after property value in JSON at position 6 (line 1 column 7)",
        ),
        (
            "[1",
            "Expected ',' or ']' after array element in JSON at position 2 (line 1 column 3)",
        ),
        (
            "{\"a\":1,",
            "Expected double-quoted property name in JSON at position 7 (line 1 column 8)",
        ),
        ("[1,", "Unexpected end of JSON input"),
        ("NaN", "\"NaN\" is not valid JSON"),
        ("Infinity", "\"Infinity\" is not valid JSON"),
        ("undefined", "\"undefined\" is not valid JSON"),
        (
            "tru1",
            "Unexpected number in JSON at position 3 (line 1 column 4)",
        ),
        (
            "tru\"",
            "Unexpected string in JSON at position 3 (line 1 column 4)",
        ),
        (
            "{\"a\":1}\r\nx",
            "Unexpected non-whitespace character after JSON at position 9 (line 2 column 1)",
        ),
        (
            "[1,2,3,4,5,6,7,8,9,10,x]",
            "Unexpected token 'x', ...\",7,8,9,10,x]\" is not valid JSON",
        ),
        (
            "\"\\u12",
            "Bad Unicode escape in JSON at position 5 (line 1 column 6)",
        ),
    ] {
        let error = offing_error::js_json_parse(input).unwrap_err();
        assert_eq!(error.name, "SyntaxError");
        assert_eq!(error.message, expected, "input {input:?}");
    }
    let long = format!("x{}", "a".repeat(100));
    let error = offing_error::js_json_parse(&long).unwrap_err();
    assert_eq!(
        error.message,
        "Unexpected token 'x', \"xaaaaaaaaa\"... is not valid JSON"
    );
    assert_eq!(
        offing_error::js_json_parse("{\"a\":1,\"a\":2,\"b\":3}").unwrap(),
        json!({ "a": 2, "b": 3 })
    );
}

#[test]
fn pull_request_zones_cover_offsets_and_future_tzif_rules() {
    for zone in ["+05:30", "+0530", "+05", "-05", "-05:30", "−05:30"] {
        assert!(pull_request_limits::known_zone(zone), "{zone}");
    }
    for zone in ["+24:00", "+5", "+1€", "Z", "Mars/Base", "Asia/Kamchatka"] {
        assert!(!pull_request_limits::known_zone(zone), "{zone}");
    }
    assert!(
        pull_request_limits::parse_pull_request_limits(&json!({
            "window": { "timezone": "+0530" }
        }))
        .is_ok()
    );
    let cases = [
        ("Europe/Berlin", "2050-07-04T08:00:00Z", "mon", "10:00"),
        ("Europe/Berlin", "2050-01-03T08:00:00Z", "mon", "09:00"),
        ("America/New_York", "2050-07-04T08:00:00Z", "mon", "04:00"),
        ("Australia/Sydney", "2050-01-01T12:00:00Z", "sat", "23:00"),
        ("Pacific/Chatham", "2050-07-03T12:00:00Z", "mon", "00:45"),
        ("Asia/Kolkata", "2050-07-04T08:00:00Z", "mon", "13:30"),
        ("UTC", "2100-01-01T00:00:00Z", "fri", "00:00"),
        ("America/Edmonton", "2050-01-03T08:00:00Z", "mon", "02:00"),
        ("America/Edmonton", "2050-07-04T08:00:00Z", "mon", "02:00"),
        (
            "America/Yellowknife",
            "2050-01-03T08:00:00Z",
            "mon",
            "02:00",
        ),
        ("Canada/Mountain", "2050-07-04T08:00:00Z", "mon", "02:00"),
        ("America/Winnipeg", "2050-07-04T08:00:00Z", "mon", "03:00"),
        (
            "America/Rainy_River",
            "2050-07-04T08:00:00Z",
            "mon",
            "03:00",
        ),
        ("Canada/Central", "2050-07-04T08:00:00Z", "mon", "03:00"),
        ("America/Vancouver", "2026-11-14T12:00:00Z", "sat", "05:00"),
        ("Canada/Pacific", "2026-11-14T12:00:00Z", "sat", "05:00"),
        ("America/Vancouver", "2050-01-03T08:00:00Z", "mon", "01:00"),
        ("Canada/Pacific", "2050-07-04T08:00:00Z", "mon", "01:00"),
        ("Africa/Casablanca", "2050-07-04T08:00:00Z", "mon", "08:00"),
        ("Africa/Casablanca", "2050-05-16T08:00:00Z", "mon", "08:00"),
        ("America/Havana", "2026-12-15T12:00:00Z", "tue", "07:00"),
        ("America/Havana", "2050-01-03T08:00:00Z", "mon", "03:00"),
        ("America/Havana", "2050-07-04T08:00:00Z", "mon", "04:00"),
        ("Cuba", "2027-01-01T12:00:00Z", "fri", "07:00"),
        ("Cuba", "2050-07-04T08:00:00Z", "mon", "04:00"),
        ("America/Bogota", "1992-05-02T05:00:00Z", "sat", "01:00"),
        ("America/Bogota", "2026-11-14T12:00:00Z", "sat", "07:00"),
        ("Asia/Tehran", "1979-05-25T20:30:00Z", "sat", "01:00"),
        ("Iran", "1979-05-25T20:30:00Z", "sat", "01:00"),
        ("Asia/Tehran", "2026-11-14T12:00:00Z", "sat", "15:30"),
        ("SystemV/EST5", "1900-01-15T12:00:00Z", "mon", "07:00"),
        ("SystemV/EST5EDT", "1900-01-15T12:00:00Z", "mon", "07:00"),
        ("SystemV/EST5EDT", "2026-04-15T12:00:00Z", "wed", "07:00"),
        ("SystemV/EST5EDT", "2026-07-15T12:00:00Z", "wed", "08:00"),
        ("SystemV/YST9YDT", "1970-01-01T00:00:00Z", "wed", "15:00"),
        ("SystemV/AST4ADT", "2026-07-15T12:00:00Z", "wed", "09:00"),
        ("SystemV/CST6CDT", "2026-07-15T12:00:00Z", "wed", "07:00"),
        ("SystemV/MST7MDT", "2026-07-15T12:00:00Z", "wed", "06:00"),
        ("SystemV/PST8PDT", "2026-07-15T12:00:00Z", "wed", "05:00"),
        ("SystemV/EST5", "2050-07-04T08:00:00Z", "mon", "03:00"),
        ("SystemV/EST5EDT", "1974-01-07T12:00:00Z", "mon", "08:00"),
        ("SystemV/EST5EDT", "1974-11-20T12:00:00Z", "wed", "08:00"),
        ("SystemV/EST5EDT", "1974-11-25T12:00:00Z", "mon", "07:00"),
        ("SystemV/EST5EDT", "1975-02-24T12:00:00Z", "mon", "08:00"),
    ];
    for (zone, now, day, time) in cases {
        let window = json!({ "days": [], "timezone": zone });
        let ms = chrono::DateTime::parse_from_rfc3339(now)
            .unwrap()
            .timestamp_millis() as f64;
        let refusal = pull_request_limits::window_refusal(Some(&window), ms)
            .unwrap()
            .unwrap();
        assert_eq!(
            refusal,
            format!("it is {day} {time} {zone}, outside pullRequests.window.")
        );
    }
    let berlin = json!({
        "days": ["mon"],
        "start": "09:30",
        "end": "17:00",
        "timezone": "Europe/Berlin"
    });
    let inside = chrono::DateTime::parse_from_rfc3339("2050-07-04T08:00:00Z")
        .unwrap()
        .timestamp_millis() as f64;
    assert_eq!(
        pull_request_limits::window_refusal(Some(&berlin), inside).unwrap(),
        None
    );
}

#[test]
fn pull_request_window_matches_canonical_and_alias_zones_at_the_boundary() {
    let now = chrono::DateTime::parse_from_rfc3339("2026-11-14T12:00:00Z")
        .unwrap()
        .timestamp_millis() as f64;
    for zone in ["America/Vancouver", "Canada/Pacific"] {
        let window = json!({
            "days": ["sat"],
            "start": "04:00",
            "end": "05:00",
            "timezone": zone
        });
        assert_eq!(
            pull_request_limits::window_refusal(Some(&window), now).unwrap(),
            Some(format!(
                "it is sat 05:00 {zone}, outside pullRequests.window."
            ))
        );
        let open = json!({
            "days": ["sat"],
            "start": "05:00",
            "end": "06:00",
            "timezone": zone
        });
        assert_eq!(
            pull_request_limits::window_refusal(Some(&open), now).unwrap(),
            None
        );
    }
}

#[test]
fn pull_request_windows_follow_timezone_and_dst() {
    let window = json!({
        "days": ["mon"],
        "start": "09:00",
        "end": "17:00",
        "timezone": "Europe/Berlin"
    });
    // Monday 2026-07-06 in Berlin is UTC+2: 08:00Z is 10:00 and 15:00Z is 17:00.
    let inside = chrono::DateTime::parse_from_rfc3339("2026-07-06T08:00:00Z")
        .unwrap()
        .timestamp_millis() as f64;
    assert_eq!(
        pull_request_limits::window_refusal(Some(&window), inside).unwrap(),
        None
    );
    let outside = chrono::DateTime::parse_from_rfc3339("2026-07-06T15:00:00Z")
        .unwrap()
        .timestamp_millis() as f64;
    assert_eq!(
        pull_request_limits::window_refusal(Some(&window), outside).unwrap(),
        Some("it is mon 17:00 Europe/Berlin, outside pullRequests.window.".into())
    );
    let fixed = json!({
        "days": ["mon"],
        "start": "09:00",
        "end": "17:00",
        "timezone": "+05:30"
    });
    let fixed_inside = chrono::DateTime::parse_from_rfc3339("2026-07-06T04:00:00Z")
        .unwrap()
        .timestamp_millis() as f64;
    assert_eq!(
        pull_request_limits::window_refusal(Some(&fixed), fixed_inside).unwrap(),
        None
    );
    assert!(pull_request_limits::known_zone("Europe/Berlin"));
    assert!(pull_request_limits::known_zone("utc"));
    assert!(pull_request_limits::known_zone("+05:30"));
    assert!(!pull_request_limits::known_zone("Mars/Base"));
    assert!(!pull_request_limits::known_zone("../UTC"));
}

#[test]
fn i18n_catalogs_keep_placeholders_and_fall_back_to_english() {
    let placeholders = |text: &str| {
        let mut found: Vec<String> = regex::Regex::new(r"\{([A-Za-z0-9_]+)\}")
            .unwrap()
            .captures_iter(text)
            .map(|captures| captures.get(0).unwrap().as_str().to_string())
            .collect();
        found.sort();
        found
    };
    for language in ["zh", "ja", "es", "pt", "fa"] {
        let catalog = i18n::catalog_for(language).unwrap();
        assert!(!catalog.is_empty());
        for (message, translation) in catalog {
            assert_eq!(
                placeholders(translation),
                placeholders(message),
                "{language}: {message}"
            );
        }
    }
    i18n::set_language("es");
    assert_ne!(i18n::t("Offing scan", None), "Offing scan");
    assert_eq!(
        i18n::t("Unknown command: {name}", Some(&json!({ "name": "Ana" }))),
        "Comando desconocido: Ana"
    );
    assert_eq!(
        i18n::t(
            "Unknown command: {name} {other}",
            Some(&json!({ "name": "Ana", "other": null }))
        ),
        "Unknown command: Ana {other}"
    );
    i18n::set_language("fr");
    assert_eq!(i18n::t("Offing scan", None), "Offing scan");
    assert_eq!(
        i18n::t("Unknown command: {name}", Some(&json!({ "name": "Ana" }))),
        "Unknown command: Ana"
    );
}

#[test]
fn error_classification_maps_known_and_unknown_errors() {
    let config = PortError::named("ConfigError", "invalid-config", "bad");
    let classified = classify_error(&config);
    assert_eq!(classified.code, "invalid-config");
    assert_eq!(classified.kind, "usage");
    assert_eq!(failure_class_of("invalid-config"), Some("usage"));
    assert_eq!(failure_class_of("missing-code"), None);
    let ebb = PortError {
        name: "EbbError".into(),
        message: "x".into(),
        code: Some("rule-not-found".into()),
    };
    let classified = classify_error(&ebb);
    assert_eq!(classified.code, "data-unavailable");
    assert_eq!(classified.kind, "data");
    let plain = PortError::plain("boom");
    let classified = classify_error(&plain);
    assert_eq!(classified.code, "internal");
    assert_eq!(classified.kind, "internal");
}

#[test]
fn mcp_limit_preserves_lone_surrogates_and_charges_their_json_escape() {
    let clipped = mcp::limit::clip_text("😀x", 1.0);
    assert_eq!(clipped.units()[0], 0xD83D);
    assert_eq!(
        mcp::limit::serialized_js(&JsValue::String(clipped)),
        "\"\\ud83d …[truncated]\""
    );
    let document = JsValue::from_json(&json!({ "s": "😀x" }));
    let high = mcp::limit::resolve_pointer_js(&document, "/s/0")
        .unwrap()
        .unwrap();
    assert_eq!(mcp::limit::serialized_js(&high), "\"\\ud83d\"");
    let low = mcp::limit::resolve_pointer_js(&document, "/s/1")
        .unwrap()
        .unwrap();
    assert_eq!(mcp::limit::serialized_js(&low), "\"\\ude00\"");

    let schema = json!({
        "type": "object",
        "properties": {
            "status": { "type": "string" },
            "replacement": { "type": "string" },
            "note": { "type": "string" },
            "findings": { "type": "array", "items": { "type": "string" } },
            "sources": { "type": "array", "minItems": 1, "items": { "type": "string" } },
            "more": { "type": "object" }
        }
    });
    let note = format!("{}😀{}", "a".repeat(36), "x".repeat(1000));
    let mut answer = answer_js(json!({
        "status": "no-data",
        "replacement": "r".repeat(5700),
        "note": note,
        "sources": ["a"],
        "findings": []
    }));
    mcp::limit::limit_tool_answer(&mut answer, &schema, "Run the CLI for the complete answer.")
        .unwrap();
    let output = mcp::limit::serialized_js(&JsValue::Object(answer));
    assert!(output.contains("\\ud83d"));
    assert!(output.contains("\"estimatedTokens\": 2013"));
    assert_eq!(mcp::limit::estimate_tokens(&output), 2013.0);
    assert!(mcp::limit::estimate_tokens(&output) > mcp::limit::MAX_TOOL_TOKENS);
}

#[test]
fn json_nonfinite_representation_is_unforgeable() {
    let literal = json!({ "\u{0}offing:non-finite": "Infinity" });
    assert_eq!(offing_error::js_non_finite_text(&literal), None);
    assert_eq!(
        mcp::limit::serialized_compact_js(&JsValue::from_json(&literal)),
        "{\"\\u0000offing:non-finite\":\"Infinity\"}"
    );
    let parsed =
        offing_error::js_json_parse("{\"\\u0000offing:non-finite\":\"Infinity\"}").unwrap();
    assert_eq!(offing_error::js_non_finite_text(&parsed), None);
    assert_eq!(
        mcp::limit::serialized_compact_js(&JsValue::from_json(&parsed)),
        "{\"\\u0000offing:non-finite\":\"Infinity\"}"
    );
    let infinity = offing_error::js_json_parse("1e400").unwrap();
    assert_eq!(
        offing_error::js_non_finite_text(&infinity),
        Some("Infinity")
    );
    assert_eq!(mcp::limit::serialized(&infinity), "null");
    assert_eq!(
        mcp::limit::serialized_compact_js(&JsValue::from_json(&infinity)),
        "null"
    );
    let pair = offing_error::js_json_parse("{\"a\":1e400,\"b\":-1e400}").unwrap();
    assert_eq!(offing_error::js_non_finite_text(&pair), None);
    assert_eq!(
        mcp::limit::serialized_compact_js(&JsValue::from_json(&pair)),
        "{\"a\":null,\"b\":null}"
    );
    let values = offing_error::js_json_parse("{\"n\":1e400}").unwrap();
    assert_eq!(i18n::t("n={n}", Some(&values)), "n=Infinity");
}

#[test]
fn mcp_limit_uses_last_duplicate_severity_rank() {
    let schema = json!({
        "type": "object",
        "properties": {
            "status": { "type": "string" },
            "replacement": { "type": "string" },
            "findings": {
                "type": "array",
                "minItems": 1,
                "items": {
                    "type": "object",
                    "properties": {
                        "severity": { "enum": ["low", "high", "low"] }
                    }
                }
            },
            "more": { "type": "object" }
        }
    });
    let mut answer = answer_js(json!({
        "status": "affected",
        "replacement": "r".repeat(6000),
        "findings": [{ "severity": "low" }, { "severity": "high" }]
    }));
    mcp::limit::limit_tool_answer(&mut answer, &schema, "hint").unwrap();
    let value = Value::Object(js_object_to_value(&answer));
    let kept = value["findings"].as_array().unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["severity"], "low");
}

#[test]
fn json_parse_preserves_lone_surrogates_for_serialization() {
    assert_eq!(
        mcp::limit::serialized(&offing_error::js_json_parse("\"\\ud83d\"").unwrap()),
        "\"\\ud83d\""
    );
    assert_eq!(
        mcp::limit::serialized(&offing_error::js_json_parse("\"\\ude00\"").unwrap()),
        "\"\\ude00\""
    );
    assert_eq!(
        mcp::limit::serialized(&offing_error::js_json_parse("\"😀\"").unwrap()),
        "\"😀\""
    );
    let parsed = offing_error::js_json_parse("{\"ignore\":\"\\ud83d\"}").unwrap();
    let validated = root_config::validate_config(&parsed, None).unwrap();
    assert_eq!(
        mcp::limit::serialized(&validated),
        "{\n  \"ignore\": [\n    \"\\ud83d\"\n  ]\n}"
    );
    let invalid = offing_error::js_json_parse("{\"failOn\":{\"toString\":1}}").unwrap();
    let error = root_config::validate_config(&invalid, None).unwrap_err();
    assert_eq!(error.name, "TypeError");
    assert_eq!(error.message, "Cannot convert object to primitive value");
    let document = JsValue::from_json(&json!({}));
    let proto = mcp::limit::resolve_pointer_js(&document, "/__proto__")
        .unwrap()
        .unwrap();
    assert_eq!(mcp::limit::serialized_js(&proto), "{}");
}

#[test]
fn json_lone_surrogates_survive_validation_and_messages() {
    let parsed = offing_error::js_json_parse(
        "{\"autopilot\":{\"allowedPaths\":[\"a\\ud83d\"],\"tests\":[[\"node\",\"a\\ud83d\"]]}}",
    )
    .unwrap();
    let validated = root_config::validate_config(&parsed, None).unwrap();
    let text = mcp::limit::serialized(&validated);
    assert!(text.contains("a\\ud83d"), "{text}");
    assert!(!text.contains('\u{E000}'), "{text}");
    let lone = offing_error::js_json_parse("\"a\\ud83db\"").unwrap();
    let lone_text = lone.as_str().unwrap();
    assert!(root_config::matches_ignore_pattern(
        &["a?b".into()],
        lone_text
    ));
    assert!(!root_config::matches_ignore_pattern(
        &["a?b".into()],
        "a😀b"
    ));
    let result_text = "{\"schemaVersion\":\"offing.agent-run.v1\",\"status\":\"completed\",\"summary\":\"x\",\"filesTouched\":[\"a\\ud83d\"],\"turns\":1,\"usage\":{\"inputTokens\":null,\"outputTokens\":null,\"costUsd\":null},\"driver\":{\"name\":\"x\",\"version\":null}}";
    let result = offing_error::js_json_parse(result_text).unwrap();
    assert!(offing::port::agent_drivers::result::checked_result(&result).is_ok());
    let fail_on = offing_error::js_json_parse("{\"failOn\":\"\\ud83d\"}").unwrap();
    let error = root_config::validate_config(&fail_on, None).unwrap_err();
    assert_eq!(
        error.message,
        "Invalid severity for fail-on in .offing.json: \"\u{FFFD}\" (expected none, info, low, medium, high, critical)."
    );
    assert!(!error.message.contains('\u{E000}'));
    let invalid = "{\"a\":\"\\ud83d\\u\u{0800}\u{0800}\"}";
    let error = offing_error::js_json_parse(invalid).unwrap_err();
    assert_eq!(error.name, "SyntaxError");
    for (document, pointer, expected) in [
        (json!({}), "/__proto__/__proto__", Some("null")),
        (json!({}), "/__proto__/__proto__/__proto__", None),
        (json!({"a": []}), "/a/__proto__/__proto__", Some("{}")),
        (
            json!({"a": []}),
            "/a/__proto__/__proto__/__proto__",
            Some("null"),
        ),
        (
            json!({"a": []}),
            "/a/__proto__/__proto__/__proto__/__proto__",
            None,
        ),
    ] {
        let value = JsValue::from_json(&document);
        let found = mcp::limit::resolve_pointer_js(&value, pointer).unwrap();
        match (expected, found) {
            (Some(expected), Some(value)) => {
                assert_eq!(mcp::limit::serialized_js(&value), expected, "{pointer}");
            }
            (None, None) => {}
            other => panic!("unexpected {pointer}: {other:?}"),
        }
    }
}
