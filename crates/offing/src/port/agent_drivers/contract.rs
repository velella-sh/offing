//! Port of `src/agent-drivers/contract.ts`.

use std::path::Path;

use serde_json::{Map, Value};

use crate::port::required::{CoreResult, JsError, js_number};

pub const UNKNOWN_USAGE: [(&str, Value); 3] = [
    ("inputTokens", Value::Null),
    ("outputTokens", Value::Null),
    ("costUsd", Value::Null),
];

pub trait AgentDriver: Send + Sync {
    fn name(&self) -> &str;
    fn detect(&self) -> CoreResult<bool>;
    fn version(&self) -> CoreResult<Option<String>>;
    fn run(&self, input: &Value) -> CoreResult<Value>;
}

/// ```typescript
/// makeResult(driver, output, filesTouched = [], usage = unknownUsage, turns = null): AgentResult
/// ```
pub fn make_result(
    driver: &Value,
    output: &Value,
    files_touched: Option<&[String]>,
    usage: Option<&Value>,
    turns: Option<f64>,
) -> CoreResult<Value> {
    let status = if output.get("timedOut").and_then(Value::as_bool) == Some(true) {
        "timed-out"
    } else if output.get("exitCode").and_then(Value::as_f64) == Some(0.0) {
        "completed"
    } else {
        "failed"
    };
    let summary = if status == "completed" {
        "Agent finished."
    } else {
        "Agent did not complete the task."
    };
    let usage_value = usage.cloned().unwrap_or_else(|| {
        Value::Object(Map::from_iter(
            UNKNOWN_USAGE
                .iter()
                .map(|(key, value)| ((*key).to_owned(), value.clone())),
        ))
    });
    Ok(serde_json::json!({
        "schemaVersion": "offing.agent-run.v1",
        "status": status,
        "summary": summary,
        "filesTouched": files_touched.map(|values| values.iter().cloned().map(Value::String).collect::<Vec<_>>()).unwrap_or_default(),
        "turns": turns.map(velella_ebb::validate::js::number).unwrap_or(Value::Null),
        "usage": usage_value,
        "driver": driver,
    }))
}

fn temporary_directory() -> CoreResult<String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!(
        "offing-agent-{}-{count}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&path).map_err(|error| JsError::error(error.to_string()))?;
    Ok(path.to_string_lossy().into_owned())
}

/// ```typescript
/// withRunFiles<T>(input, run): Promise<T>
/// ```
pub fn with_run_files<T, F>(input: &Value, run: F) -> CoreResult<T>
where
    F: FnOnce(&Value) -> CoreResult<T>,
{
    let folder = temporary_directory()?;
    let folder_path = Path::new(&folder);
    let prompt_file = folder_path.join("prompt.md").to_string_lossy().into_owned();
    let result_file = folder_path
        .join("result.json")
        .to_string_lossy()
        .into_owned();
    let result = (|| -> CoreResult<T> {
        let prompt = input.get("prompt").and_then(Value::as_str).unwrap_or("");
        std::fs::write(&prompt_file, prompt).map_err(|error| JsError::error(error.to_string()))?;
        let timeout = input
            .get("timeoutMs")
            .and_then(Value::as_f64)
            .unwrap_or(f64::NAN);
        let timeout_seconds = js_number((timeout / 1000.0).ceil());
        let allowed = input
            .get("allowedPaths")
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new()));
        let allowed_text =
            serde_json::to_string(&allowed).map_err(|error| JsError::error(error.to_string()))?;
        let env = serde_json::json!({
            "OFFING_PROMPT_FILE": prompt_file,
            "OFFING_MIGRATION_PROMPT_FILE": prompt_file,
            "OFFING_WORKTREE": input.get("worktreePath").and_then(Value::as_str).unwrap_or(""),
            "OFFING_ALLOWED_PATHS": allowed_text,
            "OFFING_TIMEOUT_SECONDS": timeout_seconds,
            "OFFING_RESULT_FILE": result_file,
        });
        let files = serde_json::json!({
            "promptFile": prompt_file,
            "resultFile": result_file,
            "env": env,
        });
        run(&files)
    })();
    let _ = std::fs::remove_dir_all(&folder);
    result
}
