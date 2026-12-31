//! Port of `src/node-file-system.ts`.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

use crate::port::required::{CoreResult, JsError};
use crate::types::{DirectoryEntry, FileStat, ScanFileSystem};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// The real filesystem. Hosts and tests that scan a directory on disk use this.
#[derive(Clone, Copy, Debug, Default)]
pub struct NodeFileSystem;

impl NodeFileSystem {
    pub const fn new() -> Self {
        Self
    }
}

fn ensure_parent(path: &str) -> io::Result<()> {
    if let Some(parent) = Path::new(path)
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    Ok(())
}

fn io_result<T>(result: io::Result<T>) -> CoreResult<T> {
    result.map_err(|error| JsError::error(error.to_string()))
}

impl ScanFileSystem for NodeFileSystem {
    fn read_directory(&self, path: &str) -> io::Result<Vec<DirectoryEntry>> {
        let mut entries = Vec::new();
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            entries.push(DirectoryEntry {
                name: entry.file_name().to_string_lossy().into_owned(),
                is_directory: file_type.is_dir(),
                is_file: file_type.is_file(),
            });
        }
        Ok(entries)
    }

    fn read_bytes(&self, path: &str) -> io::Result<Vec<u8>> {
        fs::read(path)
    }

    fn read_text(&self, path: &str) -> io::Result<String> {
        let bytes = fs::read(path)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn size(&self, path: &str) -> io::Result<u64> {
        Ok(fs::metadata(path)?.len())
    }

    fn stat(&self, path: &str) -> io::Result<FileStat> {
        let metadata = fs::metadata(path)?;
        let mtime_ms = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs_f64() * 1000.0)
            .unwrap_or(0.0);
        Ok(FileStat {
            size: metadata.len(),
            mtime_ms,
        })
    }

    fn exists(&self, path: &str) -> io::Result<bool> {
        Ok(fs::metadata(path).is_ok())
    }

    fn real_path(&self, path: &str) -> io::Result<String> {
        Ok(fs::canonicalize(path)?.to_string_lossy().into_owned())
    }

    fn write_text(&self, path: &str, content: &str) -> io::Result<()> {
        ensure_parent(path)?;
        fs::write(path, content.as_bytes())
    }

    fn write_text_atomically(&self, path: &str, content: &str) -> io::Result<()> {
        ensure_parent(path)?;
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let temporary = format!(
            "{path}.{}.{}.{:x}{counter}.tmp",
            std::process::id(),
            nanos,
            nanos
        );
        {
            let mut file = File::create(&temporary)?;
            file.write_all(content.as_bytes())?;
        }
        fs::rename(&temporary, path)
    }

    fn copy(&self, from: &str, to: &str) -> io::Result<()> {
        ensure_parent(to)?;
        fs::copy(from, to).map(|_| ())
    }

    fn make_temporary_directory(&self, prefix: &str) -> io::Result<String> {
        let base = std::env::temp_dir().join(prefix);
        let base_text = base.to_string_lossy().into_owned();
        for attempt in 0..1000u64 {
            let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let suffix = format!("{:x}{counter:x}{attempt:x}", nanos & 0xffff_ffff);
            let mut candidate = format!("{base_text}{}", &suffix[..suffix.len().min(6)]);
            while candidate.len() < base_text.len() + 6 {
                candidate.push('0');
            }
            match fs::create_dir(&candidate) {
                Ok(()) => return Ok(candidate),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "could not create temporary directory",
        ))
    }

    fn remove(&self, path: &str) -> io::Result<()> {
        match fs::symlink_metadata(path) {
            Ok(metadata) => {
                let result = if metadata.is_dir() && !metadata.file_type().is_symlink() {
                    fs::remove_dir_all(path)
                } else {
                    fs::remove_file(path)
                };
                match result {
                    Ok(()) => Ok(()),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                    Err(error) => Err(error),
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }
}

fn path_text(value: &Value) -> CoreResult<&str> {
    value
        .as_str()
        .ok_or_else(|| JsError::type_error("path must be a string"))
}

fn content_text(value: &Value) -> CoreResult<String> {
    match value {
        Value::String(text) => Ok(text.clone()),
        other => Ok(crate::port::required::js_string(Some(other))),
    }
}

/// ```typescript
/// readDirectory(path)
/// ```
pub fn read_directory(path: &Value) -> CoreResult<Value> {
    let path = path_text(path)?;
    let entries = io_result(NodeFileSystem.read_directory(path))?;
    // Node's readdir(withFileTypes) serializes the Dirent name, parentPath and path.
    let values: Vec<Value> = entries
        .into_iter()
        .map(|entry| {
            Value::Object(Map::from_iter([
                ("name".into(), Value::String(entry.name)),
                ("parentPath".into(), Value::String(path.to_owned())),
                ("path".into(), Value::String(path.to_owned())),
            ]))
        })
        .collect();
    Ok(Value::Array(values))
}

/// ```typescript
/// readBytes(path)
/// ```
pub fn read_bytes(path: &Value) -> CoreResult<Value> {
    let bytes = io_result(NodeFileSystem.read_bytes(path_text(path)?))?;
    let data: Vec<Value> = bytes.into_iter().map(Value::from).collect();
    Ok(Value::Object(Map::from_iter([
        ("type".into(), Value::String("Buffer".into())),
        ("data".into(), Value::Array(data)),
    ])))
}

/// ```typescript
/// readText(path)
/// ```
pub fn read_text(path: &Value) -> CoreResult<Value> {
    let text = io_result(NodeFileSystem.read_text(path_text(path)?))?;
    Ok(Value::String(text))
}

/// ```typescript
/// size(path)
/// ```
pub fn size(path: &Value) -> CoreResult<Value> {
    let size = io_result(NodeFileSystem.size(path_text(path)?))?;
    Ok(Value::from(size))
}

/// ```typescript
/// stat(path)
/// ```
pub fn stat(path: &Value) -> CoreResult<Value> {
    let stat = io_result(NodeFileSystem.stat(path_text(path)?))?;
    Ok(Value::Object(Map::from_iter([
        ("size".into(), Value::from(stat.size)),
        (
            "mtimeMs".into(),
            velella_ebb::validate::js::number(stat.mtime_ms),
        ),
    ])))
}

/// ```typescript
/// exists(path)
/// ```
pub fn exists(path: &Value) -> CoreResult<Value> {
    let found = io_result(NodeFileSystem.exists(path_text(path)?))?;
    Ok(Value::Bool(found))
}

/// ```typescript
/// writeText(path, content)
/// ```
pub fn write_text(path: &Value, content: &Value) -> CoreResult<Value> {
    io_result(NodeFileSystem.write_text(path_text(path)?, &content_text(content)?))?;
    Ok(Value::Null)
}

/// ```typescript
/// writeTextAtomically(path, content)
/// ```
pub fn write_text_atomically(path: &Value, content: &Value) -> CoreResult<Value> {
    io_result(NodeFileSystem.write_text_atomically(path_text(path)?, &content_text(content)?))?;
    Ok(Value::Null)
}

/// ```typescript
/// copy(from, to)
/// ```
pub fn copy(from: &Value, to: &Value) -> CoreResult<Value> {
    io_result(NodeFileSystem.copy(path_text(from)?, path_text(to)?))?;
    Ok(Value::Null)
}

/// ```typescript
/// makeTemporaryDirectory(prefix)
/// ```
pub fn make_temporary_directory(prefix: &Value) -> CoreResult<Value> {
    let prefix = prefix
        .as_str()
        .ok_or_else(|| JsError::type_error("prefix must be a string"))?;
    let directory = io_result(NodeFileSystem.make_temporary_directory(prefix))?;
    Ok(Value::String(directory))
}

/// ```typescript
/// remove(path)
/// ```
pub fn remove(path: &Value) -> CoreResult<Value> {
    io_result(NodeFileSystem.remove(path_text(path)?))?;
    Ok(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_and_writes_real_files() {
        let root = NodeFileSystem
            .make_temporary_directory("offing-node-fs-")
            .unwrap();
        let file = format!("{root}/nested/a.txt");
        NodeFileSystem.write_text(&file, "hello").unwrap();
        assert_eq!(NodeFileSystem.read_text(&file).unwrap(), "hello");
        assert_eq!(NodeFileSystem.size(&file).unwrap(), 5);
        assert_eq!(NodeFileSystem.stat(&file).unwrap().size, 5);
        assert!(NodeFileSystem.exists(&file).unwrap());
        NodeFileSystem.remove(&root).unwrap();
        assert!(!NodeFileSystem.exists(&file).unwrap());
        assert_eq!(read_text(&json!(file)).unwrap_or(Value::Null), Value::Null);
    }
}
