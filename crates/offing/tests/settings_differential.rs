use offing::differential::{Outcome, replay};
use offing::port::{
    agent_drivers, agent_instructions, agent_pr, autopilot, config, config_action, domain, i18n,
    init_hooks, kube_release, mcp, offing_error, pull_request_limits, why_red,
};
use serde_json::{Map, Number, Value, json};
use sha2::{Digest, Sha256};

const CORE: &str = include_str!("../../../rust/module-cases/settings-core.json");
const MISC: &str = include_str!("../../../rust/module-cases/settings-misc.json");
const MCP: &str = include_str!("../../../rust/module-cases/settings-mcp.json");

fn normal_number(number: Number) -> Value {
    if number.is_f64()
        && let Some(value) = number.as_f64()
        && value.is_finite()
        && value.fract() == 0.0
        && value.abs() <= 9_007_199_254_740_991.0
    {
        return if value < 0.0 {
            Value::from(value as i64)
        } else {
            Value::from(value as u64)
        };
    }
    Value::Number(number)
}

fn normalize(value: Value) -> Value {
    match value {
        Value::Number(number) => normal_number(number),
        Value::Array(items) => Value::Array(items.into_iter().map(normalize).collect()),
        Value::Object(object) => Value::Object(
            object
                .into_iter()
                .map(|(key, value)| (key, normalize(value)))
                .collect(),
        ),
        other => other,
    }
}

fn error_outcome(error: offing::port::offing_error::PortError) -> Outcome {
    Outcome::Error {
        name: error.name,
        message: error.message,
        code: error.code,
    }
}

fn value_outcome(value: Value) -> Outcome {
    Outcome::Value {
        value: normalize(value),
    }
}

fn result_outcome(result: Result<Value, offing::port::offing_error::PortError>) -> Outcome {
    match result {
        Ok(value) => value_outcome(value),
        Err(error) => error_outcome(error),
    }
}

