//! Port of `src/autopilot/test-command.ts`.

use std::collections::HashSet;
use std::io::Write;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::port::autopilot::limits::budget::performance_now;
use crate::port::autopilot::plan::PlanOptions;
use crate::port::autopilot::replay::{
    DeferredReplayBackend, LoopOptions, ReplayBackend, resume_replay_loop, run_replay_loop,
};
use crate::port::autopilot::state::start_run;
use crate::port::autopilot::worktree::{
    is_run_id, resume_autopilot_worktree_with, with_autopilot_worktree_with,
};
use crate::port::offing_error::js_resolve;
use crate::port::required::{CoreResult, JsError, js_string, js_trim};

const USAGE: &str = "offing autopilot [path] --test-only [--container]";

fn replay_loop_usage() -> String {
    [
        "  offing autopilot [path] --run-replay <recording> [--agent replay] [--allow-red-baseline <test>] [--wave <n> | --finding <id>]",
        "  offing autopilot [path] --resume <run> --run-replay <remaining-recording>",
    ]
    .join("\n")
}

/// The command failure surface from `src/commands/types.ts`.
pub trait CommandContext {
    fn fail(&mut self, kind: &str, message: &str, appendix: Option<&str>) -> f64;
    fn fail_error(&mut self, error: &JsError, appendix: Option<&str>) -> f64;
}

pub type SelectPlan<'a> =
    dyn Fn(Option<&str>, Option<&str>, Option<&str>) -> CoreResult<PlanOptions> + 'a;

struct TestOnlyArgs {
    test_only: bool,
    container: bool,
    positionals: Vec<String>,
}

