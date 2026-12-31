//! Port of `src/scan-cache.ts`.

use std::cell::RefCell;
use std::collections::HashMap;

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use velella_ebb::validate::js::{parse as js_parse, stringify};

use crate::port::cache_paths::{
    default_scan_cache_directory, detector_manifest_file, scan_manifest_file,
};
use crate::port::node_file_system::NodeFileSystem;
use crate::port::paths::to_posix_path;
use crate::port::required::{CoreResult, JsError, js_string};
use crate::port::source_files::MemoryFileSystem;
use crate::types::ScanFileSystem;

fn process_env() -> Value {
    let mut map = Map::new();
    for (key, value) in std::env::vars() {
        map.insert(key, Value::String(value));
    }
    Value::Object(map)
}

fn default_directory() -> CoreResult<String> {
    default_scan_cache_directory(Some(&process_env()))
}

fn content_bytes(content: &Value) -> CoreResult<Vec<u8>> {
    match content {
        Value::String(text) => Ok(text.as_bytes().to_vec()),
        Value::Array(items) => {
            let mut bytes = Vec::with_capacity(items.len());
            for item in items {
                let byte = item
                    .as_u64()
                    .filter(|byte| *byte <= 255)
                    .ok_or_else(|| JsError::type_error("content bytes must be numbers 0 to 255"))?;
                bytes.push(byte as u8);
            }
            Ok(bytes)
        }
        Value::Object(map) => {
            if let Some(Value::Array(items)) = map.get("data") {
                return content_bytes(&Value::Array(items.clone()));
            }
            let mut entries: Vec<(u64, u8)> = Vec::new();
            for (key, item) in map {
                let index: u64 = key
                    .parse()
                    .map_err(|_| JsError::type_error("content must be a string or byte array"))?;
                let byte = item
                    .as_u64()
                    .filter(|byte| *byte <= 255)
                    .ok_or_else(|| JsError::type_error("content bytes must be numbers 0 to 255"))?;
                entries.push((index, byte as u8));
            }
            entries.sort_by_key(|(index, _)| *index);
            Ok(entries.into_iter().map(|(_, byte)| byte).collect())
        }
        _ => Err(JsError::type_error(
            "content must be a string or Uint8Array",
        )),
    }
}

