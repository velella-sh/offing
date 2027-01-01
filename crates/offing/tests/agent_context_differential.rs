use offing::differential::{Outcome, replay};
use offing::port::agent_memory::events::{digest, is_agent_event};
use offing::port::answer_check::contracts::{AnswerBlock, answer_source_line};
use offing::port::answer_check::extract::extract_answer;
use offing::port::answer_check::report::{AnswerReport, render_answer_markdown};
use offing::port::answer_check::scan::{AnswerScanners, scan_answer_block};
use offing::port::answer_check::virtual_path::{
    VirtualPath, snippet_stage_path, valid_virtual_path, virtual_path,
};
use offing::port::check_dependency::create_dependency_checker;
use offing::port::cli_args::{cli_option_args, guard_option_count};
use offing::port::fix_hint::{fix_hint, fix_hint_lines_value, package_fix_command};
use offing::port::guard::{
    blocks_install, evaluate_guard_value, parse_guard_args, parse_npm_install,
};
use offing::port::guard_parse::{parse_install, parse_npm_package};
use offing::port::instruction_audit::classify::classify_instruction;
use offing::port::instruction_audit::report::{InstructionReport, render_instruction_audit};
use offing::port::offing_error::{PortError, PortResult};
use offing::port::prompt_segment::parse_prompt_arguments;
use offing::port::session_report::aggregate::{SessionInput, aggregate_session};
use offing::port::session_report::contracts::SessionReport;
use offing::port::session_report::redact::{public_token, session_label};
use offing::port::session_report::render::render_session_report;
use serde::Serialize;
use serde_json::{Value, json};

const CONTEXT: &str = include_str!("../../../rust/module-cases/agent-context.json");

fn normalize(value: Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(items.into_iter().map(normalize).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, item)| (key, normalize(item)))
                .collect(),
        ),
        other => other,
    }
}

fn value_outcome<T: Serialize>(value: T) -> Result<Outcome, String> {
    let value = serde_json::to_value(value).map_err(|error| error.to_string())?;
    Ok(Outcome::Value {
        value: normalize(value),
    })
}

fn error_outcome(error: PortError) -> Outcome {
    Outcome::Error {
        name: error.name,
        message: error.message,
        code: error.code,
    }
}

fn result_outcome<T: Serialize>(result: PortResult<T>) -> Result<Outcome, String> {
    match result {
        Ok(value) => value_outcome(value),
        Err(error) => Ok(error_outcome(error)),
    }
}

fn option_outcome<T: Serialize>(value: Option<T>) -> Result<Outcome, String> {
    match value {
        Some(value) => value_outcome(value),
        None => Ok(Outcome::Undefined),
    }
}

fn normalize_recorded_path(path: &str) -> String {
    let slash = path.replace('\\', "/");
    let bytes = slash.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        slash[2..].to_owned()
    } else {
        slash
    }
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| item.as_str().unwrap_or("").to_owned())
                .collect()
        })
        .unwrap_or_default()
}

fn parse_block(value: &Value) -> Result<AnswerBlock, String> {
    serde_json::from_value(value.clone())
        .map_err(|error| format!("invalid answer block fixture: {error}"))
}

