//! Port of `src/source-files.ts`.

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde_json::{Map, Value};

use crate::port::node_file_system::NodeFileSystem;
use crate::port::required::{CoreResult, JsError};
use crate::types::{DirectoryEntry, FileStat, ScanFileSystem, SourceLanguage};

/// Directories that hold build output or a dependency checkout, never the repository's own source.
const IGNORED_DIRECTORIES: [&str; 13] = [
    ".git",
    ".hg",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    ".tox",
    ".venv",
    "build",
    "coverage",
    "dist",
    "node_modules",
    "target",
    "venv",
];

/// Source files above this size are left out of the walk: reading them costs more than it finds.
pub const MAXIMUM_FILE_BYTES: u64 = 1_000_000;

/// The language Offing reads a file as, from its extension, or undefined for files it does not read.
pub fn language_for(path: &str) -> CoreResult<Option<SourceLanguage>> {
    let extension = match path.rfind('.') {
        Some(index) => path[index..].to_lowercase(),
        None => return Ok(None),
    };
    Ok(match extension.as_str() {
        ".js" | ".jsx" | ".mjs" | ".cjs" => Some(SourceLanguage::Javascript),
        ".ts" | ".tsx" | ".mts" | ".cts" => Some(SourceLanguage::Typescript),
        ".py" => Some(SourceLanguage::Python),
        ".go" => Some(SourceLanguage::Go),
        ".rs" => Some(SourceLanguage::Rust),
        ".cs" => Some(SourceLanguage::Csharp),
        ".java" => Some(SourceLanguage::Java),
        ".kt" => Some(SourceLanguage::Kotlin),
        ".rb" | ".rake" | ".ru" => Some(SourceLanguage::Ruby),
        ".php" => Some(SourceLanguage::Php),
        ".swift" => Some(SourceLanguage::Swift),
        ".dart" => Some(SourceLanguage::Dart),
        ".json" => Some(SourceLanguage::Json),
        ".yaml" | ".yml" => Some(SourceLanguage::Yaml),
        ".toml" => Some(SourceLanguage::Toml),
        ".ini" | ".cfg" => Some(SourceLanguage::Ini),
        _ => None,
    })
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Number(number)) => number
            .as_f64()
            .is_some_and(|value| value != 0.0 && !value.is_nan()),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}

struct WalkFilter {
    languages: HashSet<String>,
    all: bool,
    stop_at_first: bool,
}

fn language_list(value: &Value) -> Option<Vec<String>> {
    match value {
        Value::String(text) => Some(vec![text.clone()]),
        Value::Array(items) => Some(
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect(),
        ),
        Value::Object(map) => Some(
            map.iter()
                .filter(|(_, enabled)| truthy(Some(enabled)))
                .map(|(language, _)| language.clone())
                .collect(),
        ),
        _ => None,
    }
}

fn walk_filter(wanted: &Value) -> WalkFilter {
    let mut filter = WalkFilter {
        languages: HashSet::new(),
        all: true,
        stop_at_first: false,
    };
    match wanted {
        Value::Null => {}
        Value::String(text) => {
            filter.all = false;
            filter.languages.insert(text.clone());
        }
        Value::Array(items) => {
            filter.all = false;
            for item in items.iter().filter_map(Value::as_str) {
                filter.languages.insert(item.to_owned());
            }
        }
        Value::Object(map) => {
            if map
                .get("stopAtFirst")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                filter.stop_at_first = true;
            }
            if let Some(include) = map.get("include").or_else(|| map.get("languages")) {
                if let Some(languages) = language_list(include) {
                    filter.all = false;
                    filter.languages.extend(languages);
                } else if let Some(Value::Bool(flag)) = Some(include) {
                    filter.all = *flag;
                }
            }
        }
        _ => {}
    }
    filter
}

impl WalkFilter {
    fn includes(&self, language: SourceLanguage) -> bool {
        self.all || self.languages.contains(language.as_str())
    }
}

fn resolve_root(root: &str) -> String {
    std::path::absolute(Path::new(root))
        .unwrap_or_else(|_| PathBuf::from(root))
        .to_string_lossy()
        .into_owned()
}

fn child_posix(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_owned()
    } else {
        format!("{prefix}/{name}")
    }
}

fn skipped_read(error: &std::io::Error) -> bool {
    if matches!(
        error.kind(),
        std::io::ErrorKind::NotFound
            | std::io::ErrorKind::PermissionDenied
            | std::io::ErrorKind::NotADirectory
    ) {
        return true;
    }
    matches!(error.raw_os_error(), Some(1 | 2 | 13 | 20))
}

