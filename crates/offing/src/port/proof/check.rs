//! Port of `src/proof/check.ts`.

use std::fs::OpenOptions;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::port::autopilot::limits::secrets::child_environments;
use crate::port::package_files::parse_bounded_json;
use crate::port::proof::document::{
    MAX_LOG_BYTES, MAX_PROOF_BYTES, check_summary, checked_proof, digest, invalid, log_evidence,
    log_name, mismatch,
};
use crate::port::required::{CoreResult, JsError, js_trim};

#[cfg(unix)]
const O_NOFOLLOW: i32 = {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0100
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        0o400000
    }
};
#[cfg(unix)]
const O_NONBLOCK: i32 = {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0004
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        0o4000
    }
};

fn read_regular(path: &Path, limit: usize) -> CoreResult<Vec<u8>> {
    let entry =
        std::fs::symlink_metadata(path).map_err(|error| JsError::error(error.to_string()))?;
    if !entry.is_file() || entry.len() > limit as u64 {
        return Err(JsError::error("Expected a bounded regular file."));
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(O_NOFOLLOW | O_NONBLOCK);
    }
    let mut file = options
        .open(path)
        .map_err(|error| JsError::error(error.to_string()))?;
    let info = file
        .metadata()
        .map_err(|error| JsError::error(error.to_string()))?;
    if !info.is_file() || info.len() != entry.len() {
        return Err(JsError::error("File changed before verification."));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if info.dev() != entry.dev() || info.ino() != entry.ino() {
            return Err(JsError::error("File changed before verification."));
        }
    }
    let mut bytes = Vec::with_capacity(info.len() as usize);
    file.read_to_end(&mut bytes)
        .map_err(|error| JsError::error(error.to_string()))?;
    if bytes.len() as u64 != info.len() {
        return Err(JsError::error("File size changed during verification."));
    }
    Ok(bytes)
}

fn read_proof(file: &str) -> CoreResult<Value> {
    let parsed = read_regular(Path::new(file), MAX_PROOF_BYTES).and_then(|bytes| {
        let text = String::from_utf8(bytes).map_err(|_| JsError::error("invalid UTF-8"))?;
        parse_bounded_json(&text)
    });
    let json = match parsed {
        Ok(Some(value)) => value,
        _ => {
            return Err(invalid(
                "Expected a regular proof file with valid UTF-8 JSON up to 8 MiB.",
            ));
        }
    };
    if json.get("skipped").is_some_and(|value| !value.is_null()) {
        return Err(invalid(
            "Expected a regular proof file with valid UTF-8 JSON up to 8 MiB.",
        ));
    }
    let Some(value) = json.get("value").filter(|value| !value.is_null()) else {
        return Err(invalid(
            "Expected a regular proof file with valid UTF-8 JSON up to 8 MiB.",
        ));
    };
    checked_proof(value)
}

fn process_env() -> Value {
    Value::Object(
        std::env::vars()
            .map(|(key, value)| (key, Value::String(value)))
            .collect(),
    )
}