fn context_adapter(input: &Value) -> Result<Outcome, String> {
    let op = input
        .get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| "input `op` must be a string".to_owned())?;
    match op {
        "events.digest" => {
            let parts = strings(input.get("parts"));
            value_outcome(digest(&parts))
        }
        "events.isAgentEvent" => {
            value_outcome(is_agent_event(input.get("value").unwrap_or(&Value::Null)))
        }
        "session.aggregate" => {
            let session = input
                .get("session")
                .and_then(Value::as_object)
                .ok_or_else(|| "missing session input".to_owned())?;
            let session_input = SessionInput {
                project_id: session
                    .get("projectId")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                session_id: session
                    .get("sessionId")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                events: session
                    .get("events")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default(),
                malformed: session
                    .get("malformed")
                    .and_then(Value::as_u64)
                    .map(|value| value as usize),
                suggested_rules: session.get("suggestedRules").and_then(Value::as_array).map(
                    |items| {
                        items
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    },
                ),
            };
            value_outcome(aggregate_session(&session_input))
        }
        "session.render" => {
            let report: SessionReport =
                serde_json::from_value(input.get("report").cloned().unwrap_or(Value::Null))
                    .map_err(|error| format!("invalid session report fixture: {error}"))?;
            let format = input
                .get("format")
                .and_then(Value::as_str)
                .unwrap_or("json");
            value_outcome(render_session_report(&report, format))
        }
        "session.redact" => {
            let value = input.get("value").and_then(Value::as_str).unwrap_or("");
            let output = if input.get("fn").and_then(Value::as_str) == Some("sessionLabel") {
                session_label(value)
            } else {
                public_token(value)
            };
            value_outcome(output)
        }
        "answer.sourceLine" => {
            let block = parse_block(input.get("block").unwrap_or(&Value::Null))?;
            let local = input.get("localLine").and_then(Value::as_i64).unwrap_or(0);
            value_outcome(answer_source_line(&block, local))
        }
        "answer.extract" => {
            let content = input.get("content").and_then(Value::as_str).unwrap_or("");
            value_outcome(extract_answer(content))
        }
        "answer.validPath" => value_outcome(valid_virtual_path(
            input.get("path").and_then(Value::as_str).unwrap_or(""),
        )),
        "answer.virtualPath" => {
            let language = input.get("language").and_then(Value::as_str).unwrap_or("");
            let label = input.get("label").and_then(Value::as_str);
            let content = input.get("content").and_then(Value::as_str).unwrap_or("");
            value_outcome(match virtual_path(language, label, content) {
                VirtualPath::Path(path) => json!({ "path": path }),
                VirtualPath::Reason(reason) => json!({ "reason": reason }),
            })
        }
        "answer.snippetStagePath" => {
            let language = input.get("language").and_then(Value::as_str).unwrap_or("");
            let label = input.get("label").and_then(Value::as_str).unwrap_or("");
            let content = input.get("content").and_then(Value::as_str).unwrap_or("");
            option_outcome(snippet_stage_path(language, label, content))
        }
        "answer.renderMarkdown" => {
            let report: AnswerReport =
                serde_json::from_value(input.get("report").cloned().unwrap_or(Value::Null))
                    .map_err(|error| format!("invalid answer report fixture: {error}"))?;
            value_outcome(render_answer_markdown(&report))
        }
        "answer.scanBlock" => {
            let block = parse_block(input.get("block").unwrap_or(&Value::Null))?;
            let limit = input.get("limit").and_then(Value::as_u64).unwrap_or(0) as usize;
            let snippets = input
                .get("snippets")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let dependencies = input
                .get("dependencies")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let scanners = AnswerScanners::new(
                move |query: &Value| {
                    let path = query.get("path").and_then(Value::as_str).unwrap_or("");
                    let content = query.get("content").and_then(Value::as_str).unwrap_or("");
                    let key = format!("{path}\0{content}");
                    let result = snippets.get(&key).or_else(|| snippets.get(path));
                    match result {
                        Some(value) if value.get("error").and_then(Value::as_str).is_some() => {
                            Err(PortError::plain(
                                value
                                    .get("error")
                                    .and_then(Value::as_str)
                                    .unwrap_or("scanner error"),
                            ))
                        }
                        Some(value) => Ok(value.clone()),
                        None => Ok(json!({ "findings": [] })),
                    }
                },
                move |query: &Value| {
                    let purl = query.get("purl").and_then(Value::as_str).unwrap_or("");
                    let version = query.get("version").and_then(Value::as_str);
                    let key = match version {
                        Some(version) if !version.is_empty() => format!("{purl}@{version}"),
                        _ => purl.to_owned(),
                    };
                    let result = dependencies.get(&key).or_else(|| dependencies.get(purl));
                    match result {
                        Some(value) if value.get("error").and_then(Value::as_str).is_some() => {
                            Err(PortError::plain(
                                value
                                    .get("error")
                                    .and_then(Value::as_str)
                                    .unwrap_or("scanner error"),
                            ))
                        }
                        Some(value) => Ok(value.clone()),
                        None => Ok(json!({ "status": "no-data", "findings": [] })),
                    }
                },
            );
            value_outcome(scan_answer_block(&block, limit, Some(&scanners)))
        }
        "instruction.classify" => {
            let block = parse_block(input.get("block").unwrap_or(&Value::Null))?;
            let values: Vec<Value> = classify_instruction(&block)
                .iter()
                .map(|instruction| instruction.to_value())
                .collect();
            value_outcome(values)
        }
        "instruction.render" => {
            let report: InstructionReport =
                serde_json::from_value(input.get("report").cloned().unwrap_or(Value::Null))
                    .map_err(|error| format!("invalid instruction report fixture: {error}"))?;
            value_outcome(render_instruction_audit(
                &report,
                input.get("json").and_then(Value::as_bool).unwrap_or(false),
            ))
        }
        "guard.parseNpmPackage" => option_outcome(parse_npm_package(
            input.get("spec").and_then(Value::as_str).unwrap_or(""),
        )),
        "guard.parseInstall" => result_outcome(parse_install(
            input.get("command").and_then(Value::as_str).unwrap_or(""),
            &strings(input.get("args")),
        )),
        "guard.parseNpmInstall" => result_outcome(parse_npm_install(&strings(input.get("args")))),
        "guard.parseGuardArgs" => result_outcome(parse_guard_args(&strings(input.get("args")))),
        "guard.evaluate" => {
            let checks = input
                .get("checks")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            result_outcome(evaluate_guard_value(&checks, input.get("options")))
        }
        "guard.blocks" => value_outcome(blocks_install(
            input.get("check").unwrap_or(&Value::Null),
            input.get("failOn").and_then(Value::as_str),
        )),
        "dependency.check" => {
            let rules = input
                .get("rules")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let checker = create_dependency_checker(&rules);
            result_outcome(checker(input.get("request").unwrap_or(&Value::Null)))
        }
        "fix.packageCommand" => option_outcome(package_fix_command(
            input.get("purl").and_then(Value::as_str).unwrap_or(""),
            input.get("replacement").and_then(Value::as_str),
        )),
        "fix.hintLines" => value_outcome(fix_hint_lines_value(
            input.get("finding").unwrap_or(&Value::Null),
        )),
        "fix.hint" => result_outcome(fix_hint(
            input.get("finding").unwrap_or(&Value::Null),
            input.get("purl").and_then(Value::as_str),
            input
                .get("runtimes")
                .and_then(Value::as_bool)
                .unwrap_or(true),
        )),
        "cli.guardOptionCount" => value_outcome(guard_option_count(&strings(input.get("args")))),
        "cli.cliOptionArgs" => value_outcome(cli_option_args(&strings(input.get("args")))),
        "prompt.parseArguments" => {
            let args = strings(input.get("args"));
            match parse_prompt_arguments(&args) {
                Ok(mut parsed) => {
                    parsed.path = normalize_recorded_path(&parsed.path);
                    value_outcome(parsed)
                }
                Err(message) => value_outcome(message),
            }
        }
        _ => Err(format!("unknown agent-context adapter op {op}")),
    }
}

