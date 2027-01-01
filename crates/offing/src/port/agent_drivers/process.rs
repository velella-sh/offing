//! Port of `src/agent-drivers/process.ts`.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::port::required::CoreResult;

const OUTPUT_LIMIT: usize = 8_000;
const OUTPUT_BYTES_SLACK: usize = 32;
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

enum CaptureMode {
    Prefix(usize),
    Tail(usize),
    Full,
}

struct OutputCapture {
    bytes: Vec<u8>,
    mode: CaptureMode,
}

fn byte_capacity(units: usize) -> usize {
    units.saturating_mul(4).saturating_add(OUTPUT_BYTES_SLACK)
}

impl OutputCapture {
    fn new(limit: Option<usize>) -> Self {
        let mode = match limit {
            None => CaptureMode::Prefix(byte_capacity(OUTPUT_LIMIT + 1)),
            Some(0) => CaptureMode::Full,
            Some(limit) => CaptureMode::Tail(byte_capacity(limit)),
        };
        Self {
            bytes: Vec::new(),
            mode,
        }
    }

    fn push(&mut self, chunk: &[u8]) {
        match self.mode {
            CaptureMode::Full => self.bytes.extend_from_slice(chunk),
            CaptureMode::Prefix(capacity) => {
                if self.bytes.len() < capacity {
                    let take = (capacity - self.bytes.len()).min(chunk.len());
                    self.bytes.extend_from_slice(&chunk[..take]);
                }
            }
            CaptureMode::Tail(capacity) => {
                if chunk.len() >= capacity {
                    self.bytes.clear();
                    self.bytes
                        .extend_from_slice(&chunk[chunk.len() - capacity..]);
                    return;
                }
                let keep = capacity.saturating_sub(chunk.len());
                if self.bytes.len() > keep {
                    let drop = self.bytes.len() - keep;
                    self.bytes.drain(..drop);
                }
                self.bytes.extend_from_slice(chunk);
            }
        }
    }

    fn finish(self, limit: Option<usize>) -> String {
        let text = String::from_utf8_lossy(&self.bytes);
        bound("", &text, limit)
    }
}

fn read_bounded(pipe: Option<impl Read>, limit: Option<usize>) -> String {
    let mut capture = OutputCapture::new(limit);
    if let Some(mut pipe) = pipe {
        let mut chunk = [0u8; 16 * 1024];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(count) => capture.push(&chunk[..count]),
            }
        }
    }
    capture.finish(limit)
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
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let mut command = Command::new("cmd");
            command.args(["/d", "/s", "/c"]);
            command.raw_arg(format!("\"{executable}\""));
            command
        }
        #[cfg(not(windows))]
        {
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
    let pid = child.id();
    let deadline = Instant::now() + Duration::from_millis(timeout_ms as u64);
    let stdout_done = Arc::new(AtomicBool::new(false));
    let stderr_done = Arc::new(AtomicBool::new(false));
    let stdin_done = Arc::new(AtomicBool::new(false));
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let stdout_flag = stdout_done.clone();
    let stdout_reader = std::thread::spawn(move || {
        let text = read_bounded(stdout_pipe, output_limit);
        stdout_flag.store(true, Ordering::Release);
        text
    });
    let stderr_flag = stderr_done.clone();
    let stderr_reader = std::thread::spawn(move || {
        let text = read_bounded(stderr_pipe, output_limit);
        stderr_flag.store(true, Ordering::Release);
        text
    });
    let writer = match child.stdin.take() {
        Some(mut stdin) => {
            let stdin_flag = stdin_done.clone();
            Some(std::thread::spawn(move || {
                if let Some(text) = input {
                    let _ = stdin.write_all(text.as_bytes());
                }
                stdin_flag.store(true, Ordering::Release);
            }))
        }
        None => {
            stdin_done.store(true, Ordering::Release);
            None
        }
    };
    let mut timed_out = false;
    let mut status = None;
    let mut child_done = false;
    loop {
        if !child_done {
            match child.try_wait() {
                Ok(Some(value)) => {
                    status = Some(value);
                    child_done = true;
                }
                Ok(None) => {}
                Err(_) => child_done = true,
            }
        }
        let io_done = stdout_done.load(Ordering::Acquire)
            && stderr_done.load(Ordering::Acquire)
            && stdin_done.load(Ordering::Acquire);
        if child_done && io_done {
            break;
        }
        let now = Instant::now();
        if now >= deadline {
            timed_out = true;
            terminate(pid);
            if !child_done {
                let _ = child.kill();
                status = child.wait().ok();
            }
            break;
        }
        let remaining = deadline.saturating_duration_since(now);
        std::thread::sleep(remaining.min(Duration::from_millis(2)));
    }
    if let Some(writer) = writer {
        let _ = writer.join();
    }
    let stdout = stdout_reader.join().unwrap_or_default();
    let stderr = stderr_reader.join().unwrap_or_default();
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