fn js_digest(language: &str) -> Option<Value> {
    let catalog = i18n::catalog_for(language)?;
    let mut entries: Vec<(&String, &String)> = catalog.iter().collect();
    entries.sort_by_key(|(left, _)| *left);
    let canonical = entries
        .iter()
        .map(|(key, value)| format!("{key}\u{0}{value}"))
        .collect::<Vec<_>>()
        .join("\u{2}");
    let digest = Sha256::digest(canonical.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let mut object = Map::new();
    object.insert("count".into(), Value::from(entries.len()));
    object.insert("digest".into(), Value::String(digest));
    Some(Value::Object(object))
}

fn run_config(input: &Value) -> Outcome {
    match input.get("op").and_then(Value::as_str) {
        Some("validateConfig") => {
            let file_path = input.get("filePath").and_then(Value::as_str);
            result_outcome(
                config::validate_config(input.get("raw").unwrap_or(&Value::Null), file_path)
                    .map(normalize),
            )
        }
        Some("validateConfigText") => {
            let text = input.get("text").and_then(Value::as_str).unwrap_or("");
            let file_path = input.get("filePath").and_then(Value::as_str);
            match offing_error::js_json_parse(text) {
                Ok(raw) => match config::validate_config(&raw, file_path) {
                    Ok(value) => value_outcome(Value::String(mcp::limit::serialized_compact_js(
                        &offing_error::JsValue::from_json(&value),
                    ))),
                    Err(error) => error_outcome(error),
                },
                Err(error) => error_outcome(error),
            }
        }
        Some("patternSource") => value_outcome(Value::String(config::pattern_to_regexp_source(
            input.get("pattern").and_then(Value::as_str).unwrap_or(""),
        ))),
        Some("matchesIgnore") => {
            let patterns: Vec<String> = input
                .get("patterns")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .map(|item| item.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default();
            let path = input.get("path").and_then(Value::as_str).unwrap_or("");
            value_outcome(Value::Bool(config::matches_ignore_pattern(&patterns, path)))
        }
        Some("applyIgnore") => {
            let patterns: Vec<String> = input
                .get("patterns")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .map(|item| item.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default();
            let result: Result<offing::types::ScanResult, _> =
                serde_json::from_value(input.get("result").cloned().unwrap_or(Value::Null));
            match result {
                Ok(result) => value_outcome(
                    serde_json::to_value(config::apply_ignore(&result, &patterns)).unwrap(),
                ),
                Err(error) => Outcome::Error {
                    name: "Error".into(),
                    message: error.to_string(),
                    code: None,
                },
            }
        }
        _ => Outcome::Value {
            value: json!("unknown op"),
        },
    }
}

fn run_misc(input: &Value) -> Outcome {
    let op = input.get("op").and_then(Value::as_str).unwrap_or("");
    match op {
        "kube" => {
            let result = kube_release::parse_kube_version(
                input.get("value").and_then(Value::as_str).unwrap_or(""),
            );
            match result {
                Some((major, minor)) => value_outcome(json!([major, minor])),
                None => Outcome::Undefined,
            }
        }
        "riskScore" => {
            let finding = input.get("finding").cloned().unwrap_or(Value::Null);
            let today = input.get("today").and_then(Value::as_str).unwrap_or("");
            let advisories = input.get("advisories").and_then(Value::as_f64);
            match domain::risk_score(&finding, today, advisories) {
                Ok(score) => value_outcome(serde_json::to_value(score).unwrap()),
                Err(error) => error_outcome(error),
            }
        }
        "isPulledIn" => {
            let path = input
                .get("binding")
                .and_then(|binding| binding.get("dependencyPath"))
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .map(|item| item.as_str().unwrap_or("").to_string())
                        .collect::<Vec<_>>()
                });
            value_outcome(Value::Bool(domain::is_pulled_in(path.as_deref())))
        }
        "parseAgentAuthors" => {
            let value = input.get("value").and_then(Value::as_str);
            let authors = agent_pr::parse_agent_authors(value);
            value_outcome(Value::Array(
                authors.into_iter().map(Value::String).collect(),
            ))
        }
        "matchesAgent" => {
            let authors =
                agent_pr::parse_agent_authors(input.get("authors").and_then(Value::as_str));
            let login = input.get("login").and_then(Value::as_str);
            value_outcome(Value::Bool(agent_pr::matches_agent_author(login, &authors)))
        }
        "renderAgentSection" => {
            let findings: Vec<offing::types::Finding> = serde_json::from_value(
                input
                    .get("findings")
                    .cloned()
                    .unwrap_or(Value::Array(vec![])),
            )
            .unwrap();
            let attribution: Option<agent_pr::AgentAttribution> = input
                .get("attribution")
                .cloned()
                .map(|value| serde_json::from_value(value).unwrap());
            let lines = agent_pr::render_agent_section(&findings, attribution.as_ref());
            value_outcome(Value::Array(lines.into_iter().map(Value::String).collect()))
        }
        "agentInstructions" => run_agent_instructions(input),
        "offingError" => run_offing_error(input),
        "errorTables" => run_error_tables(),
        "configAction" => {
            let value = input.get("value");
            let value = match value {
                Some(Value::Object(object))
                    if object.get("__undefined").is_some_and(Value::is_boolean) =>
                {
                    None
                }
                other => other,
            };
            match config_action::parse_action_key(value) {
                Ok(map) => value_outcome(Value::Object(map)),
                Err(message) => Outcome::Error {
                    name: "Error".into(),
                    message,
                    code: None,
                },
            }
        }
        "autopilotConfig" => {
            let value = input.get("value").filter(|value| {
                !value
                    .as_object()
                    .is_some_and(|object| object.get("__undefined").is_some_and(Value::is_boolean))
            });
            result_outcome(autopilot::limits::config::parse_autopilot_config(value))
        }
        "autopilotScope" => run_autopilot_scope(input),
        "secrets" => run_secrets(input),
        "pullWindow" => run_pull_window(input),
        "pullOpening" => run_pull_opening(input),
        "checkedResultText" => {
            let text = input.get("text").and_then(Value::as_str).unwrap_or("");
            match offing_error::js_json_parse(text) {
                Ok(value) => match agent_drivers::result::checked_result(&value) {
                    Ok(value) => value_outcome(Value::String(mcp::limit::serialized_compact_js(
                        &offing_error::JsValue::from_json(&value),
                    ))),
                    Err(error) => error_outcome(error),
                },
                Err(error) => error_outcome(error),
            }
        }
        "parsePullRequests" => {
            let value = input.get("value").cloned().unwrap_or(Value::Null);
            match pull_request_limits::parse_pull_request_limits(&value) {
                Ok(value) => value_outcome(value),
                Err(error) => error_outcome(offing_error::PortError::plain(error.message("x"))),
            }
        }
        "i18n" => run_i18n(input),
        "catalogDigest" => {
            let mut output = Map::new();
            for language in ["zh", "ja", "es", "pt", "fa"] {
                if let Some(value) = js_digest(language) {
                    output.insert(language.into(), value);
                }
            }
            value_outcome(Value::Object(output))
        }
        "whyRed" => run_why_red(input),
        "initHooksPure" => run_init_hooks_pure(input),
        "agentResult" => run_agent_result(input),
        "resolvePointer" => {
            let document = input.get("document").cloned().unwrap_or(Value::Null);
            let pointer = input.get("pointer").and_then(Value::as_str).unwrap_or("");
            let json = input.get("json").and_then(Value::as_bool).unwrap_or(false);
            match mcp::limit::resolve_pointer(&document, pointer) {
                Ok(Some(value)) if json => {
                    value_outcome(Value::String(mcp::limit::serialized_js(&value)))
                }
                Ok(Some(value)) => match value.to_json_value() {
                    Some(value) => value_outcome(value),
                    None => Outcome::Error {
                        name: "AdapterError".into(),
                        message: "use json mode for lone surrogates".into(),
                        code: None,
                    },
                },
                Ok(None) => Outcome::Undefined,
                Err(error) => error_outcome(error),
            }
        }
        "json" => {
            let text = input.get("text").and_then(Value::as_str).unwrap_or("");
            match offing_error::js_json_parse(text) {
                Ok(value) => match input.get("call").and_then(Value::as_str) {
                    Some("typeof") => {
                        let value = offing_error::JsValue::from_json(&value);
                        let kind = match value {
                            offing_error::JsValue::Null
                            | offing_error::JsValue::Array(_)
                            | offing_error::JsValue::Object(_) => "object",
                            offing_error::JsValue::Bool(_) => "boolean",
                            offing_error::JsValue::Number(_) => "number",
                            offing_error::JsValue::String(_) => "string",
                        };
                        value_outcome(Value::String(kind.into()))
                    }
                    Some("serialized") => {
                        value_outcome(Value::String(mcp::limit::serialized_compact_js(
                            &offing_error::JsValue::from_json(&value),
                        )))
                    }
                    _ => Outcome::Value {
                        value: json!("unknown json call"),
                    },
                },
                Err(error) => error_outcome(error),
            }
        }
        _ => Outcome::Value {
            value: json!(format!("unknown misc op {op}")),
        },
    }
}

fn run_agent_instructions(input: &Value) -> Outcome {
    let call = input.get("call").and_then(Value::as_str).unwrap_or("");
    match call {
        "constants" => {
            let mut object = Map::new();
            object.insert(
                "sectionBegin".into(),
                Value::String(agent_instructions::SECTION_BEGIN.into()),
            );
            object.insert(
                "sectionEnd".into(),
                Value::String(agent_instructions::SECTION_END.into()),
            );
            object.insert(
                "agentSection".into(),
                Value::String(agent_instructions::agent_section()),
            );
            value_outcome(Value::Object(object))
        }
        "withAgentSection" => {
            let existing = input.get("existing").and_then(Value::as_str);
            match agent_instructions::with_agent_section(existing) {
                Ok(update) => value_outcome(serde_json::to_value(update).unwrap()),
                Err(error) => error_outcome(error),
            }
        }
        "updateSection" => {
            let existing = input.get("existing").and_then(Value::as_str);
            let block = input.get("block").and_then(Value::as_str).unwrap_or("");
            let begin = input.get("begin").and_then(Value::as_str).unwrap_or("");
            let end = input.get("end").and_then(Value::as_str).unwrap_or("");
            match agent_instructions::update_section(existing, block, begin, end) {
                Ok(update) => value_outcome(serde_json::to_value(update).unwrap()),
                Err(error) => error_outcome(error),
            }
        }
        "renderDiff" => value_outcome(Value::String(agent_instructions::render_diff(
            input.get("file").and_then(Value::as_str).unwrap_or(""),
            input.get("before").and_then(Value::as_str).unwrap_or(""),
            input.get("after").and_then(Value::as_str).unwrap_or(""),
        ))),
        _ => Outcome::Value {
            value: json!("unknown instructions call"),
        },
    }
}

fn run_offing_error(input: &Value) -> Outcome {
    let kind = input.get("kind").and_then(Value::as_str).unwrap_or("");
    let error = match kind {
        "offing" => offing_error::PortError::offing(
            input.get("code").and_then(Value::as_str).unwrap_or(""),
            input
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("boom"),
        ),
        "config" => offing_error::PortError::named(
            "ConfigError",
            "invalid-config",
            input
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("bad"),
        ),
        "ebb" => offing_error::PortError {
            name: "EbbError".into(),
            message: "x".into(),
            code: Some(
                input
                    .get("code")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .into(),
            ),
        },
        "purl" => offing_error::PortError {
            name: "PurlError".into(),
            message: "bad".into(),
            code: Some("invalid-purl".into()),
        },
        "dataPin" => offing_error::PortError {
            name: "DataPinError".into(),
            message: "x".into(),
            code: Some(
                if input
                    .get("malformed")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                {
                    "invalid-data-version"
                } else {
                    "data-unavailable"
                }
                .into(),
            ),
        },
        "plain" => offing_error::PortError::plain("boom"),
        _ => offing_error::PortError::plain("text"),
    };
    value_outcome(serde_json::to_value(offing_error::classify_error(&error)).unwrap())
}

fn run_error_tables() -> Outcome {
    let mut output = Map::new();
    let mut exit_codes = Map::new();
    for (kind, code) in offing_error::EXIT_CODES {
        exit_codes.insert(kind.into(), Value::from(code));
    }
    output.insert("exitCodes".into(), Value::Object(exit_codes));
    let mut error_codes = Map::new();
    for (code, kind) in offing_error::ERROR_CODES {
        error_codes.insert(code.into(), Value::String(kind.into()));
    }
    output.insert("errorCodes".into(), Value::Object(error_codes));
    let mut default_reasons = Map::new();
    for (kind, code) in offing_error::DEFAULT_REASONS {
        default_reasons.insert(kind.into(), Value::String(code.into()));
    }
    output.insert("defaultReasons".into(), Value::Object(default_reasons));
    let kinds = offing_error::ERROR_CODES
        .iter()
        .map(|(code, _)| {
            Value::Array(vec![
                Value::String((*code).into()),
                Value::String(offing_error::failure_class_of(code).unwrap_or("").into()),
            ])
        })
        .collect();
    output.insert("kinds".into(), Value::Array(kinds));
    value_outcome(Value::Object(output))
}

fn run_autopilot_scope(input: &Value) -> Outcome {
    let config_value = input.get("config").cloned().unwrap_or(Value::Null);
    let config = match autopilot::limits::config::parse_autopilot_config(Some(&config_value)) {
        Ok(config) => config,
        Err(error) => return error_outcome(error),
    };
    let packets = input
        .get("packets")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let test_files: Vec<String> = input
        .get("testFiles")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| item.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let scope = autopilot::limits::scope::create_path_scope(&config, &packets, &test_files);
    let paths: Vec<Value> = input
        .get("paths")
        .and_then(Value::as_array)
        .map(|paths| {
            paths
                .iter()
                .map(|path| {
                    let path = path.as_str().unwrap_or("");
                    json!([path, scope.permits(path)])
                })
                .collect()
        })
        .unwrap_or_default();
    let mut output = Map::new();
    output.insert("paths".into(), Value::Array(paths));
    if let Some(patches) = input.get("patches").and_then(Value::as_array) {
        let patches: Vec<offing::types::FilePatch> = patches
            .iter()
            .map(|patch| offing::types::FilePatch {
                path: patch
                    .get("path")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .into(),
                diff: patch
                    .get("diff")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .into(),
                warnings: None,
            })
            .collect();
        let secrets: Vec<String> = input
            .get("secrets")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(|item| item.as_str().unwrap_or("").to_string())
                    .collect()
            })
            .unwrap_or_default();
        let permitted = autopilot::limits::scope::permits_codemod_patches(
            &patches,
            |path| scope.permits(path),
            |text| secrets.iter().any(|secret| secret == text),
        );
        output.insert("patches".into(), Value::Bool(permitted));
    }
    value_outcome(Value::Object(output))
}

