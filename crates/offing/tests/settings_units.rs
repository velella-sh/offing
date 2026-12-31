use offing::port::autopilot::limits::{config, secrets};
use offing::port::offing_error::{PortError, classify_error, failure_class_of};
use offing::port::{i18n, mcp, pull_request_limits};
use serde_json::{Map, Value, json};

fn answer(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => panic!("answer must be an object"),
    }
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
    mcp::limit::limit_tool_answer(&mut cut, &schema, "Run the CLI for the complete answer.");
    assert_eq!(mcp::limit::serialized(&Value::Object(cut.clone())), before);
    assert!(!cut.contains_key("more"));

    let mut cut = answer(json!({
        "status": "affected",
        "findings": many_findings(300),
        "sources": ["https://example.com/a"]
    }));
    mcp::limit::limit_tool_answer(&mut cut, &schema, "Run the CLI for the complete answer.");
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
    mcp::limit::limit_tool_answer(&mut cut, &schema, "Run the CLI for the complete answer.");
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
    mcp::limit::limit_tool_answer(&mut cut, &schema, "Run the CLI for the complete answer.");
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
    mcp::limit::limit_tool_answer(&mut cut, &schema, "Run the CLI for the complete answer.");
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
    mcp::limit::limit_tool_answer(&mut cut, &schema, "Run the CLI for the complete answer.");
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
    mcp::limit::limit_tool_answer(&mut cut, &schema, "Run the CLI for the complete answer.");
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
    mcp::limit::limit_tool_answer(&mut first, &schema, "Run the CLI for the complete answer.");
    mcp::limit::limit_tool_answer(&mut second, &schema, "Run the CLI for the complete answer.");
    assert_eq!(first, second);

    assert_eq!(mcp::limit::clip_text("short", 10.0), "short");
    let once = mcp::limit::clip_text("first line\nsecond line\nthird line", 30.0);
    assert_eq!(
        once,
        format!("first line\nsecond line{}", mcp::limit::TRUNCATION_MARKER)
    );
    assert_eq!(mcp::limit::clip_text(&once, 30.0), once);
    assert_eq!(
        mcp::limit::clip_text(&once, 18.0),
        format!("first line{}", mcp::limit::TRUNCATION_MARKER)
    );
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
        pull_request_limits::window_refusal(Some(&window), inside),
        None
    );
    let outside = chrono::DateTime::parse_from_rfc3339("2026-07-06T15:00:00Z")
        .unwrap()
        .timestamp_millis() as f64;
    assert_eq!(
        pull_request_limits::window_refusal(Some(&window), outside),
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
        pull_request_limits::window_refusal(Some(&fixed), fixed_inside),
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