/// Computes the SHA-256 digest of file content.
pub fn compute_file_hash(content: &Value) -> CoreResult<String> {
    let bytes = content_bytes(content)?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// Computes a cache key based on file content hash, detector version, and data version.
pub fn compute_cache_key(input: &Value) -> CoreResult<String> {
    let file_path = js_string(input.get("filePath"));
    let posix = to_posix_path(&file_path, None)?;
    let text = format!(
        "{}:{}:{}:{posix}:{}",
        js_string(input.get("detectorId")),
        js_string(input.get("detectorVersion")),
        js_string(input.get("dataVersion")),
        js_string(input.get("fileHash"))
    );
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

fn join_path(parts: &[&str]) -> String {
    let mut path = std::path::PathBuf::new();
    for part in parts {
        path.push(part);
    }
    path.to_string_lossy().into_owned()
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn same_option(left: Option<&Value>, right: Option<&Value>) -> bool {
    match (left, right) {
        (Some(Value::Number(left)), Some(Value::Number(right))) => left.as_f64() == right.as_f64(),
        (left, right) => left == right,
    }
}

/// A persistent cache of per-file detector results and manifests.
pub struct ScanCache {
    pub directory: String,
    memory_entries: HashMap<String, Value>,
    memory_manifests: HashMap<String, Value>,
    memory_scan_manifests: HashMap<String, Value>,
    file_system: Box<dyn ScanFileSystem>,
}

impl ScanCache {
    pub fn new(directory: String) -> Self {
        Self::with_file_system(directory, None)
    }

    fn with_file_system(directory: String, file_system: Option<&Value>) -> Self {
        let file_system: Box<dyn ScanFileSystem> =
            match file_system.and_then(MemoryFileSystem::from_value) {
                Some(memory) => Box::new(memory),
                None => Box::new(NodeFileSystem),
            };
        Self {
            directory,
            memory_entries: HashMap::new(),
            memory_manifests: HashMap::new(),
            memory_scan_manifests: HashMap::new(),
            file_system,
        }
    }

    pub fn entry_path(&self, key: &str) -> String {
        join_path(&[&self.directory, "entries", &format!("{key}.json")])
    }

    pub fn manifest_path(&self, root: &str, detector_id: &str) -> CoreResult<String> {
        detector_manifest_file(&self.directory, root, detector_id)
    }

    pub fn scan_manifest_path(&self, root: &str) -> CoreResult<String> {
        scan_manifest_file(&self.directory, root)
    }

    pub fn get(&mut self, input: &Value) -> CoreResult<Option<Value>> {
        let key = compute_cache_key(input)?;
        if let Some(in_memory) = self.memory_entries.get(&key) {
            return Ok(Some(in_memory.clone()));
        }
        let file = self.entry_path(&key);
        let Ok(raw) = self.file_system.read_text(&file) else {
            return Ok(None);
        };
        let Ok(Value::Object(parsed)) = js_parse(&raw) else {
            return Ok(None);
        };
        let parsed_value = Value::Object(parsed);
        let input_path = text(input, "filePath");
        let parsed_path = text(&parsed_value, "filePath");
        let paths_match = match (
            to_posix_path(input_path, None),
            to_posix_path(parsed_path, None),
        ) {
            (Ok(left), Ok(right)) => left == right,
            _ => false,
        };
        let matches = same_option(parsed_value.get("fileHash"), input.get("fileHash"))
            && same_option(
                parsed_value.get("detectorVersion"),
                input.get("detectorVersion"),
            )
            && same_option(parsed_value.get("dataVersion"), input.get("dataVersion"))
            && same_option(parsed_value.get("detectorId"), input.get("detectorId"))
            && paths_match;
        if matches {
            self.memory_entries.insert(key, parsed_value.clone());
            return Ok(Some(parsed_value));
        }
        Ok(None)
    }

    pub fn set(&mut self, entry: &Value) -> CoreResult<()> {
        let key = compute_cache_key(entry)?;
        self.memory_entries.insert(key.clone(), entry.clone());
        let file = self.entry_path(&key);
        let _ = self
            .file_system
            .write_text_atomically(&file, &stringify(entry, 0));
        Ok(())
    }

    pub fn invalidate(&mut self, input: &Value) -> CoreResult<()> {
        let key = compute_cache_key(input)?;
        self.memory_entries.remove(&key);
        let file = self.entry_path(&key);
        let _ = self.file_system.remove(&file);
        Ok(())
    }

    pub fn get_detector_manifest(
        &mut self,
        root: &str,
        detector_id: &str,
        detector_version: &str,
        data_version: &str,
    ) -> CoreResult<Option<Value>> {
        let memory_key = format!("{root}:{detector_id}");
        if let Some(cached) = self.memory_manifests.get(&memory_key) {
            if text(cached, "detectorVersion") == detector_version
                && text(cached, "dataVersion") == data_version
            {
                return Ok(Some(cached.clone()));
            }
            self.memory_manifests.remove(&memory_key);
            return Ok(None);
        }
        let file = self.manifest_path(root, detector_id)?;
        let Ok(raw) = self.file_system.read_text(&file) else {
            return Ok(None);
        };
        let Ok(Value::Object(parsed)) = js_parse(&raw) else {
            return Ok(None);
        };
        let parsed_value = Value::Object(parsed);
        if text(&parsed_value, "detectorId") == detector_id
            && text(&parsed_value, "detectorVersion") == detector_version
            && text(&parsed_value, "dataVersion") == data_version
        {
            self.memory_manifests
                .insert(memory_key, parsed_value.clone());
            return Ok(Some(parsed_value));
        }
        Ok(None)
    }

    pub fn set_detector_manifest(&mut self, root: &str, manifest: &Value) -> CoreResult<()> {
        let detector_id = text(manifest, "detectorId");
        let memory_key = format!("{root}:{detector_id}");
        self.memory_manifests.insert(memory_key, manifest.clone());
        let file = self.manifest_path(root, detector_id)?;
        let _ = self
            .file_system
            .write_text_atomically(&file, &stringify(manifest, 0));
        Ok(())
    }

    pub fn get_scan_manifest(&mut self, root: &str) -> CoreResult<Option<Value>> {
        if let Some(cached) = self.memory_scan_manifests.get(root) {
            return Ok(Some(cached.clone()));
        }
        let file = self.scan_manifest_path(root)?;
        let Ok(raw) = self.file_system.read_text(&file) else {
            return Ok(None);
        };
        let Ok(Value::Object(parsed)) = js_parse(&raw) else {
            return Ok(None);
        };
        let parsed_value = Value::Object(parsed);
        if text(&parsed_value, "root") == root {
            self.memory_scan_manifests
                .insert(root.to_owned(), parsed_value.clone());
            return Ok(Some(parsed_value));
        }
        Ok(None)
    }

    pub fn set_scan_manifest(&mut self, manifest: &Value) -> CoreResult<()> {
        let root = text(manifest, "root").to_owned();
        self.memory_scan_manifests
            .insert(root.clone(), manifest.clone());
        let file = self.scan_manifest_path(&root)?;
        let _ = self
            .file_system
            .write_text_atomically(&file, &stringify(manifest, 0));
        Ok(())
    }

    pub fn clear(&mut self) -> CoreResult<()> {
        self.memory_entries.clear();
        self.memory_manifests.clear();
        self.memory_scan_manifests.clear();
        let _ = self.file_system.remove(&self.directory);
        Ok(())
    }
}

thread_local! {
    static ACTIVE: RefCell<Option<ScanCache>> = const { RefCell::new(None) };
}

fn with_cache<T>(run: impl FnOnce(&mut ScanCache) -> CoreResult<T>) -> CoreResult<T> {
    ACTIVE.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            *slot = Some(ScanCache::new(default_directory()?));
        }
        run(slot.as_mut().expect("cache initialised"))
    })
}

