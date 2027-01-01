//! Port of `src/detectors/npm/lockfiles/bun-lock.ts`.

use crate::port::detectors::npm::lockfiles::shared::{
    LockData, add_edges, add_resolved, js_object_entries,
};
use crate::port::detectors::npm::semver_shim;
use crate::port::detectors::package_support::replace_lone_surrogates;
use crate::port::jsonc::strip_jsonc;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

static PEER_SUFFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(.+\)$").expect("peer suffix"));

fn package_from_bun_descriptor(raw_key: &str) -> Option<(String, String)> {
    let key = PEER_SUFFIX.replace(raw_key, "").into_owned();
    let separator = key.rfind('@')?;
    if separator == 0 {
        return None;
    }
    let mut name = key[..separator].to_owned();
    let mut version = key[separator + 1..].to_owned();
    if let Some(index) = name.find("@npm:") {
        name = name[index + 5..].to_owned();
    } else if let Some(rest) = name.strip_prefix("npm:") {
        name = rest.to_owned();
    }
    if let Some(rest) = version.strip_prefix("npm:") {
        version = rest.to_owned();
    }
    semver_shim::valid(&version)?;
    Some((name, version))
}

pub fn parse_bun_lock(contents: &str, data: &mut LockData) {
    let Ok(stripped) = strip_jsonc(contents) else {
        return;
    };
    let normalized = replace_lone_surrogates(&stripped);
    let Ok(lock) = serde_json::from_str::<Value>(&normalized) else {
        return;
    };
    let Some(lock) = lock.as_object() else {
        return;
    };
    let Some(packages) = lock
        .get("packages")
        .filter(|value| matches!(value, Value::Object(_) | Value::Array(_)))
    else {
        return;
    };
    for (key, entry) in js_object_entries(Some(packages)) {
        let Some(entries) = entry.as_array() else {
            continue;
        };
        if entries.is_empty() {
            continue;
        }
        let descriptor = entries.first().and_then(Value::as_str).unwrap_or("");
        let Some((name, version)) =
            package_from_bun_descriptor(descriptor).or_else(|| package_from_bun_descriptor(&key))
        else {
            continue;
        };
        add_resolved(&mut data.versions, &name, &Value::String(version));
        let meta = entries[1..]
            .iter()
            .find(|item| matches!(item, Value::Object(_)));
        if let Some(meta) = meta {
            add_edges(
                &mut data.graph,
                &name,
                &[meta.get("dependencies"), meta.get("optionalDependencies")],
            );
        }
    }
}