fn walk(
    directory: &Path,
    prefix: &str,
    filter: &WalkFilter,
    file_system: &dyn ScanFileSystem,
    output: &mut Vec<Value>,
    stopped: &mut bool,
) -> CoreResult<()> {
    let directory_text = directory.to_string_lossy().into_owned();
    let entries = match file_system.read_directory(&directory_text) {
        Ok(entries) => entries,
        Err(error) if skipped_read(&error) => return Ok(()),
        Err(error) => return Err(JsError::error(error.to_string())),
    };
    for entry in entries {
        if *stopped {
            return Ok(());
        }
        if entry.is_directory {
            if IGNORED_DIRECTORIES.contains(&entry.name.as_str()) {
                continue;
            }
            let child = directory.join(&entry.name);
            let child_prefix = child_posix(prefix, &entry.name);
            walk(&child, &child_prefix, filter, file_system, output, stopped)?;
            continue;
        }
        if !entry.is_file {
            continue;
        }
        let Some(language) = language_for(&entry.name)? else {
            continue;
        };
        if !filter.includes(language) {
            continue;
        }
        let path = directory.join(&entry.name);
        let path_text = path.to_string_lossy().into_owned();
        let size = file_system
            .size(&path_text)
            .map_err(|error| JsError::error(error.to_string()))?;
        if size > MAXIMUM_FILE_BYTES {
            continue;
        }
        let mut file = Map::new();
        file.insert("absolutePath".into(), Value::String(path_text));
        file.insert(
            "path".into(),
            Value::String(child_posix(prefix, &entry.name)),
        );
        file.insert(
            "language".into(),
            Value::String(language.as_str().to_owned()),
        );
        output.push(Value::Object(file));
        if filter.stop_at_first {
            *stopped = true;
            return Ok(());
        }
    }
    Ok(())
}

fn entries_with_fs(
    root: &str,
    wanted: &Value,
    file_system: &dyn ScanFileSystem,
) -> CoreResult<Vec<Value>> {
    let filter = walk_filter(wanted);
    let mut output = Vec::new();
    let mut stopped = false;
    let resolved = resolve_root(root);
    walk(
        Path::new(&resolved),
        "",
        &filter,
        file_system,
        &mut output,
        &mut stopped,
    )?;
    Ok(output)
}

pub(crate) struct MemoryFileSystem {
    files: RefCell<IndexMap<String, String>>,
}

fn normalize_memory_path(path: &str) -> String {
    let mut normalized = path.replace('\\', "/");
    if normalized.len() >= 2 {
        let bytes = normalized.as_bytes();
        if bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            normalized = normalized[2..].to_owned();
        }
    }
    if normalized.len() > 1 {
        let trimmed = normalized.trim_end_matches('/');
        normalized = if trimmed.is_empty() {
            "/".to_owned()
        } else {
            trimmed.to_owned()
        };
    }
    normalized
}

impl MemoryFileSystem {
    pub(crate) fn from_value(value: &Value) -> Option<Self> {
        let map = match value {
            Value::Object(map) if map.len() == 1 && map.contains_key("files") => {
                map.get("files")?.as_object()?
            }
            Value::Object(map) => map,
            _ => return None,
        };
        let mut files = IndexMap::new();
        for (key, item) in map {
            let text = item.as_str()?;
            files.insert(normalize_memory_path(key), text.to_owned());
        }
        Some(Self {
            files: RefCell::new(files),
        })
    }

    fn lookup(&self, path: &str) -> Option<String> {
        let key = normalize_memory_path(path);
        self.files.borrow().get(&key).cloned()
    }
}

impl ScanFileSystem for MemoryFileSystem {
    fn read_directory(&self, path: &str) -> std::io::Result<Vec<DirectoryEntry>> {
        let directory = normalize_memory_path(path);
        let prefix = if directory == "/" {
            "/".to_owned()
        } else if directory.is_empty() {
            String::new()
        } else {
            format!("{directory}/")
        };
        let mut children: IndexMap<String, bool> = IndexMap::new();
        for file in self.files.borrow().keys() {
            let Some(rest) = file.strip_prefix(&prefix) else {
                continue;
            };
            if rest.is_empty() {
                continue;
            }
            match rest.split_once('/') {
                Some((name, _)) => {
                    children.entry(name.to_owned()).or_insert(true);
                }
                None => {
                    children.entry(rest.to_owned()).or_insert(false);
                }
            }
        }
        Ok(children
            .into_iter()
            .map(|(name, is_directory)| DirectoryEntry {
                name,
                is_directory,
                is_file: !is_directory,
            })
            .collect())
    }