#[test]
fn recorded_paths_ignore_host_path_syntax() {
    assert_eq!(normalize_recorded_path("/repo"), "/repo");
    assert_eq!(normalize_recorded_path(r"D:\repo"), "/repo");
}

#[test]
fn replays_the_agent_context_module_recording() {
    if let Err(failure) = replay(CONTEXT, context_adapter) {
        panic!("{failure}");
    }
}

#[test]
fn covers_every_recorded_operation() {
    let recording: Value = serde_json::from_str(CONTEXT).unwrap();
    let cases = recording["cases"].as_array().unwrap();
    let ops: std::collections::BTreeMap<String, usize> =
        cases
            .iter()
            .fold(std::collections::BTreeMap::new(), |mut counts, case| {
                let op = case["input"]["op"].as_str().unwrap_or("").to_owned();
                *counts.entry(op).or_insert(0) += 1;
                counts
            });
    assert_eq!(ops.get("events.isAgentEvent"), Some(&15));
    assert_eq!(ops.get("answer.extract"), Some(&9));
    assert_eq!(ops.get("session.aggregate"), Some(&8));
    assert_eq!(ops.get("guard.parseNpmPackage"), Some(&168));
    assert_eq!(ops.get("guard.parseInstall"), Some(&21));
    assert!(ops.contains_key("dependency.check"));
    assert!(ops.contains_key("instruction.classify"));
}
