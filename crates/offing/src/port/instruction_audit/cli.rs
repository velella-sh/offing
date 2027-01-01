//! Port of `src/instruction-audit/cli.ts`.

use crate::port::ebb_data::configure_active_data;
use crate::port::offing_error::{PortError, PortResult, js_resolve};
use serde_json::json;
use std::io::Write;

use super::index::audit_instructions;
use super::report::render_instruction_audit;

#[derive(Debug, Default)]
struct ParsedOptions {
    instructions: bool,
    json: bool,
    format: Option<String>,
    data_version: Option<String>,
    positionals: Vec<String>,
}

fn parse_args_error(code: &str, message: impl Into<String>) -> PortError {
    PortError::named("TypeError", code, message)
}

fn unknown_option(argument: &str) -> PortError {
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

fn parse_args(args: &[String]) -> PortResult<ParsedOptions> {
    let mut parsed = ParsedOptions::default();
    let mut index = 0usize;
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
            "--instructions" | "--json" => {
                if inline_value.is_some() {
                    return Err(parse_args_error(
                        "ERR_PARSE_ARGS_INVALID_OPTION_VALUE",
                        format!("Option '{name}' does not take an argument"),
                    ));
                }
                if name == "--instructions" {
                    parsed.instructions = true;
                } else {
                    parsed.json = true;
                }
            }
            "--format" | "--data-version" => {
                let value = match inline_value {
                    Some(value) => value,
                    None => {
                        let Some(next) = args.get(index + 1) else {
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
                        index += 1;
                        next.clone()
                    }
                };
                if name == "--format" {
                    parsed.format = Some(value);
                } else {
                    parsed.data_version = Some(value);
                }
            }
            _ => return Err(unknown_option(argument)),
        }
        index += 1;
    }
    Ok(parsed)
}

fn pinned_version(parsed: &ParsedOptions) -> Option<String> {
    let value = match &parsed.data_version {
        Some(value) => value.clone(),
        None => std::env::var("OFFING_DATA_VERSION").ok()?,
    };
    (!value.is_empty()).then_some(value)
}

pub fn run_instruction_audit(args: &[String]) -> PortResult<i64> {
    let parsed = parse_args(args)?;
    if parsed.positionals.len() > 1 || parsed.positionals.first().map(String::as_str) == Some("-") {
        return Err(PortError::plain(
            "Instruction audit takes one local repository root.",
        ));
    }
    if let Some(format) = parsed.format.as_deref().filter(|value| !value.is_empty())
        && format != "json"
        && format != "markdown"
    {
        return Err(PortError::plain(
            "Instruction audit supports json and markdown formats.",
        ));
    }
    if parsed.json && parsed.format.as_deref() == Some("markdown") {
        return Err(PortError::plain(
            "Choose one instruction audit output format.",
        ));
    }
    if let Some(version) = pinned_version(&parsed) {
        configure_active_data(Some(&json!({ "pinnedVersion": version })))
            .map_err(|error| PortError::plain(error.message))?;
    }
    let target = js_resolve(&[parsed
        .positionals
        .first()
        .map(String::as_str)
        .unwrap_or(".")]);
    let result = audit_instructions(&target)?;
    let json_output = parsed.json || parsed.format.as_deref() == Some("json");
    let rendered = render_instruction_audit(&result, json_output);
    std::io::stdout()
        .write_all(rendered.as_bytes())
        .map_err(|error| PortError::plain(error.to_string()))?;
    if result.evidence.iter().any(|item| item.status == "error") {
        return Ok(5);
    }
    if result.issues.iter().any(|issue| {
        matches!(
            issue.reason.as_str(),
            "unreadable" | "invalid-ignore-config" | "discovery-limit"
        )
    }) {
        return Ok(3);
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn parse_args_matches_node_parse_args_errors_and_empty_values() {
        let missing = parse_args(&args(&["--format"])).unwrap_err();
        assert_eq!(missing.name, "TypeError");
        assert_eq!(
            missing.code.as_deref(),
            Some("ERR_PARSE_ARGS_INVALID_OPTION_VALUE")
        );
        assert_eq!(
            missing.message,
            "Option '--format <value>' argument missing"
        );

        let missing_version = parse_args(&args(&["--data-version"])).unwrap_err();
        assert_eq!(
            missing_version.message,
            "Option '--data-version <value>' argument missing"
        );

        let boolean = parse_args(&args(&["--json=true"])).unwrap_err();
        assert_eq!(boolean.message, "Option '--json' does not take an argument");

        for (argument, name) in [
            ("--bogus", "--bogus"),
            ("--bogus=x", "--bogus"),
            ("-xyz", "-x"),
            ("-x=y", "-x"),
            ("--=x", "--=x"),
        ] {
            let unknown = parse_args(&args(&[argument])).unwrap_err();
            assert_eq!(unknown.name, "TypeError");
            assert_eq!(
                unknown.code.as_deref(),
                Some("ERR_PARSE_ARGS_UNKNOWN_OPTION")
            );
            assert_eq!(
                unknown.message,
                format!(
                    "Unknown option '{name}'. To specify a positional argument starting with a '-', place it at the end of the command after '--', as in '-- \"{name}\"'"
                )
            );
        }

        let ambiguous = parse_args(&args(&["--format", "--json"])).unwrap_err();
        assert_eq!(
            ambiguous.code.as_deref(),
            Some("ERR_PARSE_ARGS_INVALID_OPTION_VALUE")
        );
        assert_eq!(
            ambiguous.message,
            "Option '--format' argument is ambiguous.\nDid you forget to specify the option argument for '--format'?\nTo specify an option argument starting with a dash use '--format=-XYZ'."
        );

        let dash = parse_args(&args(&["--format", "-"])).unwrap();
        assert_eq!(dash.format.as_deref(), Some("-"));

        let inline_empty = parse_args(&args(&["--format=", "--data-version="])).unwrap();
        assert_eq!(inline_empty.format.as_deref(), Some(""));
        assert_eq!(inline_empty.data_version.as_deref(), Some(""));
        assert_eq!(pinned_version(&inline_empty), None);

        let positional = parse_args(&args(&["-", "--", "--format"])).unwrap();
        assert_eq!(positional.positionals, vec!["-", "--format"]);
    }

    #[test]
    fn run_instruction_audit_keeps_usage_errors() {
        let missing = run_instruction_audit(&args(&["--format"])).unwrap_err();
        assert_eq!(
            missing.message,
            "Option '--format <value>' argument missing"
        );
        let roots = run_instruction_audit(&args(&["a", "b"])).unwrap_err();
        assert_eq!(roots.name, "Error");
        assert_eq!(
            roots.message,
            "Instruction audit takes one local repository root."
        );
        let format = run_instruction_audit(&args(&["--format", "xml"])).unwrap_err();
        assert_eq!(
            format.message,
            "Instruction audit supports json and markdown formats."
        );
    }
}
