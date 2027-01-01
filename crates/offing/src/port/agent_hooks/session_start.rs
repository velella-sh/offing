//! Port of `src/agent-hooks/session-start.ts`.
//!
//! Deferred seam: `stack-context-local.readStackContext` is owned by servers (wave 4). Session-start takes
//! an injected stack context provider so its envelopes and messages are exercised before that owner lands.

use crate::port::agent_hooks::types::HookResponse;
use crate::port::offing_error::{PortError, PortResult};
use serde_json::{Map, Value};

fn nested(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert(key.to_string(), value);
    }
    Value::Object(map)
}

pub fn envelope(host: Option<&str>, context: &str) -> Option<Value> {
    match host? {
        "claude-code" | "codex" | "devin" => Some(nested(vec![(
            "hookSpecificOutput",
            nested(vec![
                ("hookEventName", Value::String("SessionStart".into())),
                ("additionalContext", Value::String(context.to_string())),
            ]),
        )])),
        "cursor" => Some(nested(vec![(
            "additional_context",
            Value::String(context.to_string()),
        )])),
        "copilot" => Some(nested(vec![(
            "additionalContext",
            Value::String(context.to_string()),
        )])),
        "gemini" => Some(nested(vec![(
            "hookSpecificOutput",
            nested(vec![(
                "additionalContext",
                Value::String(context.to_string()),
            )]),
        )])),
        "cline" => Some(nested(vec![
            ("cancel", Value::Bool(false)),
            ("contextModification", Value::String(context.to_string())),
        ])),
        _ => None,
    }
}

fn silent_response(stderr: &str) -> HookResponse {
    HookResponse {
        stdout: String::new(),
        stderr: stderr.to_string(),
        exit_code: 0,
    }
}

/// Session-start with an injected stdin drain and cached stack-context provider.
pub fn run_session_start_with(
    args: &[String],
    read: &mut dyn FnMut() -> PortResult<String>,
    stack_context: &mut dyn FnMut() -> PortResult<Option<Value>>,
) -> HookResponse {
    let host = args.first().map(String::as_str);
    if args.len() != 1 || envelope(host, "").is_none() {
        return silent_response(
            "Offing stack context skipped: use a supported session-start host.\n",
        );
    }
    let outcome = (|| -> PortResult<Option<Value>> {
        read()?;
        stack_context()
    })();
    match outcome {
        Ok(Some(context)) => {
            let message = format!(
                "Offing lifecycle evidence (reviewed data)\n{}",
                crate::port::mcp::limit::serialized(&context)
            );
            let Some(envelope) = envelope(host, &message) else {
                return silent_response(
                    "Offing stack context skipped: use a supported session-start host.\n",
                );
            };
            HookResponse {
                stdout: format!("{}\n", serde_json::to_string(&envelope).unwrap_or_default()),
                stderr: String::new(),
                exit_code: 0,
            }
        }
        Ok(None) => silent_response(
            "Offing stack context unavailable: run offing scan in this project to refresh the local scan cache.\n",
        ),
        Err(_) => {
            silent_response("Offing stack context unavailable: the local scan could not be read.\n")
        }
    }
}

/// Default entry point; the stack-context-local provider is deferred and reports the read-failure branch.
pub fn run_session_start(
    args: &[String],
    read: &mut dyn FnMut() -> PortResult<String>,
) -> HookResponse {
    run_session_start_with(args, read, &mut || {
        Err(PortError::plain("stack-context-local is not ported yet"))
    })
}