fn git(repo: &str, args: &[&str]) -> CoreResult<String> {
    let children = child_environments(&process_env(), "replay", &[]);
    let mut command = Command::new("git");
    command.args(args);
    command.current_dir(repo);
    command.env_clear();
    for (key, value) in &children.tests {
        if let Some(text) = value.as_str() {
            command.env(key, text);
        }
    }
    command.env("GIT_CONFIG_NOSYSTEM", "1");
    command.env(
        "GIT_CONFIG_GLOBAL",
        if cfg!(windows) { "NUL" } else { "/dev/null" },
    );
    command.env("GIT_NO_REPLACE_OBJECTS", "1");
    command.env("GIT_NO_LAZY_FETCH", "1");
    command.env("GIT_ALLOW_PROTOCOL", "");
    command.env("GIT_TERMINAL_PROMPT", "0");
    let output = command
        .output()
        .map_err(|error| JsError::error(error.to_string()))?;
    if !output.status.success() {
        return Err(JsError::error(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn check_commit(repo: &str, label: &str, commit: &str) -> CoreResult<()> {
    let actual = git(
        repo,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{commit}^{{commit}}"),
        ],
    )
    .unwrap_or_default();
    if js_trim(&actual) != commit {
        return Err(mismatch(format!(
            "Proof {label} commit is unavailable in the verification repository."
        )));
    }
    Ok(())
}

fn count_paths(output: &str) -> CoreResult<Value> {
    let entries: Vec<&str> = output.split('\0').collect();
    let mut added = 0u64;
    let mut changed = 0u64;
    let mut deleted = 0u64;
    let mut index = 0usize;
    while index + 1 < entries.len() {
        match entries[index] {
            "A" => added += 1,
            "M" | "T" => changed += 1,
            "D" => deleted += 1,
            _ => {
                return Err(mismatch(
                    "Unexpected Git path status in the proof commit range.",
                ));
            }
        }
        index += 2;
    }
    Ok(serde_json::json!({
        "added": added,
        "changed": changed,
        "deleted": deleted,
    }))
}

/// ```typescript
/// readProofRange(repo: string, range: Proof["range"]): Promise<Proof["diff"]>
/// ```
pub fn read_proof_range(repo: &str, range: &Value) -> CoreResult<Value> {
    let base = range.get("base").and_then(Value::as_str).unwrap_or("");
    let head = range.get("head").and_then(Value::as_str).unwrap_or("");
    check_commit(repo, "base", base)?;
    check_commit(repo, "head", head)?;
    git(repo, &["merge-base", "--is-ancestor", base, head])
        .map_err(|_| mismatch("Proof base commit must be an ancestor of its head commit."))?;
    let output = git(
        repo,
        &[
            "diff-tree",
            "--no-commit-id",
            "--no-ext-diff",
            "--no-textconv",
            "--no-renames",
            "--no-relative",
            "--no-color",
            "--ignore-submodules=none",
            "--name-status",
            "-r",
            "-z",
            base,
            head,
            "--",
        ],
    )
    .map_err(|_| {
        mismatch("Cannot compare the proof commit range in the verification repository.")
    })?;
    count_paths(&output)
}

fn check_diff(repo: &str, proof: &Value) -> CoreResult<()> {
    let range = proof.get("range").unwrap_or(&Value::Null);
    let actual = read_proof_range(repo, range)?;
    let diff = proof.get("diff").unwrap_or(&Value::Null);
    for key in ["added", "changed", "deleted"] {
        if diff.get(key) != actual.get(key) {
            return Err(mismatch(format!(
                "Proof diff {key} path count disagrees with Git."
            )));
        }
    }
    Ok(())
}

fn check_logs(folder: &Path, proof: &Value) -> CoreResult<()> {
    let mut checked = std::collections::HashSet::new();
    for (sha256, label) in log_evidence(proof)? {
        if !checked.insert(sha256.clone()) {
            continue;
        }
        let bytes = read_regular(&folder.join(log_name(&sha256)), MAX_LOG_BYTES).ok();
        let Some(bytes) = bytes else {
            return Err(mismatch(format!(
                "Missing or unreadable log evidence for {label}."
            )));
        };
        if digest(&bytes) != sha256 {
            return Err(mismatch(format!("Log SHA-256 disagrees for {label}.")));
        }
    }
    Ok(())
}

fn resolve_path(file: &str) -> CoreResult<PathBuf> {
    let candidate = Path::new(file);
    Ok(if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|error| JsError::error(error.to_string()))?
            .join(candidate)
    })
}

/// ```typescript
/// verifyProof(file: string, repo: string): Promise<void>
/// ```
pub fn verify_proof(file: &str, repo: &str) -> CoreResult<()> {
    let path = resolve_path(file)?;
    let path_text = path.to_string_lossy().into_owned();
    let proof = read_proof(&path_text)?;
    check_summary(&proof)?;
    check_diff(repo, &proof)?;
    let folder = path.parent().unwrap_or_else(|| Path::new("."));
    check_logs(folder, &proof)?;
    Ok(())
}
