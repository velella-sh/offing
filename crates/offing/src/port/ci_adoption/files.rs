//! Port of `src/ci-adoption/files.ts`.

use std::fs::{self, Metadata, OpenOptions};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::port::fleet::git::is_safe_tree_path;
use crate::port::required::{CoreResult, JsError};

const MAX_FILE_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Debug)]
pub struct PathInfo {
    pub size: u64,
    pub mode: u32,
    pub is_file: bool,
    pub is_directory: bool,
}

#[cfg(unix)]
fn mode_of(metadata: &Metadata) -> u32 {
    use std::os::unix::fs::MetadataExt;
    metadata.mode()
}

#[cfg(not(unix))]
fn mode_of(_metadata: &Metadata) -> u32 {
    0o644
}

fn info_from_metadata(metadata: &Metadata) -> PathInfo {
    PathInfo {
        size: metadata.len(),
        mode: mode_of(metadata),
        is_file: metadata.is_file(),
        is_directory: metadata.is_dir(),
    }
}

fn inspect(root: &str, path: &str, directories: bool) -> CoreResult<Option<PathInfo>> {
    if !is_safe_tree_path(path) {
        return Err(JsError::error("Unsafe repository path."));
    }
    let parts: Vec<&str> = path.split('/').collect();
    let mut target = PathBuf::from(root);
    for (index, part) in parts.iter().enumerate() {
        target.push(part);
        let metadata = match fs::symlink_metadata(&target) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(io_error(&error)),
        };
        let directory = directories || index < parts.len() - 1;
        let regular = if directory {
            metadata.is_dir()
        } else {
            metadata.is_file()
        };
        if !regular {
            return Err(JsError::error(
                "Expected a regular repository entry without symbolic links.",
            ));
        }
        if !directory {
            return Ok(Some(info_from_metadata(&metadata)));
        }
    }
    match fs::symlink_metadata(&target) {
        Ok(metadata) => Ok(Some(info_from_metadata(&metadata))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error(&error)),
    }
}

fn io_code(error: &std::io::Error) -> Option<String> {
    match error.kind() {
        std::io::ErrorKind::NotFound => Some("ENOENT".into()),
        std::io::ErrorKind::AlreadyExists => Some("EEXIST".into()),
        std::io::ErrorKind::PermissionDenied => Some("EACCES".into()),
        _ => None,
    }
}

fn io_error(error: &std::io::Error) -> JsError {
    let converted = JsError::error(error.to_string());
    match io_code(error) {
        Some(code) => converted.with_code(code),
        None => converted,
    }
}

/// ```typescript
/// inspectPath(root: string, path: string, directories: boolean)
/// ```
pub fn inspect_path(root: &str, path: &str, directories: bool) -> CoreResult<Option<Value>> {
    Ok(inspect(root, path, directories)?.map(|info| {
        serde_json::json!({
            "size": info.size,
            "mode": info.mode,
            "file": info.is_file,
            "directory": info.is_directory,
        })
    }))
}

/// ```typescript
/// readAdoptionFile(root: string, path: string): Promise<string | null>
/// ```
pub fn read_adoption_file(root: &str, path: &str) -> CoreResult<Option<String>> {
    let Some(info) = inspect(root, path, false)? else {
        return Ok(None);
    };
    if info.size > MAX_FILE_BYTES {
        return Err(JsError::error(
            "Repository input exceeds the adoption file size limit.",
        ));
    }
    let target = Path::new(root).join(path);
    let bytes = fs::read(&target).map_err(|error| JsError::error(error.to_string()))?;
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}

fn ensure_parent(root: &str, path: &str) -> CoreResult<()> {
    let parts: Vec<&str> = path.split('/').collect();
    let mut parent = PathBuf::from(root);
    for part in parts.iter().take(parts.len().saturating_sub(1)) {
        parent.push(part);
        match fs::create_dir(&parent) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(io_error(&error)),
        }
        let relative = parent
            .strip_prefix(root)
            .map(|value| value.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        inspect(root, &relative, true)?;
    }
    Ok(())
}

static TEMP_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn temporary_suffix() -> String {
    let count = TEMP_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    format!("{:x}-{:x}-{:x}", std::process::id(), nanos, count)
}

/// ```typescript
/// writeWorkflowEdit(root: string, edit: WorkflowEdit): Promise<void>
/// ```
pub fn write_workflow_edit(root: &str, edit: &Value) -> CoreResult<()> {
    let path = edit
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| JsError::type_error("edit path must be a string"))?;
    let before = match edit.get("before") {
        Some(Value::String(text)) => Some(text.as_str()),
        Some(Value::Null) | None => None,
        _ => return Err(JsError::type_error("edit before must be a string or null")),
    };
    let after = match edit.get("after") {
        Some(Value::String(text)) => Some(text.as_str()),
        Some(Value::Null) | None => None,
        _ => return Err(JsError::type_error("edit after must be a string or null")),
    };
    if read_adoption_file(root, path)?.as_deref() != before {
        return Err(JsError::error(format!("Managed file changed: {path}")));
    }
    let target = Path::new(root).join(path);
    let Some(after) = after else {
        if before.is_some() {
            fs::remove_file(&target).map_err(|error| JsError::error(error.to_string()))?;
        }
        return Ok(());
    };
    if after.len() as u64 > MAX_FILE_BYTES {
        return Err(JsError::error(
            "Managed file exceeds the adoption file size limit.",
        ));
    }
    ensure_parent(root, path)?;
    let parent = target.parent().unwrap_or_else(|| Path::new(root));
    let temporary = parent.join(format!(".offing-{}.tmp", temporary_suffix()));
    let current = inspect(root, path, false)?;
    let mode = current.as_ref().map(|info| info.mode).unwrap_or(0o644);
    let result = (|| -> CoreResult<()> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(mode);
        }
        let mut file = options.open(&temporary).map_err(|error| io_error(&error))?;
        use std::io::Write;
        file.write_all(after.as_bytes())
            .map_err(|error| JsError::error(error.to_string()))?;
        if read_adoption_file(root, path)?.as_deref() != before {
            return Err(JsError::error(format!("Managed file changed: {path}")));
        }
        if before.is_none() {
            fs::hard_link(&temporary, &target).map_err(|error| io_error(&error))?;
        } else {
            fs::rename(&temporary, &target).map_err(|error| io_error(&error))?;
        }
        Ok(())
    })();
    let _ = fs::remove_file(&temporary);
    result
}