    fn read_bytes(&self, path: &str) -> std::io::Result<Vec<u8>> {
        self.lookup(path)
            .map(|text| text.into_bytes())
            .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))
    }

    fn read_text(&self, path: &str) -> std::io::Result<String> {
        self.lookup(path)
            .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))
    }

    fn size(&self, path: &str) -> std::io::Result<u64> {
        self.lookup(path)
            .map(|text| text.len() as u64)
            .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))
    }

    fn stat(&self, path: &str) -> std::io::Result<FileStat> {
        self.lookup(path)
            .map(|text| FileStat {
                size: text.len() as u64,
                mtime_ms: 0.0,
            })
            .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))
    }

    fn exists(&self, path: &str) -> std::io::Result<bool> {
        Ok(self
            .files
            .borrow()
            .contains_key(&normalize_memory_path(path)))
    }

    fn real_path(&self, path: &str) -> std::io::Result<String> {
        Ok(path.to_owned())
    }

    fn write_text(&self, path: &str, content: &str) -> std::io::Result<()> {
        self.files
            .borrow_mut()
            .insert(normalize_memory_path(path), content.to_owned());
        Ok(())
    }

    fn write_text_atomically(&self, path: &str, content: &str) -> std::io::Result<()> {
        self.write_text(path, content)
    }

    fn copy(&self, from: &str, to: &str) -> std::io::Result<()> {
        let content = self.read_text(from)?;
        self.write_text(to, &content)
    }

    fn make_temporary_directory(&self, _prefix: &str) -> std::io::Result<String> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "not supported by the in-memory file system",
        ))
    }

    fn remove(&self, path: &str) -> std::io::Result<()> {
        let key = normalize_memory_path(path);
        let mut files = self.files.borrow_mut();
        files.shift_remove(&key);
        let prefix = format!("{key}/");
        let nested: Vec<String> = files
            .keys()
            .filter(|candidate| candidate.starts_with(&prefix))
            .cloned()
            .collect();
        for candidate in nested {
            files.shift_remove(&candidate);
        }
        Ok(())
    }
}
fn with_file_system<T>(
    file_system: Option<&Value>,
    run: impl FnOnce(&dyn ScanFileSystem) -> CoreResult<T>,
) -> CoreResult<T> {
    let node = NodeFileSystem;
    match file_system.and_then(MemoryFileSystem::from_value) {
        Some(memory) => run(&memory),
        None => run(&node),
    }
}

/// ```typescript
/// sourceFileEntries(root: string, wanted: SourceFileWalk, fileSystem: ScanFileSystem = nodeFileSystem): AsyncGenerator<SourceFile>
/// ```
pub fn source_file_entries(
    root: &str,
    wanted: &Value,
    file_system: Option<&Value>,
) -> CoreResult<Value> {
    with_file_system(file_system, |fs| {
        Ok(Value::Array(entries_with_fs(root, wanted, fs)?))
    })
}

/// Every source file under `root` in a language the caller asked for, with repository-relative paths.
pub fn source_files(
    root: &str,
    wanted: &Value,
    file_system: Option<&Value>,
) -> CoreResult<Vec<Value>> {
    with_file_system(file_system, |fs| entries_with_fs(root, wanted, fs))
}

/// True when the repository has at least one file in this language, using the same traversal as usage analysis.
pub fn has_source_files(
    root: &str,
    language: &SourceLanguage,
    file_system: Option<&Value>,
) -> CoreResult<bool> {
    let wanted = serde_json::json!({
        "include": [language.as_str()],
        "stopAtFirst": true
    });
    with_file_system(file_system, |fs| {
        Ok(!entries_with_fs(root, &wanted, fs)?.is_empty())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maps_extensions_and_walks_nested_files() {
        assert_eq!(
            language_for("app.JSX").unwrap(),
            Some(SourceLanguage::Javascript)
        );
        assert_eq!(
            language_for("config.INI").unwrap(),
            Some(SourceLanguage::Ini)
        );
        assert_eq!(language_for("archive.tar.gz").unwrap(), None);
        let fs = json!({
            "/repo/src/a.py": "import x\n",
            "/repo/notes.txt": "x",
            "/repo/node_modules/b.py": "x"
        });
        let found = source_files("/repo", &json!({"include": ["python"]}), Some(&fs)).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0]["path"], "src/a.py");
        assert_eq!(found[0]["language"], "python");
        let memory = MemoryFileSystem::from_value(&fs).unwrap();
        assert_eq!(
            memory.read_text("C:\\repo\\src\\a.py").unwrap(),
            "import x\n"
        );
        assert_eq!(
            memory.read_text("/repo/missing.py").unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
        memory.write_text("/repo/src/b.py", "b").unwrap();
        assert_eq!(memory.read_text("/repo/src/b.py").unwrap(), "b");
        memory.remove("/repo/src").unwrap();
        assert!(!memory.exists("/repo/src/b.py").unwrap());
    }
}
