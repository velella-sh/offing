//! Port of `src/agent-drivers/process.ts`.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::port::required::CoreResult;

const OUTPUT_LIMIT: usize = 8_000;
pub const DEFAULT_AGENT_TIMEOUT_MS: f64 = 30.0 * 60.0 * 1000.0;

fn utf16_slice(text: &str, start: Option<usize>, end: Option<usize>) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let start = start.unwrap_or(0).min(units.len());
    let end = end.unwrap_or(units.len()).min(units.len());
    if start >= end {
        return String::new();
    }
    String::from_utf16_lossy(&units[start..end])
}

/// ```typescript
/// truncate(value: string): string
/// ```
pub fn truncate(value: &str) -> CoreResult<String> {
    if value.encode_utf16().count() <= OUTPUT_LIMIT {
        return Ok(value.to_owned());
    }
    Ok(format!(
        "{}\n… (output truncated)",
        utf16_slice(value, Some(0), Some(OUTPUT_LIMIT))
    ))
}

fn bound(value: &str, chunk: &str, output_limit: Option<usize>) -> String {
    let combined = format!("{value}{chunk}");
    match output_limit {
        None => utf16_slice(&combined, Some(0), Some(OUTPUT_LIMIT + 1)),
        Some(0) => combined,
        Some(limit) => {
            let length = combined.encode_utf16().count();
            let start = length.saturating_sub(limit);
            utf16_slice(&combined, Some(start), Some(length))
        }
    }
}

fn signal_name(signal: i32) -> Option<&'static str> {
    match signal {
        1 => Some("SIGHUP"),
        2 => Some("SIGINT"),
        3 => Some("SIGQUIT"),
        6 => Some("SIGABRT"),
        9 => Some("SIGKILL"),
        13 => Some("SIGPIPE"),
        14 => Some("SIGALRM"),
        15 => Some("SIGTERM"),
        _ => None,
    }
}

fn terminate(pid: u32) {
    if cfg!(windows) {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        return;
    }
    let _ = Command::new("kill")
        .args(["-KILL", &format!("-{pid}")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn environment_map(options: &Value) -> Vec<(String, String)> {
    let replace = options.get("replaceEnv").and_then(Value::as_bool) == Some(true);
    let mut env: Vec<(String, String)> = if replace {
        Vec::new()
    } else {
        std::env::vars().collect()
    };
    if let Some(overrides) = options.get("env").and_then(Value::as_object) {
        for (key, value) in overrides {
            let Some(text) = value.as_str() else {
                continue;
            };
            if let Some(entry) = env.iter_mut().find(|(name, _)| name == key) {
                entry.1 = text.to_owned();
            } else {
                env.push((key.clone(), text.to_owned()));
            }
        }
    }
    env
}

/// ```typescript
/// runProcess(executable, args, options, shell = false): Promise<AgentRunOutput>
/// ```
pub fn run_process(
    executable: &str,
    args: &[String],
    options: &Value,
    shell: bool,
) -> CoreResult<Value> {
    let cwd = options.get("cwd").and_then(Value::as_str).unwrap_or("");
    let timeout_ms = options
        .get("timeoutMs")
        .and_then(Value::as_f64)
        .unwrap_or(0.0)
        .max(0.0);
    let output_limit = options
        .get("outputLimit")
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite() && *value >= 0.0)
        .map(|value| value as usize);
    let input = options
        .get("input")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let mut command = if shell {
        if cfg!(windows) {
            let mut command = Command::new("cmd");
            command.args(["/d", "/s", "/c", executable]);
            command
        } else {
            let mut command = Command::new("/bin/sh");
            command.args(["-c", executable]);
            command
        }
    } else {
        let mut command = Command::new(executable);
        command.args(args);
        command
    };
    command.current_dir(cwd);
    command.env_clear();
    for (key, value) in environment_map(options) {
        command.env(key, value);
    }
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            let stderr = bound("", &error.to_string(), output_limit);
            return Ok(serde_json::json!({
                "exitCode": Value::Null,
                "signal": Value::Null,
                "stdout": "",
                "stderr": stderr,
                "timedOut": false,
            }));
        }
    };
    if let Some(mut stdin) = child.stdin.take() {
        if let Some(text) = input {
            let _ = stdin.write_all(text.as_bytes());
        }
        drop(stdin);
    }
    let mut stdout_pipe = child.stdout.take();
    let mut stderr_pipe = child.stderr.take();
    let stdout_reader = std::thread::spawn(move || {
        let mut buffer = Vec::new();
        if let Some(pipe) = stdout_pipe.as_mut() {
            let _ = pipe.read_to_end(&mut buffer);
        }
        buffer
    });
    let stderr_reader = std::thread::spawn(move || {
        let mut buffer = Vec::new();
        if let Some(pipe) = stderr_pipe.as_mut() {
            let _ = pipe.read_to_end(&mut buffer);
        }
        buffer
    });
    let pid = child.id();
    let deadline = Instant::now() + Duration::from_millis(timeout_ms as u64);
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if Instant::now() >= deadline {
                    timed_out = true;
                    terminate(pid);
                    let _ = child.kill();
                    break child.wait().ok();
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(_) => break None,
        }
    };
    let stdout_bytes = stdout_reader.join().unwrap_or_default();
    let stderr_bytes = stderr_reader.join().unwrap_or_default();
    let stdout = bound("", &String::from_utf8_lossy(&stdout_bytes), output_limit);
    let stderr = bound("", &String::from_utf8_lossy(&stderr_bytes), output_limit);
    let (exit_code, signal) = match status {
        Some(status) => {
            let code = status.code();
            let signal = signal_name_of(&status);
            (
                code.map(Value::from).unwrap_or(Value::Null),
                signal.map(Value::String).unwrap_or(Value::Null),
            )
        }
        None => (Value::Null, Value::Null),
    };
    Ok(serde_json::json!({
        "exitCode": exit_code,
        "signal": signal,
        "stdout": stdout,
        "stderr": stderr,
        "timedOut": timed_out,
    }))
}

fn signal_name_of(status: &std::process::ExitStatus) -> Option<String> {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status.signal().and_then(signal_name).map(str::to_owned)
    }
    #[cfg(not(unix))]
    {
        let _ = status;
        None
    }
}

/// ```typescript
/// runShell(command: string, options: RunOptions): Promise<AgentRunOutput>
/// ```
pub fn run_shell(command: &str, options: &Value) -> CoreResult<Value> {
    run_process(command, &[], options, true)
}
