//! Port of `src/agent-drivers/command.ts`.

use std::sync::Arc;

use serde_json::{Map, Value};

use crate::port::agent_drivers::contract::{AgentDriver, make_result, with_run_files};
use crate::port::agent_drivers::process::{run_shell, truncate};
use crate::port::agent_drivers::result::{checked_result, read_json_file};
use crate::port::required::{CoreResult, JsError};

pub type ProcessRunner = dyn Fn(&str, &Value) -> CoreResult<Value> + Send + Sync;

fn port_error(error: crate::port::offing_error::PortError) -> JsError {
    let converted = JsError::new(&error.name, error.message);
    match error.code {
        Some(code) => converted.with_code(code),
        None => converted,
    }
}

pub struct CommandAgent {
    name: String,
    command: String,
    env: Map<String, Value>,
    require_result: bool,
    runner: Arc<ProcessRunner>,
}

impl CommandAgent {
    pub fn create(options: &Value) -> Self {
        Self::create_with(options, None)
    }

    pub fn create_with(options: &Value, runner: Option<Arc<ProcessRunner>>) -> Self {
        let name = options
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("command")
            .to_owned();
        let command = options
            .get("command")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let env = options
            .get("env")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let require_result = options.get("requireResult").and_then(Value::as_bool) == Some(true);
        let runner = runner.unwrap_or_else(|| {
            Arc::new(|command: &str, options: &Value| run_shell(command, options))
        });
        Self {
            name,
            command,
            env,
            require_result,
            runner,
        }
    }
}

impl AgentDriver for CommandAgent {
    fn name(&self) -> &str {
        &self.name
    }

    fn detect(&self) -> CoreResult<bool> {
        Ok(!crate::port::required::js_trim(&self.command).is_empty())
    }

    fn version(&self) -> CoreResult<Option<String>> {
        Ok(None)
    }

    fn run(&self, input: &Value) -> CoreResult<Value> {
        with_run_files(input, |files| {
            let mut env = self.env.clone();
            if let Some(file_env) = files.get("env").and_then(Value::as_object) {
                for (key, value) in file_env {
                    env.insert(key.clone(), value.clone());
                }
            }
            let run_options = serde_json::json!({
                "cwd": input.get("worktreePath").cloned().unwrap_or(Value::Null),
                "timeoutMs": input.get("timeoutMs").cloned().unwrap_or(Value::Null),
                "env": Value::Object(env),
            });
            let result = (self.runner)(&self.command, &run_options)?;
            let mut output = result.as_object().cloned().ok_or_else(|| {
                JsError::type_error("process runner must return an output object")
            })?;
            let stdout = output
                .get("stdout")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_default();
            let stderr = output
                .get("stderr")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_default();
            output.insert("stdout".into(), Value::String(truncate(&stdout)?));
            output.insert("stderr".into(), Value::String(truncate(&stderr)?));
            let timed_out = output.get("timedOut").and_then(Value::as_bool) == Some(true);
            let result_value = if self.require_result && !timed_out {
                let result_file = files
                    .get("resultFile")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let parsed = read_json_file(result_file, 65536.0).map_err(port_error)?;
                checked_result(&parsed).map_err(port_error)?
            } else {
                make_result(
                    &serde_json::json!({"name": self.name, "version": Value::Null}),
                    &Value::Object(output.clone()),
                    None,
                    None,
                    None,
                )?
            };
            output.insert("result".into(), result_value);
            Ok(Value::Object(output))
        })
    }
}

/// ```typescript
/// createCommandAgent(options: CommandAgentOptions): AgentDriver
/// ```
pub fn create_command_agent(options: &Value) -> CommandAgent {
    CommandAgent::create(options)
}
