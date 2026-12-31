//! Port of `src/cache-paths.ts`.

use crate::port::required::{CoreResult, JsError};
use serde_json::Value;
use sha2::{Digest, Sha256};

fn env_value<'a>(env: Option<&'a Value>, key: &str) -> Option<&'a str> {
    env.and_then(|value| value.get(key)).and_then(Value::as_str)
}

fn join_path_with(left: &str, right: &str, separator: char) -> String {
    if left.is_empty() {
        right.to_owned()
    } else if right.is_empty() {
        left.to_owned()
    } else if left.ends_with('/') || left.ends_with('\\') {
        format!("{left}{right}")
    } else {
        format!("{left}{separator}{right}")
    }
}

fn join_path(left: &str, right: &str) -> String {
    join_path_with(left, right, std::path::MAIN_SEPARATOR)
}

fn default_home() -> String {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_default()
}

fn process_platform() -> &'static str {
    match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    }
}

/// Offing's own cache directory: `OFFING_DATA_DIR`, else the platform's cache directory.
pub fn default_cache_directory(
    env: Option<&Value>,
    platform: Option<&Value>,
    home: Option<&str>,
) -> CoreResult<String> {
    if let Some(directory) = env_value(env, "OFFING_DATA_DIR").filter(|value| !value.is_empty()) {
        return Ok(directory.to_owned());
    }
    let platform = match platform.and_then(Value::as_str) {
        Some(value) => value,
        None => process_platform(),
    };
    let home = home.map(str::to_owned).unwrap_or_else(default_home);
    Ok(if platform == "darwin" {
        join_path(&join_path(&join_path(&home, "Library"), "Caches"), "offing")
    } else if platform == "win32" {
        let local = env_value(env, "LOCALAPPDATA")
            .map(str::to_owned)
            .unwrap_or_else(|| join_path(&join_path(&home, "AppData"), "Local"));
        join_path(&join_path(&local, "offing"), "Cache")
    } else {
        let base = env_value(env, "XDG_CACHE_HOME")
            .map(str::to_owned)
            .unwrap_or_else(|| join_path(&home, ".cache"));
        join_path(&base, "offing")
    })
}

/// Where per-file scan cache data lives: `OFFING_CACHE_DIR`, else `scan-cache` inside Offing's cache directory.
pub fn default_scan_cache_directory(env: Option<&Value>) -> CoreResult<String> {
    if let Some(directory) = env_value(env, "OFFING_CACHE_DIR").filter(|value| !value.is_empty()) {
        return Ok(directory.to_owned());
    }
    Ok(join_path(
        &default_cache_directory(env, None, None)?,
        "scan-cache",
    ))
}

fn root_hash(root: &str) -> CoreResult<String> {
    let mut hasher = Sha256::new();
    hasher.update(root.as_bytes());
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

pub fn scan_manifest_file(directory: &str, root: &str) -> CoreResult<String> {
    let hash = root_hash(root)?;
    Ok(join_path(
        &join_path(directory, "scans"),
        &format!("{hash}.json"),
    ))
}

pub fn detector_manifest_directory(directory: &str, root: &str) -> CoreResult<String> {
    let hash = root_hash(root)?;
    Ok(join_path(&join_path(directory, "manifests"), &hash))
}

pub fn detector_manifest_file(
    directory: &str,
    root: &str,
    detector_id: &str,
) -> CoreResult<String> {
    let directory = detector_manifest_directory(directory, root)?;
    if detector_id.is_empty() {
        return Err(JsError::error("detector id must not be empty"));
    }
    Ok(join_path(&directory, &format!("{detector_id}.json")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn cache_directory_defaults_match_platforms() {
        let separator = std::path::MAIN_SEPARATOR;
        assert_eq!(
            default_cache_directory(
                Some(&json!({"OFFING_DATA_DIR": "/custom"})),
                None,
                Some("/home/me")
            )
            .unwrap(),
            "/custom"
        );
        assert_eq!(
            default_cache_directory(Some(&json!({})), Some(&json!("darwin")), Some("/Users/me"))
                .unwrap(),
            format!("/Users/me{separator}Library{separator}Caches{separator}offing")
        );
        assert_eq!(
            default_cache_directory(
                Some(&json!({"XDG_CACHE_HOME": "/xdg"})),
                Some(&json!("linux")),
                Some("/home/me")
            )
            .unwrap(),
            format!("/xdg{separator}offing")
        );
        assert_eq!(
            default_cache_directory(
                Some(&json!({"LOCALAPPDATA": "C:\\Users\\me\\AppData\\Local"})),
                Some(&json!("win32")),
                Some("C:\\Users\\me")
            )
            .unwrap(),
            format!("C:\\Users\\me\\AppData\\Local{separator}offing{separator}Cache")
        );
        assert_eq!(
            default_cache_directory(
                Some(&json!({"XDG_CACHE_HOME": ""})),
                Some(&json!("linux")),
                Some("/home/me")
            )
            .unwrap(),
            "offing"
        );
        assert_eq!(
            default_cache_directory(
                Some(&json!({"LOCALAPPDATA": ""})),
                Some(&json!("win32")),
                Some("C:\\Users\\me")
            )
            .unwrap(),
            format!("offing{separator}Cache")
        );
        assert_eq!(join_path_with("C:\\a", "b", '\\'), "C:\\a\\b");
    }

    #[test]
    fn manifest_paths_hash_the_root() {
        let separator = std::path::MAIN_SEPARATOR;
        let file = scan_manifest_file("/cache", "/repo").unwrap();
        assert!(file.starts_with(&format!("/cache{separator}scans{separator}")));
        assert!(file.ends_with(".json"));
        assert_eq!(
            detector_manifest_file("/cache", "/repo", "npm").unwrap(),
            format!(
                "/cache{separator}manifests{separator}{}{separator}npm.json",
                root_hash("/repo").unwrap()
            )
        );
    }
}