fn active_directory() -> CoreResult<String> {
    ACTIVE.with(|cell| {
        if let Some(cache) = cell.borrow().as_ref() {
            Ok(cache.directory.clone())
        } else {
            default_directory()
        }
    })
}

/// ```typescript
/// new(directory: string = defaultScanCacheDirectory(), fileSystem: ScanFileSystem = nodeFileSystem)
/// ```
pub fn scan_cache_new(directory: Option<&str>, file_system: Option<&Value>) -> CoreResult<Value> {
    let directory = match directory {
        Some(directory) => directory.to_owned(),
        None => default_directory()?,
    };
    let cache = ScanCache::with_file_system(directory.clone(), file_system);
    let result = Value::Object(Map::from_iter([
        ("directory".into(), Value::String(directory)),
        ("memoryEntries".into(), Value::Object(Map::new())),
        ("memoryManifests".into(), Value::Object(Map::new())),
        ("memoryScanManifests".into(), Value::Object(Map::new())),
        (
            "fileSystem".into(),
            file_system
                .cloned()
                .unwrap_or_else(|| Value::Object(Map::new())),
        ),
    ]));
    ACTIVE.with(|cell| {
        *cell.borrow_mut() = Some(cache);
    });
    Ok(result)
}

/// ```typescript
/// entryPath(key: string): string
/// ```
pub fn scan_cache_entry_path(key: &str) -> CoreResult<String> {
    let directory = active_directory()?;
    Ok(join_path(&[&directory, "entries", &format!("{key}.json")]))
}

/// ```typescript
/// manifestPath(root: string, detectorId: string): string
/// ```
pub fn scan_cache_manifest_path(root: &str, detector_id: &str) -> CoreResult<String> {
    let directory = active_directory()?;
    detector_manifest_file(&directory, root, detector_id)
}

/// ```typescript
/// scanManifestPath(root: string): string
/// ```
pub fn scan_cache_scan_manifest_path(root: &str) -> CoreResult<String> {
    let directory = active_directory()?;
    scan_manifest_file(&directory, root)
}