#[derive(Default)]
struct ParsedLoopValues {
    run_replay: Option<String>,
    resume: Option<String>,
    agent: Option<String>,
    allow_red_baseline: Vec<String>,
    wave: Option<String>,
    finding: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ParsedLoop {
    pub root: String,
    pub file: String,
    pub resume: Option<String>,
    pub selection: PlanOptions,
    pub allowed_baseline: HashSet<String>,
}

fn parse_args_error(code: &str, message: impl Into<String>) -> JsError {
    JsError::new("TypeError", message).with_code(code)
}

fn unknown_option(argument: &str) -> JsError {
    let name = if let Some(rest) = argument.strip_prefix("--") {
        if rest.starts_with('=') {
            argument.to_owned()
        } else {
            argument
                .split_once('=')
                .map(|(name, _)| name)
                .unwrap_or(argument)
                .to_owned()
        }
    } else if argument.len() > 1 {
        argument.chars().take(2).collect()
    } else {
        argument.to_owned()
    };
    parse_args_error(
        "ERR_PARSE_ARGS_UNKNOWN_OPTION",
        format!(
            "Unknown option '{name}'. To specify a positional argument starting with a '-', place it at the end of the command after '--', as in '-- \"{name}\"'"
        ),
    )
}

fn parse_test_only_args(args: &[String]) -> CoreResult<TestOnlyArgs> {
    let mut parsed = TestOnlyArgs {
        test_only: false,
        container: false,
        positionals: Vec::new(),
    };
    let mut index = 0;
    let mut positional_only = false;
    while index < args.len() {
        let argument = &args[index];
        if positional_only {
            parsed.positionals.push(argument.clone());
            index += 1;
            continue;
        }
        if argument == "--" {
            positional_only = true;
            index += 1;
            continue;
        }
        if !argument.starts_with('-') || argument == "-" {
            parsed.positionals.push(argument.clone());
            index += 1;
            continue;
        }
        let (name, inline_value) = match argument.split_once('=') {
            Some((name, value)) => (name, Some(value.to_owned())),
            None => (argument.as_str(), None),
        };
        match name {
            "--test-only" | "--container" => {
                if inline_value.is_some() {
                    return Err(parse_args_error(
                        "ERR_PARSE_ARGS_INVALID_OPTION_VALUE",
                        format!("Option '{name}' does not take an argument"),
                    ));
                }
                if name == "--test-only" {
                    parsed.test_only = true;
                } else {
                    parsed.container = true;
                }
            }
            _ => return Err(unknown_option(argument)),
        }
        index += 1;
    }
    Ok(parsed)
}

fn string_option(
    args: &[String],
    index: &mut usize,
    name: &str,
    inline_value: Option<String>,
) -> CoreResult<String> {
    if let Some(value) = inline_value {
        return Ok(value);
    }
    let Some(next) = args.get(*index + 1) else {
        return Err(parse_args_error(
            "ERR_PARSE_ARGS_INVALID_OPTION_VALUE",
            format!("Option '{name} <value>' argument missing"),
        ));
    };
    if next.starts_with('-') && next != "-" {
        return Err(parse_args_error(
            "ERR_PARSE_ARGS_INVALID_OPTION_VALUE",
            format!(
                "Option '{name}' argument is ambiguous.\nDid you forget to specify the option argument for '{name}'?\nTo specify an option argument starting with a dash use '{name}=-XYZ'."
            ),
        ));
    }
    *index += 1;
    Ok(next.clone())
}

fn parse_loop_values(args: &[String]) -> CoreResult<(ParsedLoopValues, Vec<String>)> {
    let mut values = ParsedLoopValues::default();
    let mut positionals = Vec::new();
    let mut index = 0;
    let mut positional_only = false;
    while index < args.len() {
        let argument = &args[index];
        if positional_only {
            positionals.push(argument.clone());
            index += 1;
            continue;
        }
        if argument == "--" {
            positional_only = true;
            index += 1;
            continue;
        }
        if !argument.starts_with('-') || argument == "-" {
            positionals.push(argument.clone());
            index += 1;
            continue;
        }
        let (name, inline_value) = match argument.split_once('=') {
            Some((name, value)) => (name, Some(value.to_owned())),
            None => (argument.as_str(), None),
        };
        match name {
            "--run-replay" => {
                values.run_replay = Some(string_option(args, &mut index, name, inline_value)?);
            }
            "--resume" => {
                values.resume = Some(string_option(args, &mut index, name, inline_value)?);
            }
            "--agent" => {
                values.agent = Some(string_option(args, &mut index, name, inline_value)?);
            }
            "--wave" => {
                values.wave = Some(string_option(args, &mut index, name, inline_value)?);
            }
            "--finding" => {
                values.finding = Some(string_option(args, &mut index, name, inline_value)?);
            }
            "--allow-red-baseline" => {
                values.allow_red_baseline.push(string_option(
                    args,
                    &mut index,
                    name,
                    inline_value,
                )?);
            }
            _ => return Err(unknown_option(argument)),
        }
        index += 1;
    }
    Ok((values, positionals))
}

/// ```typescript
/// parseLoop(args, select)
/// ```
pub fn parse_loop(args: &[String], select: &SelectPlan<'_>) -> CoreResult<ParsedLoop> {
    let (values, positionals) = parse_loop_values(args)?;
    let allowed = values.allow_red_baseline;
    let file = values.run_replay;
    let invalid_file = file
        .as_deref()
        .map(|value| js_trim(value).is_empty())
        .unwrap_or(true);
    if invalid_file
        || positionals.len() > 1
        || allowed.len() > 64
        || allowed
            .iter()
            .any(|name| js_trim(name).is_empty() || name.encode_utf16().count() > 1024)
    {
        return Err(JsError::error(
            "A replay recording and at most one project path are required.",
        ));
    }
    if values
        .agent
        .as_deref()
        .is_some_and(|agent| agent != "replay")
    {
        return Err(JsError::error("--run-replay uses the replay driver."));
    }
    if let Some(resume) = &values.resume
        && !is_run_id(resume)
    {
        return Err(JsError::error("Invalid run ID."));
    }
    if values.resume.is_some()
        && (!allowed.is_empty() || values.wave.is_some() || values.finding.is_some())
    {
        return Err(JsError::error(
            "Resume keeps the recorded selection and baseline policy.",
        ));
    }
    let selection = select(values.wave.as_deref(), values.finding.as_deref(), None)?;
    Ok(ParsedLoop {
        root: js_resolve(&[positionals.first().map(String::as_str).unwrap_or(".")]),
        file: js_resolve(&[file.as_deref().unwrap_or("")]),
        resume: values.resume,
        selection,
        allowed_baseline: allowed.into_iter().collect(),
    })
}

/// ```typescript
/// replayProgressLine(run): string
/// ```
pub fn replay_progress_line(run: &Value) -> String {
    let replay = run.get("replay").filter(|value| value.is_object());
    let default_usage = json!({"turns": 0, "tokens": 0, "costCents": 0});
    let used = replay
        .and_then(|replay| replay.get("usage"))
        .filter(|value| !value.is_null() && value.is_object())
        .cloned()
        .unwrap_or(default_usage);
    let value_or_default = |value: Option<&Value>, default: &str| match value {
        None | Some(Value::Null) => default.to_owned(),
        Some(value) => js_string(Some(value)),
    };
    let usage_field = |key: &str| match used.get(key) {
        Some(value) => js_string(Some(value)),
        None => "undefined".to_owned(),
    };
    format!(
        "{}: turn {}; budget used {} turns, {} tokens, {} cents, {} ms; tests {}.",
        js_string(run.get("state")),
        value_or_default(replay.and_then(|replay| replay.get("turn")), "0"),
        usage_field("turns"),
        usage_field("tokens"),
        usage_field("costCents"),
        value_or_default(replay.and_then(|replay| replay.get("elapsedMs")), "0"),
        value_or_default(replay.and_then(|replay| replay.get("tests")), "pending"),
    )
}

fn path_separator(character: char) -> bool {
    character == '/' || (cfg!(windows) && character == '\\')
}

fn dirname(path: &str) -> String {
    if path.is_empty() {
        return ".".into();
    }
    let bytes = path.as_bytes();
    let root_length = if cfg!(windows) {
        if path.starts_with("\\\\") || path.starts_with("//") {
            let mut components = 0;
            let mut end = 0;
            for (index, character) in path.char_indices() {
                if (character == '/' || character == '\\') && index > end {
                    components += 1;
                    if components == 2 {
                        end = index + character.len_utf8();
                        break;
                    }
                }
            }
            end
        } else if path.len() >= 2 && bytes[1] == b':' {
            if path.len() >= 3 && (bytes[2] == b'/' || bytes[2] == b'\\') {
                3
            } else {
                2
            }
        } else if path.starts_with('/') || path.starts_with('\\') {
            1
        } else {
            0
        }
    } else if path.starts_with('/') {
        1
    } else {
        0
    };
    let mut end = path.len();
    while end > root_length && path[..end].chars().next_back().is_some_and(path_separator) {
        end -= 1;
    }
    let trimmed = &path[..end];
    let split = trimmed
        .char_indices()
        .filter(|(_, character)| path_separator(*character))
        .map(|(index, _)| index)
        .next_back();
    match split {
        None if root_length > 0 && trimmed.len() == root_length => trimmed.to_owned(),
        None if root_length > 1
            && path[..root_length]
                .chars()
                .next_back()
                .is_some_and(path_separator) =>
        {
            path[..root_length].to_owned()
        }
        None => ".".into(),
        Some(index) if index < root_length => path[..root_length].to_owned(),
        Some(0) => "/".into(),
        Some(index) => path[..index].to_owned(),
    }
}

fn join_paths(parts: &[&str]) -> String {
    let rootful = parts
        .iter()
        .find(|part| !part.is_empty())
        .is_some_and(|part| part.starts_with('/') || (cfg!(windows) && part.starts_with('\\')));
    let joined = crate::port::offing_error::js_join(parts);
    let rooted = joined.starts_with('/')
        || (cfg!(windows) && joined.starts_with('\\'))
        || (cfg!(windows) && joined.as_bytes().get(1) == Some(&b':'));
    if rootful && !rooted {
        format!("{}{joined}", std::path::MAIN_SEPARATOR)
    } else {
        joined
    }
}

/// ```typescript
/// replayResult(run, location): number
/// ```
pub fn replay_result_text(run: &Value, location: &Value) -> CoreResult<(String, f64)> {
    let state = run.get("state").and_then(Value::as_str);
    let outcome = if state == Some("done") {
        "Replay verified".to_owned()
    } else {
        format!("Replay stopped ({})", js_string(run.get("stopReason")))
    };
    let tree = js_string(location.get("tree"));
    let branch = js_string(location.get("branch"));
    let record = js_string(location.get("record"));
    let mut lines = vec![
        format!("{outcome} in {tree}."),
        format!("Branch: {branch}"),
        format!("Run record: {record}"),
    ];
    if let Some(replay) = run.get("replay").filter(|value| value.is_object())
        && replay
            .as_object()
            .is_some_and(|object| object.contains_key("remaining"))
    {
        let resume = replay.get("resume");
        let verification = if resume.and_then(Value::as_f64) == Some(0.0) {
            "final".to_owned()
        } else {
            format!("resume-{}", js_string(resume))
        };
        lines.push(format!(
            "Wave findings: {} remaining, {} introduced.",
            js_string(replay.get("remaining")),
            js_string(replay.get("introduced"))
        ));
        let record_directory =
            dirname(location.get("record").and_then(Value::as_str).unwrap_or(""));
        let verification_path = join_paths(&[
            &record_directory,
            &format!("{verification}-verify-result.json"),
        ]);
        lines.push(format!("Verification: {verification_path}"));
    }
    lines.push(format!(
        "After review, remove the worktree, then use git branch -D {branch} to discard the branch."
    ));
    let code = if state == Some("done") { 0.0 } else { 1.0 };
    Ok((format!("{}\n", lines.join("\n")), code))
}

fn write_stdout(text: &str) {
    let _ = std::io::stdout().write_all(text.as_bytes());
}

/// ```typescript
/// replayResult(run, location)
/// ```
pub fn replay_result(run: &Value, location: &Value) -> CoreResult<f64> {
    let (text, code) = replay_result_text(run, location)?;
    write_stdout(&text);
    Ok(code)
}

/// ```typescript
/// runTestOnly(args, ctx)
/// ```
pub fn run_test_only(args: &[String], ctx: &mut dyn CommandContext) -> CoreResult<f64> {
    let parsed = match parse_test_only_args(args) {
        Ok(parsed) => parsed,
        Err(_) => return Ok(ctx.fail("usage", &format!("Usage: {USAGE}"), None)),
    };
    if !parsed.test_only || parsed.positionals.len() > 1 {
        return Ok(ctx.fail("usage", &format!("Usage: {USAGE}"), None));
    }
    Err(JsError::error(
        "deferred: src/test-runners/consumer.ts runContainerTests is not wired yet",
    ))
}

pub fn run_test_only_with(
    args: &[String],
    ctx: &mut dyn CommandContext,
    backend: &Rc<dyn ReplayBackend>,
) -> CoreResult<f64> {
    let parsed = match parse_test_only_args(args) {
        Ok(parsed) => parsed,
        Err(_) => return Ok(ctx.fail("usage", &format!("Usage: {USAGE}"), None)),
    };
    if !parsed.test_only || parsed.positionals.len() > 1 {
        return Ok(ctx.fail("usage", &format!("Usage: {USAGE}"), None));
    }
    let root = js_resolve(&[parsed
        .positionals
        .first()
        .map(String::as_str)
        .unwrap_or(".")]);
    match backend.run_container_tests(&root) {
        Ok(result) => {
            let output = result.get("output").and_then(Value::as_str).unwrap_or("");
            write_stdout(&format!("Pinned Docker tests\n{output}"));
            let passed = result
                .get("passed")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            Ok(if passed { 0.0 } else { 1.0 })
        }
        Err(error) if error.name == "OffingError" => Ok(ctx.fail_error(&error, None)),
        Err(_) => Ok(ctx.fail(
            "data",
            "Pinned Docker test execution is unavailable. Check that Docker and the pinned image are accessible.",
            None,
        )),
    }
}

/// ```typescript
/// runReplayLoopCommand(args, ctx, select, backend?)
/// ```
pub fn run_replay_loop_command(
    args: &[String],
    ctx: &mut dyn CommandContext,
    select: &SelectPlan<'_>,
) -> CoreResult<f64> {
    let backend: Rc<dyn ReplayBackend> = Rc::new(DeferredReplayBackend::default());
    run_replay_loop_command_with(args, ctx, select, &backend)
}

pub fn run_replay_loop_command_with(
    args: &[String],
    ctx: &mut dyn CommandContext,
    select: &SelectPlan<'_>,
    backend: &Rc<dyn ReplayBackend>,
) -> CoreResult<f64> {
    let options = match parse_loop(args, select) {
        Ok(options) => options,
        Err(error) => {
            let usage = replay_loop_usage();
            return Ok(ctx.fail("usage", &error.message, Some(&usage)));
        }
    };
    let report: Rc<dyn Fn(&Value)> = Rc::new(|run| {
        write_stdout(&format!("{}\n", replay_progress_line(run)));
    });
    let loop_options = LoopOptions {
        file: options.file.clone(),
        selection: options.selection.clone(),
        allowed_baseline: options.allowed_baseline.clone(),
        started: performance_now(),
        report: Some(report),
        create_replay: None,
        claude: None,
        capture: None,
        configure: None,
        secret_env: None,
    };
    if let Some(resume_id) = &options.resume {
        let outcome = resume_autopilot_worktree_with(
            &options.root,
            resume_id,
            backend.worktree_backend(),
            |tree, checkout, run, before| {
                let _ = resume_replay_loop(
                    tree,
                    checkout,
                    run,
                    &loop_options,
                    before,
                    backend.run_tests(),
                    backend,
                )?;
                Ok(())
            },
        )?;
        let location = outcome.location.to_value();
        return replay_result(&outcome.run, &location);
    }
    let mut run = start_run(&Value::String("prepare".into()))?;
    let location = with_autopilot_worktree_with(
        &options.root,
        &mut run,
        backend.worktree_backend(),
        |tree, checkout, run| {
            let _ = run_replay_loop(
                tree,
                checkout,
                run,
                &loop_options,
                backend.run_tests(),
                backend,
            )?;
            Ok(())
        },
    )?;
    replay_result(&run, &location.to_value())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::autopilot::plan::UpgradeTarget;

    struct FakeContext {
        failures: Vec<(String, String, Option<String>)>,
        errors: Vec<(String, Option<String>)>,
    }

    impl FakeContext {
        fn new() -> Self {
            Self {
                failures: Vec::new(),
                errors: Vec::new(),
            }
        }
    }

    impl CommandContext for FakeContext {
        fn fail(&mut self, kind: &str, message: &str, appendix: Option<&str>) -> f64 {
            self.failures.push((
                kind.to_owned(),
                message.to_owned(),
                appendix.map(str::to_owned),
            ));
            2.0
        }

        fn fail_error(&mut self, error: &JsError, appendix: Option<&str>) -> f64 {
            self.errors.push((
                format!("{}:{}", error.name, error.code.as_deref().unwrap_or("")),
                appendix.map(str::to_owned),
            ));
            3.0
        }
    }

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    fn default_select(
        wave: Option<&str>,
        finding: Option<&str>,
        target: Option<&str>,
    ) -> CoreResult<PlanOptions> {
        Ok(PlanOptions {
            wave: wave.and_then(|value| value.parse().ok()),
            finding: finding.map(str::to_owned),
            target: target.map(|value| UpgradeTarget {
                runtime: "nodejs".into(),
                version: value.into(),
            }),
            ..PlanOptions::default()
        })
    }

    #[test]
    fn parse_loop_validates_the_recording_and_options() {
        let select = default_select;
        let parsed = parse_loop(
            &args(&[
                "--run-replay",
                "turns.json",
                "--allow-red-baseline",
                "a",
                "--wave",
                "1",
                "repo",
            ]),
            &select,
        )
        .unwrap();
        assert_eq!(parsed.resume, None);
        assert_eq!(parsed.selection.wave, Some(1.0));
        assert!(parsed.allowed_baseline.contains("a"));
        assert!(parsed.file.ends_with("turns.json"));
        assert!(parsed.root.ends_with("repo"));

        for values in [
            vec!["--run-replay=", "--allow-red-baseline", ""],
            vec!["--run-replay", "turns.json", "--agent", "command"],
            vec![
                "--run-replay",
                "turns.json",
                "--resume",
                "123456",
                "--wave",
                "0",
            ],
            vec![
                "--run-replay",
                "turns.json",
                "--resume",
                "123456",
                "--allow-red-baseline",
                "override",
            ],
            vec!["--run-replay", "turns.json", "--resume", "invalid"],
            vec!["--run-replay", "turns.json", "a", "b"],
        ] {
            assert!(parse_loop(&args(&values), &select).is_err(), "{values:?}");
        }
    }

    #[test]
    fn replay_progress_lines_match_the_summary() {
        let run = json!({
            "state": "stopped",
            "stopReason": "recording-exhausted",
            "replay": {
                "usage": {"turns": 2, "tokens": 20, "costCents": 3},
                "turn": 2,
                "elapsedMs": 15,
                "tests": "failed",
                "remaining": 1,
                "introduced": 2,
                "resume": 0,
            }
        });
        assert_eq!(
            replay_progress_line(&run),
            "stopped: turn 2; budget used 2 turns, 20 tokens, 3 cents, 15 ms; tests failed."
        );
        assert_eq!(
            replay_progress_line(&json!({"state": "plan"})),
            "plan: turn 0; budget used 0 turns, 0 tokens, 0 cents, 0 ms; tests pending."
        );
    }

    #[test]
    fn replay_result_lines_and_exit_codes_follow_the_run_state() {
        let location = json!({"tree": "/tmp/run/checkout", "branch": "offing/autopilot/ABC123", "record": "/tmp/run/autopilot-run.v1.json"});
        let done = json!({
            "state": "done",
            "replay": {
                "remaining": 0,
                "introduced": 0,
                "resume": 0
            }
        });
        let (text, code) = replay_result_text(&done, &location).unwrap();
        assert_eq!(code, 0.0);
        let final_verification = if cfg!(windows) {
            "\\tmp\\run\\final-verify-result.json"
        } else {
            "/tmp/run/final-verify-result.json"
        };
        assert_eq!(
            text,
            format!(
                "Replay verified in /tmp/run/checkout.\nBranch: offing/autopilot/ABC123\nRun record: /tmp/run/autopilot-run.v1.json\nWave findings: 0 remaining, 0 introduced.\nVerification: {final_verification}\nAfter review, remove the worktree, then use git branch -D offing/autopilot/ABC123 to discard the branch.\n"
            )
        );
        let stopped = json!({
            "state": "stopped",
            "stopReason": "no-progress",
            "replay": {"remaining": 1, "introduced": 2, "resume": 1}
        });
        let (text, code) = replay_result_text(&stopped, &location).unwrap();
        assert_eq!(code, 1.0);
        assert!(text.starts_with("Replay stopped (no-progress) in /tmp/run/checkout."));
        let resume_verification = if cfg!(windows) {
            "\\tmp\\run\\resume-1-verify-result.json"
        } else {
            "/tmp/run/resume-1-verify-result.json"
        };
        assert!(text.contains(&format!("Verification: {resume_verification}")));
        assert!(text.contains("Wave findings: 1 remaining, 2 introduced."));
    }

    #[test]
    fn test_only_requires_the_flag_and_usage_failures_map_codes() {
        let mut ctx = FakeContext::new();
        assert_eq!(run_test_only(&args(&["--container"]), &mut ctx), Ok(2.0));
        assert_eq!(ctx.failures[0].0, "usage");
        assert!(ctx.failures[0].1.contains("Usage: "));
        let mut ctx = FakeContext::new();
        let error = run_test_only(&args(&["--test-only", "."]), &mut ctx).unwrap_err();
        assert!(
            error
                .message
                .starts_with("deferred: src/test-runners/consumer.ts")
        );
    }

    #[test]
    fn replay_command_reports_usage_errors_with_its_usage_text() {
        let select = default_select;
        let mut ctx = FakeContext::new();
        let code =
            run_replay_loop_command(&args(&["--run-replay=", "repo"]), &mut ctx, &select).unwrap();
        assert_eq!(code, 2.0);
        let (kind, message, appendix) = &ctx.failures[0];
        assert_eq!(kind, "usage");
        assert_eq!(
            message,
            "A replay recording and at most one project path are required."
        );
        assert!(appendix.as_deref().unwrap().contains("--run-replay"));
    }
}
