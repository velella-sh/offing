//! Port of `src/fleet/cache.ts`.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::port::required::{CoreResult, JsError};

fn random_token() -> String {
    // Node's randomUUID is only used for an unguessable temporary name.
    use std::sync::atomic::{AtomicU64, Ordering};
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

/// ```typescript
/// fleetCacheKey(parts: readonly string[]): string
/// ```
pub fn fleet_cache_key(parts: &[String]) -> CoreResult<String> {
    let serialized = serde_json::to_string(&Value::Array(
        parts.iter().cloned().map(Value::String).collect(),
    ))
    .map_err(|error| JsError::error(error.to_string()))?;
    Ok(format!("{:x}", Sha256::digest(serialized.as_bytes())))
}

fn is_severity(value: &Value) -> bool {
    matches!(
        value.as_str(),
        Some("info" | "low" | "medium" | "high" | "critical")
    )
}

fn is_finding(value: &Value) -> bool {
    let Some(entry) = value.as_object() else {
        return false;
    };
    if !entry.get("ruleId").is_some_and(Value::is_string) {
        return false;
    }
    if !entry.get("severity").is_some_and(is_severity) {
        return false;
    }
    match entry.get("deadline") {
        None => true,
        Some(Value::String(deadline)) => {
            let bytes = deadline.as_bytes();
            bytes.len() == 10
                && bytes[4] == b'-'
                && bytes[7] == b'-'
                && bytes
                    .iter()
                    .enumerate()
                    .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
        }
        Some(_) => false,
    }
}

/// ```typescript
/// readFleetCache(cache: string, key: string): Promise<RollupFinding[] | undefined>
/// ```
pub fn read_fleet_cache(cache: &str, key: &str) -> CoreResult<Option<Vec<Value>>> {
    let path = Path::new(cache).join(format!("{key}.json"));
    let Ok(bytes) = fs::read(path) else {
        return Ok(None);
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(None);
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return Ok(None);
    };
    let Some(entries) = value.as_array() else {
        return Ok(None);
    };
    if entries.iter().all(is_finding) {
        Ok(Some(entries.clone()))
    } else {
        Ok(None)
    }
}

/// ```typescript
/// writeFleetCache(cache: string, key: string, findings: readonly RollupFinding[]): Promise<void>
/// ```
pub fn write_fleet_cache(cache: &str, key: &str, findings: &[Value]) -> CoreResult<()> {
    let temporary = Path::new(cache).join(format!("{key}-{}.tmp", random_token()));
    create_private_dir(Path::new(cache))?;
    let result = (|| -> CoreResult<()> {
        let serialized = serde_json::to_string(&Value::Array(findings.to_vec()))
            .map_err(|error| JsError::error(error.to_string()))?;
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&temporary)
            .map_err(|error| JsError::error(error.to_string()))?;
        file.write_all(serialized.as_bytes())
            .map_err(|error| JsError::error(error.to_string()))?;
        fs::rename(&temporary, Path::new(cache).join(format!("{key}.json")))
            .map_err(|error| JsError::error(error.to_string()))?;
        Ok(())
    })();
    let _ = fs::remove_file(&temporary);
    result
}

fn create_private_dir(path: &Path) -> CoreResult<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .create(path)
        .map_err(|error| JsError::error(error.to_string()))
}