/// ```typescript
/// get(input: ScanCacheKeyInput): Promise<ScanCacheEntry | undefined>
/// ```
pub fn scan_cache_get(input: &Value) -> CoreResult<Option<Value>> {
    with_cache(|cache| cache.get(input))
}

/// ```typescript
/// set(entry: ScanCacheEntry): Promise<void>
/// ```
pub fn scan_cache_set(entry: &Value) -> CoreResult<()> {
    with_cache(|cache| cache.set(entry))
}

/// ```typescript
/// invalidate(input: ScanCacheKeyInput): Promise<void>
/// ```
pub fn scan_cache_invalidate(input: &Value) -> CoreResult<()> {
    with_cache(|cache| cache.invalidate(input))
}

/// ```typescript
/// getDetectorManifest(root: string, detectorId: string, detectorVersion: string, dataVersion: string): Promise<DetectorManifest | undefined>
/// ```
pub fn scan_cache_get_detector_manifest(
    root: &str,
    detector_id: &str,
    detector_version: &str,
    data_version: &str,
) -> CoreResult<Option<Value>> {
    with_cache(|cache| {
        cache.get_detector_manifest(root, detector_id, detector_version, data_version)
    })
}

/// ```typescript
/// setDetectorManifest(root: string, manifest: DetectorManifest): Promise<void>
/// ```
pub fn scan_cache_set_detector_manifest(root: &str, manifest: &Value) -> CoreResult<()> {
    with_cache(|cache| cache.set_detector_manifest(root, manifest))
}

/// ```typescript
/// getScanManifest(root: string): Promise<ScanManifest | undefined>
/// ```
pub fn scan_cache_get_scan_manifest(root: &str) -> CoreResult<Option<Value>> {
    with_cache(|cache| cache.get_scan_manifest(root))
}

/// ```typescript
/// setScanManifest(manifest: ScanManifest): Promise<void>
/// ```
pub fn scan_cache_set_scan_manifest(manifest: &Value) -> CoreResult<()> {
    with_cache(|cache| cache.set_scan_manifest(manifest))
}

/// ```typescript
/// clear(): Promise<void>
/// ```
pub fn scan_cache_clear() -> CoreResult<()> {
    with_cache(|cache| cache.clear())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn hashes_keys_and_round_trips_entries() {
        let hash = compute_file_hash(&json!("{\"name\": \"test\"}")).unwrap();
        assert_eq!(hash.len(), 64);
        let key_input = json!({
            "filePath": "a\\b.json", "fileHash": hash,
            "detectorId": "npm", "detectorVersion": "1.0.0", "dataVersion": "2026.10.01"
        });
        let key_a = compute_cache_key(&key_input).unwrap();
        let key_b = compute_cache_key(&key_input).unwrap();
        assert_eq!(key_a, key_b);
        let dir = NodeFileSystem
            .make_temporary_directory("offing-cache-")
            .unwrap();
        let mut cache = ScanCache::new(dir.clone());
        let entry = json!({
            "filePath": "index.js", "fileHash": compute_file_hash(&json!("hi")).unwrap(),
            "detectorId": "d", "detectorVersion": "1", "dataVersion": "2",
            "findings": [], "unclassified": []
        });
        cache.set(&entry).unwrap();
        assert_eq!(cache.get(&entry).unwrap(), Some(entry.clone()));
        cache.invalidate(&entry).unwrap();
        assert_eq!(cache.get(&entry).unwrap(), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reads_entries_from_an_injected_file_system() {
        let entry = json!({
            "filePath": "index.js",
            "fileHash": compute_file_hash(&json!("hi")).unwrap(),
            "detectorId": "d",
            "detectorVersion": "1",
            "dataVersion": "2",
            "findings": [],
            "unclassified": []
        });
        let key = compute_cache_key(&entry).unwrap();
        let path = format!("memory-cache/entries/{key}.json");
        let files = json!({ path: serde_json::to_string(&entry).unwrap() });
        scan_cache_new(Some("memory-cache"), Some(&json!({"files": files}))).unwrap();
        assert_eq!(scan_cache_get(&entry).unwrap(), Some(entry));
        scan_cache_clear().unwrap();
    }
}
