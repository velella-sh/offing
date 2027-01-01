//! Port of `src/fleet/git.ts`.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::port::fleet::host::FleetSelection;
use crate::port::required::{CoreResult, JsError};

pub fn is_missing_git(error: &JsError) -> bool {
    error.code.as_deref() == Some("ENOENT")
}

fn host_error() -> JsError {
    JsError::new(
        "FleetHostError",
        "Could not fetch the pinned Git tree. Check repository access and read permissions.",
    )
}

fn git_environment(credential: Option<&str>) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = std::env::vars()
        .filter(|(name, _)| !name.to_uppercase().starts_with("GIT_"))
        .collect();
    env.push(("GIT_TERMINAL_PROMPT".into(), "0".into()));
    env.push(("GIT_CONFIG_NOSYSTEM".into(), "1".into()));
    env.push((
        "GIT_CONFIG_GLOBAL".into(),
        if cfg!(windows) { "NUL" } else { "/dev/null" }.into(),
    ));
    env.push((
        "GIT_CONFIG_COUNT".into(),
        if credential.is_some() { "1" } else { "0" }.into(),
    ));
    env.push(("GIT_CONFIG_KEY_0".into(), "http.extraHeader".into()));
    env.push((
        "GIT_CONFIG_VALUE_0".into(),
        credential
            .map(|value| format!("Authorization: Basic {value}"))
            .unwrap_or_default(),
    ));
    env
}

struct CommandResult {
    success: bool,
    stdout: Vec<u8>,
    spawn_error: Option<std::io::Error>,
}

fn capture_command(mut command: Command, timeout: Duration) -> CommandResult {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            return CommandResult {
                success: false,
                stdout: Vec::new(),
                spawn_error: Some(error),
            };
        }
    };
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
    let deadline = Instant::now() + timeout;
    let mut status = None;
    loop {
        match child.try_wait() {
            Ok(Some(value)) => {
                status = Some(value);
                break;
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(_) => break,
        }
    }
    let stdout = stdout_reader.join().unwrap_or_default();
    let _stderr = stderr_reader.join().unwrap_or_default();
    CommandResult {
        success: status.is_some_and(|status| status.success()),
        stdout,
        spawn_error: None,
    }
}

fn git(directory: &str, args: &[&str], credential: Option<&str>) -> CoreResult<String> {
    let mut command = Command::new("git");
    let mut full_args: Vec<String> = vec![
        "-C".into(),
        directory.into(),
        "-c".into(),
        "core.hooksPath=.git/offing-disabled-hooks".into(),
        "-c".into(),
        "init.templateDir=".into(),
        "-c".into(),
        "protocol.allow=never".into(),
        "-c".into(),
        "protocol.https.allow=always".into(),
        "-c".into(),
        "protocol.http.allow=always".into(),
        "-c".into(),
        "http.followRedirects=false".into(),
        "-c".into(),
        "http.lowSpeedLimit=1000".into(),
        "-c".into(),
        "http.lowSpeedTime=30".into(),
    ];
    full_args.extend(args.iter().map(|value| (*value).to_owned()));
    command.args(&full_args);
    command.current_dir(directory);
    command.env_clear();
    for (name, value) in git_environment(credential) {
        command.env(name, value);
    }
    let result = capture_command(command, Duration::from_secs(120));
    if let Some(error) = result.spawn_error {
        if error.kind() == std::io::ErrorKind::NotFound {
            return Err(JsError::error(error.to_string()).with_code("ENOENT"));
        }
        return Err(host_error());
    }
    if !result.success {
        return Err(host_error());
    }
    Ok(String::from_utf8_lossy(&result.stdout).into_owned())
}