fn run_secrets(input: &Value) -> Outcome {
    let call = input.get("call").and_then(Value::as_str).unwrap_or("");
    let values = |key: &str| -> Vec<String> {
        input
            .get(key)
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(|item| item.as_str().unwrap_or("").to_string())
                    .collect()
            })
            .unwrap_or_default()
    };
    if call == "secretRanges" {
        let text = input.get("text").and_then(Value::as_str).unwrap_or("");
        let ranges: Vec<Value> = autopilot::limits::secrets::secret_ranges(text, &values("values"))
            .into_iter()
            .map(|(start, end)| json!([start, end]))
            .collect();
        return value_outcome(Value::Array(ranges));
    }
    if call == "redact" {
        let text = input.get("text").and_then(Value::as_str).unwrap_or("");
        return value_outcome(Value::String(autopilot::limits::secrets::redact(
            text,
            &values("values"),
        )));
    }
    let source = input.get("source").cloned().unwrap_or(Value::Null);
    let driver = input.get("driver").and_then(Value::as_str).unwrap_or("");
    let env = autopilot::limits::secrets::child_environments(&source, driver, &values("secretEnv"));
    let probes: Vec<String> = values("probes");
    let mut output = Map::new();
    output.insert("agent".into(), Value::Object(env.agent.clone()));
    output.insert("tests".into(), Value::Object(env.tests.clone()));
    output.insert(
        "containsSecret".into(),
        Value::Array(
            probes
                .iter()
                .map(|probe| Value::Bool(env.contains_secret(probe)))
                .collect(),
        ),
    );
    output.insert(
        "redact".into(),
        Value::Array(
            probes
                .iter()
                .map(|probe| Value::String(env.redact(probe)))
                .collect(),
        ),
    );
    value_outcome(Value::Object(output))
}

