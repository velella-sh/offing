//! Port of `src/agent-drivers/usage.ts`.

use serde_json::{Map, Value};

use crate::port::agent_drivers::contract::UNKNOWN_USAGE;
use crate::port::agent_drivers::result::{number_or_null, record};
use crate::port::required::CoreResult;

struct Metrics {
    usage: Value,
    turns: Value,
}

fn metric_value(value: Option<&Value>, integer: bool) -> Value {
    match value.and_then(|value| number_or_null(value, integer)) {
        Some(number) => velella_ebb::validate::js::number(number),
        None => Value::Null,
    }
}

fn unknown_usage() -> Value {
    Value::Object(Map::from_iter(
        UNKNOWN_USAGE
            .iter()
            .map(|(key, value)| ((*key).to_owned(), value.clone())),
    ))
}

fn parse(line: &str) -> Option<Map<String, Value>> {
    let parsed: Value = serde_json::from_str(line).ok()?;
    record(&parsed).cloned()
}

fn anthropic(summary: &Map<String, Value>) -> Metrics {
    let usage = summary.get("usage").and_then(record);
    let input = usage.and_then(|usage| usage.get("input_tokens"));
    let output = usage.and_then(|usage| usage.get("output_tokens"));
    Metrics {
        usage: serde_json::json!({
            "inputTokens": metric_value(input, true),
            "outputTokens": metric_value(output, true),
            "costUsd": metric_value(summary.get("total_cost_usd"), false),
        }),
        turns: metric_value(summary.get("num_turns"), true),
    }
}

fn codex(stdout: &str) -> Metrics {
    for line in stdout.split('\n').rev() {
        let Some(event) = parse(line) else {
            continue;
        };
        if event.get("type").and_then(Value::as_str) != Some("turn.completed") {
            continue;
        }
        let usage = event.get("usage").and_then(record);
        return Metrics {
            usage: serde_json::json!({
                "inputTokens": metric_value(usage.and_then(|usage| usage.get("input_tokens")), true),
                "outputTokens": metric_value(usage.and_then(|usage| usage.get("output_tokens")), true),
                "costUsd": Value::Null,
            }),
            turns: Value::from(1),
        };
    }
    Metrics {
        usage: unknown_usage(),
        turns: Value::Null,
    }
}

fn tokens(models: &[Value], key: &str) -> Value {
    let counts: Vec<Value> = models
        .iter()
        .map(|model| {
            let model = record(model);
            let tokens = model.and_then(|model| model.get("tokens")).and_then(record);
            metric_value(tokens.and_then(|tokens| tokens.get(key)), true)
        })
        .collect();
    if counts.is_empty() || counts.iter().any(Value::is_null) {
        return Value::Null;
    }
    let total: f64 = counts.iter().filter_map(Value::as_f64).sum();
    velella_ebb::validate::js::number(total)
}

/// ```typescript
/// readMetrics(name: string, stdout: string): Metrics
/// ```
pub fn read_metrics(name: &str, stdout: &str) -> CoreResult<Value> {
    if name == "codex" {
        let metrics = codex(stdout);
        return Ok(serde_json::json!({
            "usage": metrics.usage,
            "turns": metrics.turns,
        }));
    }
    let summary = parse(stdout);
    if name == "claude"
        && let Some(summary) = &summary
    {
        let metrics = anthropic(summary);
        return Ok(serde_json::json!({
            "usage": metrics.usage,
            "turns": metrics.turns,
        }));
    }
    if name == "gemini"
        && let Some(summary) = &summary
    {
        let models: Vec<Value> = summary
            .get("stats")
            .and_then(record)
            .and_then(|stats| stats.get("models"))
            .and_then(record)
            .map(|models| models.values().cloned().collect())
            .unwrap_or_default();
        return Ok(serde_json::json!({
            "usage": {
                "inputTokens": tokens(&models, "prompt"),
                "outputTokens": tokens(&models, "candidates"),
                "costUsd": Value::Null,
            },
            "turns": Value::Null,
        }));
    }
    Ok(serde_json::json!({
        "usage": unknown_usage(),
        "turns": Value::Null,
    }))
}
