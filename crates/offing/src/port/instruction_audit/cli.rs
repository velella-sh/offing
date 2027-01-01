//! Port of `src/instruction-audit/cli.ts`.

use crate::port::ebb_data::configure_active_data;
use crate::port::offing_error::{PortError, PortResult, js_resolve};
use serde_json::json;
use std::io::Write;

use super::index::audit_instructions;
use super::report::render_instruction_audit;

#[derive(Default)]
struct ParsedOptions {
    instructions: bool,
    json: bool,
    format: Option<String>,
    data_version: Option<String>,
    positionals: Vec<String>,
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
            "--instructions" => {
                if inline_value.is_some() {
                    return Err(PortError::plain(
                        "Option '--instructions' does not take an argument.",
                    ));
                }
                parsed.instructions = true;
            }
            "--json" => {
                if inline_value.is_some() {
                    return Err(PortError::plain(
                        "Option '--json' does not take an argument.",
                    ));
                }
                parsed.json = true;
            }
            "--format" | "--data-version" => {
                let value = match inline_value {
                    Some(value) => value,
                    None => {
                        index += 1;
                        args.get(index).cloned().ok_or_else(|| {
                            PortError::plain(format!("Option '{name}' argument missing"))
                        })?
                    }
                };
                if name == "--format" {
                    parsed.format = Some(value);
                } else {
                    parsed.data_version = Some(value);
                }
            }
            _ => return Err(PortError::plain(format!("Unknown option '{name}'"))),
        }
        index += 1;
    }
    Ok(parsed)
}

pub fn run_instruction_audit(args: &[String]) -> PortResult<i64> {
    let parsed = parse_args(args)?;
    if parsed.positionals.len() > 1 || parsed.positionals.first().map(String::as_str) == Some("-") {
        return Err(PortError::plain(
            "Instruction audit takes one local repository root.",
        ));
    }
    if let Some(format) = &parsed.format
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
    let version = parsed.data_version.clone().or_else(|| {
        std::env::var("OFFING_DATA_VERSION")
            .ok()
            .filter(|value| !value.is_empty())
    });
    if let Some(version) = version {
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