fn now_ms(input: &Value) -> Option<f64> {
    let text = input.get("now").and_then(Value::as_str)?;
    let parsed = chrono::DateTime::parse_from_rfc3339(text).ok()?;
    Some(parsed.timestamp_millis() as f64)
}

fn run_pull_window(input: &Value) -> Outcome {
    let window = input.get("window");
    let Some(now) = now_ms(input) else {
        return Outcome::Undefined;
    };
    match pull_request_limits::window_refusal(window, now) {
        Ok(Some(refusal)) => value_outcome(json!({ "refusal": refusal })),
        Ok(None) => Outcome::Undefined,
        Err(error) => error_outcome(error),
    }
}

fn run_pull_opening(input: &Value) -> Outcome {
    let limits = input.get("limits");
    let repository = input
        .get("repository")
        .and_then(Value::as_str)
        .unwrap_or("");
    let responses = input
        .get("responses")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let Some(now) = now_ms(input) else {
        return Outcome::Undefined;
    };
    let mut requests = Vec::new();
    let result = pull_request_limits::opening_refusal(
        limits,
        repository,
        |path| {
            requests.push(Value::String(path.to_string()));
            responses
                .get(path)
                .cloned()
                .ok_or_else(|| offing_error::PortError::plain(format!("unexpected request {path}")))
        },
        now,
    );
    match result {
        Ok(result) => value_outcome(json!({
            "result": result.map(Value::String).unwrap_or(Value::Null),
            "requests": requests,
        })),
        Err(error) => error_outcome(error),
    }
}

