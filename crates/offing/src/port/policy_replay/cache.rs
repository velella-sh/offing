//! Port of `src/policy-replay/cache.ts`.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::port::offing_error::js_join;
use crate::port::required::{CoreResult, JsError};

pub trait ReplayScanCache<Scan> {
    fn get(&self, key: &str) -> Option<Scan>;
    fn set(&self, key: &str, value: &Scan);
}

fn random_uuid() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::SeqCst);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let mut hasher = Sha256::new();
    hasher.update(std::process::id().to_le_bytes());
    hasher.update(nanos.to_le_bytes());
    hasher.update(count.to_le_bytes());
    let digest = format!("{:x}", hasher.finalize());
    format!(
        "{}-{}-{}-{}-{}",
        &digest[..8],
        &digest[8..12],
        &digest[12..16],
        &digest[16..20],
        &digest[20..32]
    )
}

fn json_field(value: &Value, key: &str) -> Value {
    match value.get(key) {
        None | Some(Value::Null) => Value::Null,
        Some(field) => field.clone(),
    }
}

fn json_key(revisions: &Value, provenance: &Value) -> CoreResult<String> {
    let fields = [
        Value::String("offing-replay-scan-v1".into()),
        json_field(revisions, "base"),
        json_field(revisions, "head"),
        json_field(provenance, "evaluatedAt"),
        json_field(provenance, "engineVersion"),
        json_field(provenance, "ebbDataVersion"),
        json_field(provenance, "scanConfigDigest"),
        json_field(provenance, "baselineDigest"),
        json_field(provenance, "policyDigest"),
    ];
    serde_json::to_string(&Value::Array(fields.to_vec()))
        .map_err(|error| JsError::error(error.to_string()))
}

/// ```typescript
/// replayScanKey(revisions: ReplayRevisions, provenance: ReplayProvenance): string
/// ```
pub fn replay_scan_key(revisions: &Value, provenance: &Value) -> CoreResult<String> {
    json_key(revisions, provenance)
}

/// The same key for already typed revisions.
pub fn replay_scan_key_parts(base: &str, head: &str, provenance: &Value) -> CoreResult<String> {
    let revisions = Value::Object(Map::from_iter([
        ("base".to_owned(), Value::String(base.to_owned())),
        ("head".to_owned(), Value::String(head.to_owned())),
    ]));
    json_key(&revisions, provenance)
}

pub struct DiskReplayCache<Scan> {
    directory: String,
    decode: Box<dyn Fn(Value) -> Option<Scan> + Send + Sync>,
}

impl<Scan> DiskReplayCache<Scan> {
    pub fn new(
        directory: impl Into<String>,
        decode: impl Fn(Value) -> Option<Scan> + Send + Sync + 'static,
    ) -> Self {
        Self {
            directory: directory.into(),
            decode: Box::new(decode),
        }
    }

    pub fn file(&self, key: &str) -> String {
        let digest = format!("{:x}", Sha256::digest(key.as_bytes()));
        let name = format!("{digest}.json");
        js_join(&[&self.directory, &name])
    }

    pub fn get(&self, key: &str) -> Option<Scan> {
        let bytes = fs::read(self.file(key)).ok()?;
        let text = String::from_utf8_lossy(&bytes);
        let value: Value = serde_json::from_str(&text).ok()?;
        (self.decode)(value)
    }

    pub fn set(&self, key: &str, value: &Scan)
    where
        Scan: Serialize,
    {
        let file = self.file(key);
        let temporary = format!("{file}.{}.tmp", random_uuid());
        let serialized = match serde_json::to_string(value) {
            Ok(serialized) => serialized,
            Err(_) => return,
        };
        let result = (|| -> std::io::Result<()> {
            let mut builder = DirBuilder::new();
            builder.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            builder.create(&self.directory)?;
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut handle = options.open(&temporary)?;
            handle.write_all(serialized.as_bytes())?;
            fs::rename(&temporary, &file)
        })();
        if result.is_err() {
            let _ = fs::remove_file(Path::new(&temporary));
        }
    }
}

impl<Scan: Serialize> ReplayScanCache<Scan> for DiskReplayCache<Scan> {
    fn get(&self, key: &str) -> Option<Scan> {
        DiskReplayCache::get(self, key)
    }

    fn set(&self, key: &str, value: &Scan) {
        DiskReplayCache::set(self, key, value)
    }
}

/// ```typescript
/// diskReplayCache<Scan>(directory: string, valid: (value: unknown) => value is Scan): ReplayScanCache<Scan>
/// ```
pub fn disk_replay_cache(
    directory: &str,
    valid: impl Fn(&Value) -> bool + Send + Sync + 'static,
) -> DiskReplayCache<Value> {
    DiskReplayCache::new(directory.to_owned(), move |value| {
        if valid(&value) { Some(value) } else { None }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::node_file_system::NodeFileSystem;
    use crate::types::ScanFileSystem;
    use serde_json::json;

    #[test]
    fn scan_key_matches_typescript_array_stringify() {
        let revisions = json!({
            "base": "a".repeat(40),
            "head": "b".repeat(40),
        });
        let provenance = json!({
            "evaluatedAt": "2026-12-28T00:00:00Z",
            "engineVersion": "0.1.9",
            "ebbDataVersion": "ebb",
            "scanConfigDigest": "cfg",
            "selection": {"kind": "local", "tip": "b".repeat(40), "last": 5},
        });
        let key = replay_scan_key(&revisions, &provenance).unwrap();
        assert_eq!(
            key,
            format!(
                "[\"offing-replay-scan-v1\",\"{}\",\"{}\",\"2026-12-28T00:00:00Z\",\"0.1.9\",\"ebb\",\"cfg\",null,null]",
                "a".repeat(40),
                "b".repeat(40)
            )
        );
    }

    #[test]
    fn disk_cache_round_trips_and_skips_invalid_or_missing_files() {
        let root = NodeFileSystem
            .make_temporary_directory("offing-replay-cache-test-")
            .unwrap();
        let cache = disk_replay_cache(&root, |value| value.get("score").is_some());
        let key = "sample-key";
        assert_eq!(cache.get(key), None);
        cache.set(key, &json!({"score": 7}));
        assert_eq!(cache.get(key), Some(json!({"score": 7})));
        let expected = Path::new(&root)
            .join(format!("{:x}.json", Sha256::digest(key.as_bytes())))
            .to_string_lossy()
            .into_owned();
        assert_eq!(cache.file(key), expected);
        fs::write(cache.file("invalid"), "{\"other\":1}").unwrap();
        assert_eq!(cache.get("invalid"), None);
        fs::write(cache.file("broken"), "{bad").unwrap();
        assert_eq!(cache.get("broken"), None);
        let _ = fs::remove_dir_all(&root);
    }
}