/// ```typescript
/// isSafeTreePath(path: string): boolean
/// ```
pub fn is_safe_tree_path(path: &str) -> bool {
    path.split('/').all(|part| {
        if part.is_empty() || part == "." || part == ".." || part.eq_ignore_ascii_case(".git") {
            return false;
        }
        let lower = part.to_lowercase();
        if ["aux", "con", "nul", "prn"]
            .iter()
            .any(|name| lower == *name || lower.starts_with(&format!("{name}.")))
            || (lower.starts_with("com") || lower.starts_with("lpt"))
                && lower
                    .chars()
                    .nth(3)
                    .is_some_and(|c| ('1'..='9').contains(&c))
                && (lower.len() == 4 || lower.chars().nth(4) == Some('.'))
        {
            return false;
        }
        if part.ends_with('.') || part.ends_with(' ') {
            return false;
        }
        !part.chars().any(|character| {
            let code = character as u32;
            code < 32 || code == 127 || character == ':' || character == '\\'
        })
    })
}

fn keep_inputs(root: &str, selection: &FleetSelection, prefix: &str) -> CoreResult<()> {
    let directory = if prefix.is_empty() {
        PathBuf::from(root)
    } else {
        Path::new(root).join(prefix)
    };
    let entries = fs::read_dir(&directory).map_err(|error| JsError::error(error.to_string()))?;
    for entry in entries {
        let entry = entry.map_err(|error| JsError::error(error.to_string()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        let full = Path::new(root).join(&path);
        let file_type = entry
            .file_type()
            .map_err(|error| JsError::error(error.to_string()))?;
        if !is_safe_tree_path(&path)
            || (!file_type.is_dir() && (!file_type.is_file() || !selection.includes(&path)))
        {
            if file_type.is_dir() {
                fs::remove_dir_all(&full).map_err(|error| JsError::error(error.to_string()))?;
            } else {
                fs::remove_file(&full).map_err(|error| JsError::error(error.to_string()))?;
            }
        } else if file_type.is_dir() {
            keep_inputs(root, selection, &path)?;
        }
    }
    Ok(())
}

fn tree_size(path: &Path) -> CoreResult<u64> {
    let entry = fs::symlink_metadata(path).map_err(|error| JsError::error(error.to_string()))?;
    if !entry.is_dir() {
        return Ok(entry.len());
    }
    let mut bytes = 0u64;
    for child in fs::read_dir(path).map_err(|error| JsError::error(error.to_string()))? {
        let child = child.map_err(|error| JsError::error(error.to_string()))?;
        bytes += tree_size(&child.path())?;
    }
    Ok(bytes)
}

/// ```typescript
/// fetchSparseTree(clone: URL, commit: string, directory: string, selection: FleetSelection, credential?: string): Promise<number>
/// ```
pub fn fetch_sparse_tree(
    clone: &str,
    commit: &str,
    directory: &str,
    selection: &FleetSelection,
    credential: Option<&str>,
) -> CoreResult<f64> {
    git(directory, &["init", "--quiet"], None)?;
    git(directory, &["remote", "add", "origin", clone], None)?;
    git(
        directory,
        &["config", "remote.origin.promisor", "true"],
        None,
    )?;
    git(
        directory,
        &["config", "remote.origin.partialclonefilter", "blob:none"],
        None,
    )?;
    git(directory, &["config", "core.sparseCheckout", "true"], None)?;
    git(
        directory,
        &["config", "core.sparseCheckoutCone", "false"],
        None,
    )?;
    let info = Path::new(directory).join(".git").join("info");
    fs::create_dir_all(&info).map_err(|error| JsError::error(error.to_string()))?;
    fs::write(
        info.join("sparse-checkout"),
        format!("{}\n", selection.patterns.join("\n")),
    )
    .map_err(|error| JsError::error(error.to_string()))?;
    git(
        directory,
        &[
            "fetch",
            "--quiet",
            "--depth=1",
            "--filter=blob:none",
            "origin",
            commit,
        ],
        credential,
    )?;
    git(
        directory,
        &["checkout", "--quiet", "--detach", "FETCH_HEAD"],
        credential,
    )?;
    let git_data = Path::new(directory).join(".git");
    let bytes = tree_size(&git_data.join("objects"))?;
    fs::remove_dir_all(&git_data).map_err(|error| JsError::error(error.to_string()))?;
    keep_inputs(directory, selection, "")?;
    Ok(bytes as f64)
}