fn run_i18n(input: &Value) -> Outcome {
    let call = input.get("call").and_then(Value::as_str).unwrap_or("");
    let string_array = |key: &str| -> Vec<String> {
        input
            .get(key)
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(|item| item.as_str().unwrap_or("").to_string())
                    .collect()
            })
            .unwrap_or_default()
    };
    match call {
        "t" => {
            i18n::set_language(input.get("lang").and_then(Value::as_str).unwrap_or("en"));
            let message = input.get("message").and_then(Value::as_str).unwrap_or("");
            value_outcome(Value::String(i18n::t(message, input.get("values"))))
        }
        "environmentLanguage" => value_outcome(Value::String(i18n::environment_language(
            input.get("env").unwrap_or(&Value::Null),
        ))),
        "takeLanguageFlag" => {
            let args = string_array("args");
            let limit = input.get("limit").and_then(Value::as_f64).unwrap_or(0.0);
            let result = i18n::take_language_flag(&args, limit);
            let mut object = Map::new();
            object.insert(
                "args".into(),
                Value::Array(result.args.into_iter().map(Value::String).collect()),
            );
            if let Some(flag) = result.flag {
                object.insert("flag".into(), Value::String(flag));
            }
            value_outcome(Value::Object(object))
        }
        "isTranslatable" => value_outcome(Value::Bool(i18n::is_translatable(
            &string_array("args"),
            input.get("known").and_then(Value::as_bool).unwrap_or(false),
        ))),
        "languages" => value_outcome(Value::Array(
            i18n::LANGUAGES
                .iter()
                .map(|language| Value::String((*language).into()))
                .collect(),
        )),
        _ => Outcome::Value {
            value: json!("unknown i18n call"),
        },
    }
}

fn run_why_red(input: &Value) -> Outcome {
    let call = input.get("call").and_then(Value::as_str).unwrap_or("");
    match call {
        "redCauses" => {
            let files: Vec<why_red::EvidenceFile> = input
                .get("files")
                .cloned()
                .map(|value| serde_json::from_value(value).unwrap())
                .unwrap_or_default();
            let findings: Vec<offing::types::Finding> = input
                .get("findings")
                .cloned()
                .map(|value| serde_json::from_value(value).unwrap())
                .unwrap_or_default();
            let causes = why_red::red_causes(&files, &findings);
            value_outcome(serde_json::to_value(causes).unwrap())
        }
        "whyRedText" => {
            let causes: Vec<why_red::RedCause> = input
                .get("causes")
                .cloned()
                .map(|value| serde_json::from_value(value).unwrap())
                .unwrap_or_default();
            value_outcome(Value::String(why_red::why_red_text(&causes)))
        }
        _ => Outcome::Value {
            value: json!("unknown whyRed call"),
        },
    }
}

fn run_init_hooks_pure(input: &Value) -> Outcome {
    let call = input.get("call").and_then(Value::as_str).unwrap_or("");
    if call == "constants" {
        return value_outcome(json!({
            "begin": init_hooks::HOOK_BEGIN,
            "end": init_hooks::HOOK_END,
        }));
    }
    let gate_value = input.get("gate").cloned().unwrap_or(Value::Null);
    let gate: Result<offing::types::Severity, _> = serde_json::from_value(gate_value);
    let gate = match gate {
        Ok(gate) => gate,
        Err(error) => {
            return Outcome::Error {
                name: "Error".into(),
                message: error.to_string(),
                code: None,
            };
        }
    };
    let chain = input.get("chain").and_then(Value::as_bool).unwrap_or(false);
    match call {
        "hookBlock" => value_outcome(Value::String(init_hooks::hook_block(&gate, chain))),
        "withHookBlock" => {
            let existing = input.get("existing").and_then(Value::as_str);
            value_outcome(
                serde_json::to_value(init_hooks::with_hook_block(existing, &gate, chain)).unwrap(),
            )
        }
        _ => Outcome::Value {
            value: json!("unknown hooks call"),
        },
    }
}

fn run_agent_result(input: &Value) -> Outcome {
    let call = input.get("call").and_then(Value::as_str).unwrap_or("");
    match call {
        "record" => match agent_drivers::result::record(input.get("value").unwrap_or(&Value::Null))
        {
            Some(map) => value_outcome(Value::Object(map.clone())),
            None => Outcome::Undefined,
        },
        "numberOrNull" => {
            let integer = input
                .get("integer")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            match agent_drivers::result::number_or_null(
                input.get("value").unwrap_or(&Value::Null),
                integer,
            ) {
                Some(number) => value_outcome(Value::from(number)),
                None => value_outcome(Value::Null),
            }
        }
        "validPaths" => value_outcome(Value::Bool(agent_drivers::result::valid_paths(
            input.get("value").unwrap_or(&Value::Null),
        ))),
        "checkedResult" => result_outcome(agent_drivers::result::checked_result(
            input.get("value").unwrap_or(&Value::Null),
        )),
        _ => Outcome::Value {
            value: json!("unknown result call"),
        },
    }
}

fn run_mcp(input: &Value) -> Outcome {
    match input.get("call").and_then(Value::as_str) {
        Some("estimateTokens") => value_outcome(Value::from(mcp::limit::estimate_tokens(
            input.get("text").and_then(Value::as_str).unwrap_or(""),
        ))),
        Some("serialized") => value_outcome(Value::String(mcp::limit::serialized(
            input.get("value").unwrap_or(&Value::Null),
        ))),
        Some("clipText") => {
            let clipped = mcp::limit::clip_text(
                input.get("text").and_then(Value::as_str).unwrap_or(""),
                input.get("limit").and_then(Value::as_f64).unwrap_or(0.0),
            );
            value_outcome(Value::String(
                clipped
                    .to_rust_string()
                    .unwrap_or_else(|| String::from_utf16_lossy(clipped.units())),
            ))
        }
        Some("clipTextJson") => {
            let clipped = mcp::limit::clip_text(
                input.get("text").and_then(Value::as_str).unwrap_or(""),
                input.get("limit").and_then(Value::as_f64).unwrap_or(0.0),
            );
            value_outcome(Value::String(mcp::limit::serialized_js(
                &offing_error::JsValue::String(clipped),
            )))
        }
        Some("limitToolAnswer") | Some("limitToolAnswerJson") => {
            let json_mode =
                input.get("call").and_then(Value::as_str) == Some("limitToolAnswerJson");
            let Some(answer) = input.get("answer").cloned() else {
                return Outcome::Value {
                    value: json!("missing answer"),
                };
            };
            let answer = offing_error::JsValue::from_json(&answer);
            let mut answer = match answer {
                offing_error::JsValue::Object(map) => map,
                _ => {
                    return Outcome::Value {
                        value: json!("answer not object"),
                    };
                }
            };
            match mcp::limit::limit_tool_answer(
                &mut answer,
                input.get("schema").unwrap_or(&Value::Null),
                input.get("hint").and_then(Value::as_str).unwrap_or(""),
            ) {
                Ok(()) => {
                    let value = offing_error::JsValue::Object(answer);
                    if json_mode {
                        value_outcome(Value::String(mcp::limit::serialized_js(&value)))
                    } else {
                        match value.to_json_value() {
                            Some(value) => value_outcome(value),
                            None => Outcome::Error {
                                name: "AdapterError".into(),
                                message: "use limitToolAnswerJson for lone surrogates".into(),
                                code: None,
                            },
                        }
                    }
                }
                Err(error) => error_outcome(error),
            }
        }
        Some("constants") => value_outcome(json!({
            "max": mcp::limit::MAX_TOOL_TOKENS,
            "marker": mcp::limit::TRUNCATION_MARKER,
        })),
        _ => Outcome::Value {
            value: json!("unknown mcp call"),
        },
    }
}

fn settings_adapter(input: &Value) -> Result<Outcome, String> {
    let op = input.get("op").and_then(Value::as_str).unwrap_or("");
    let outcome = match op {
        "validateConfig" | "validateConfigText" | "patternSource" | "matchesIgnore"
        | "applyIgnore" => run_config(input),
        "kube" | "riskScore" | "isPulledIn" | "parseAgentAuthors" | "matchesAgent"
        | "renderAgentSection" | "agentInstructions" | "offingError" | "errorTables"
        | "configAction" | "autopilotConfig" | "autopilotScope" | "secrets" | "pullWindow"
        | "pullOpening" | "parsePullRequests" | "i18n" | "catalogDigest" | "whyRed"
        | "initHooksPure" | "agentResult" | "checkedResultText" | "resolvePointer" | "json" => {
            run_misc(input)
        }
        "mcp" => run_mcp(input),
        _ => return Err(format!("unexpected settings adapter op {op:?}")),
    };
    Ok(outcome)
}

#[test]
fn replays_settings_core_recording() {
    replay(CORE, settings_adapter).unwrap();
}

#[test]
fn replays_settings_misc_recording() {
    replay(MISC, settings_adapter).unwrap();
}

#[test]
fn replays_settings_mcp_recording() {
    replay(MCP, settings_adapter).unwrap();
}
