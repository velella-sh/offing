//! Port of `src/kube_target.ts`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use regex::Regex;
use serde_json::Value;

use crate::port::config::load_config;
use crate::port::detectors::kubernetes::parse_helm::{MAXIMUM_INPUT_BYTES, parse_chart};
use crate::port::kube_release::parse_kube_version;
use crate::port::node_file_system::NodeFileSystem;
use crate::port::offing_error::{js_join, js_trim, js_truthy, node_fs_error};
use crate::port::required::{CoreResult, JsError};
use crate::types::{Finding, ScanFileSystem};

pub const KUBE_VERSION_ENV: &str = "OFFING_KUBE_VERSION";

/// A `[major, minor]` release or bound. Bounds can be negative (`<1.0` is `[1, -1]`) or the JS safe integer limit.
pub type Release = (i64, i64);
const MAX_SAFE_MINOR: i64 = 9_007_199_254_740_991;

/// `--kube-version` sets the process target. Kept in memory instead of `std::env::set_var`,
/// which is unsafe in Rust 2024.
static KUBE_VERSION_FLAG: Mutex<Option<String>> = Mutex::new(None);

fn removed_in() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r" no longer served as of v([0-9]+)\.([0-9]+)").expect("removed regex")
    })
}

fn upper_bound_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN
        .get_or_init(|| {
            Regex::new(
                r"^(<=|<|~|=)?v?([0-9]+)(?:\.([0-9]+|[xX*]))?(?:\.([0-9]+|[xX*]))?(?:-[0-9A-Za-z.-]+)?$",
            )
            .expect("upper bound regex")
        })
}

fn js_regex(pattern: &str) -> Regex {
    Regex::new(&crate::port::usage::support::js_regex_source(pattern))
        .expect("valid javascript-compatible regex")
}

fn hyphen_range() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| js_regex(r"\S+\s+-\s+(\S+)"))
}

fn operator_space() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| js_regex(r"(<=|>=|!=|<|>|=|~|\^)\s+"))
}

fn constraint_split() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| js_regex(r"[\s,]+"))
}

fn io_error(error: std::io::Error, action: &str, path: &str) -> JsError {
    let port = node_fs_error(&error, action, path);
    JsError {
        name: port.name,
        message: port.message,
        code: port.code,
    }
}

fn read_text(path: &str) -> CoreResult<String> {
    let filesystem = NodeFileSystem;
    filesystem.read_text(path).map_err(|error| {
        let action = if error.kind() == std::io::ErrorKind::IsADirectory {
            "read"
        } else {
            "open"
        };
        io_error(error, action, path)
    })
}

fn node_dirname(path: &str) -> String {
    if path.is_empty() {
        return ".".to_owned();
    }
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return "/".to_owned();
    }
    match Path::new(trimmed).parent() {
        Some(parent) => {
            let text = parent.to_string_lossy();
            if text.is_empty() {
                ".".to_owned()
            } else {
                text.into_owned()
            }
        }
        None => ".".to_owned(),
    }
}

fn env_kube_version() -> Option<String> {
    let raw = {
        let stored = KUBE_VERSION_FLAG
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        match stored {
            Some(value) => Some(value),
            None => std::env::var(KUBE_VERSION_ENV).ok(),
        }
    }?;
    Some(js_trim(&raw).to_owned())
}

/// ```typescript
/// compare(left: Release, right: Release): number
/// ```
pub fn compare(left: &Release, right: &Release) -> i32 {
    let difference = if left.0 != right.0 {
        i128::from(left.0) - i128::from(right.0)
    } else {
        i128::from(left.1) - i128::from(right.1)
    };
    difference.clamp(i128::from(i32::MIN), i128::from(i32::MAX)) as i32
}

/// The newest release one comparator allows, or `None` when it sets no upper bound.
pub fn upper_bound(comparator: &str) -> Option<Release> {
    let captures = upper_bound_pattern().captures(comparator)?;
    let operator = captures.get(1).map(|group| group.as_str()).unwrap_or("");
    let major_text = captures.get(2)?.as_str();
    let minor_text = captures.get(3).map(|group| group.as_str());
    let patch_text = captures.get(4).map(|group| group.as_str());
    let major = major_text.parse::<i64>().ok()?;
    let minor = match minor_text {
        Some(text) if text.bytes().all(|byte| byte.is_ascii_digit()) => text.parse::<i64>().ok(),
        _ => None,
    };
    if operator == "<" {
        let patch_positive = patch_text
            .and_then(|text| text.parse::<f64>().ok())
            .is_some_and(|patch| patch > 0.0);
        let bound = minor.unwrap_or(0) - i64::from(!patch_positive);
        return Some((major, bound));
    }
    Some((major, minor.unwrap_or(MAX_SAFE_MINOR)))
}

/// The newest release a chart's `kubeVersion` constraint allows. `None` when it is open-ended or uses a form this
/// does not read, so nothing is hidden on a guess.
pub fn newest_allowed(constraint: &str) -> Option<Release> {
    let mut newest: Option<Release> = None;
    for alternative in constraint.split("||") {
        let trimmed = js_trim(alternative);
        let replaced = hyphen_range().replace_all(trimmed, "<=$1");
        let joined = operator_space().replace_all(&replaced, "$1");
        let mut bounds: Vec<Release> = constraint_split()
            .split(&joined)
            .filter(|token| !token.is_empty())
            .filter_map(upper_bound)
            .collect();
        bounds.sort_by(|left, right| compare(left, right).cmp(&0));
        let &lowest = bounds.first()?;
        match newest {
            Some(current) if compare(&lowest, &current) <= 0 => {}
            _ => newest = Some(lowest),
        }
    }
    newest
}

/// Makes `--kube-version` the target for this process. False when the flag names no version.
pub fn use_kube_version_flag(args: &[String]) -> bool {
    let Some(index) = args.iter().position(|arg| arg == "--kube-version") else {
        return true;
    };
    let Some(value) = args.get(index + 1) else {
        return false;
    };
    if value.is_empty() || parse_kube_version(value).is_none() {
        return false;
    }
    *KUBE_VERSION_FLAG
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(value.clone());
    true
}

/// Clears an in-memory `--kube-version` override, for callers that reset process state between runs.
pub fn clear_kube_version_flag() {
    *KUBE_VERSION_FLAG
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

/// The repository-wide target, or `None` when only a chart can say.
pub fn configured_target(root: &str, settings: Option<&Value>) -> CoreResult<Option<Release>> {
    let set = env_kube_version();
    let configured = if let Some(settings) = settings.filter(|value| js_truthy(value)) {
        settings
            .get("kubeVersion")
            .filter(|value| js_truthy(value))
            .cloned()
    } else {
        let selected = set.filter(|value| !value.is_empty());
        match selected {
            Some(value) => Some(Value::String(value)),
            None => load_config(Some(root))
                .ok()
                .flatten()
                .and_then(|config| config.get("kubeVersion").cloned())
                .filter(js_truthy),
        }
    };
    let Some(value) = configured else {
        return Ok(None);
    };
    let Some(text) = value.as_str() else {
        return Err(JsError::new(
            "OffingError",
            format!(
                "Kubernetes version must look like 1.29, not \"{}\".",
                crate::port::required::js_string(Some(&value))
            ),
        )
        .with_code("invalid-argument"));
    };
    match parse_kube_version(text) {
        Some((major, minor)) => Ok(Some((i64::from(major), i64::from(minor)))),
        None => Err(JsError::new(
            "OffingError",
            format!("Kubernetes version must look like 1.29, not \"{text}\"."),
        )
        .with_code("invalid-argument")),
    }
}

/// What the nearest `Chart.yaml` at or above `directory`, inside `root`, allows.
pub fn chart_target(root: &str, directory: &str) -> CoreResult<Option<Release>> {
    let file = js_join(&[root, directory, "Chart.yaml"]);
    if let Ok(metadata) = std::fs::metadata(&file)
        && metadata.is_file()
    {
        if metadata.len() > MAXIMUM_INPUT_BYTES as u64 {
            return Ok(None);
        }
        let contents = read_text(&file)?;
        let parsed = parse_chart(&contents);
        return Ok(parsed
            .kube_versions
            .first()
            .and_then(|declared| newest_allowed(&declared.value)));
    }
    if directory == "." {
        return Ok(None);
    }
    chart_target(root, &node_dirname(directory))
}

/// Drops the findings for APIs that the targeted cluster version still serves.
pub fn apply_kube_target(
    root: &str,
    findings: &[Finding],
    settings: Option<&Value>,
) -> CoreResult<Vec<Finding>> {
    let matches_removed = |finding: &Finding| {
        finding.detector == "kubernetes" && removed_in().is_match(&finding.summary)
    };
    if !findings.iter().any(matches_removed) {
        return Ok(findings.to_vec());
    }
    let configured = configured_target(root, settings)?;
    let mut charts: HashMap<String, Option<Release>> = HashMap::new();
    let mut kept = Vec::with_capacity(findings.len());
    for finding in findings {
        let removed = if finding.detector == "kubernetes" {
            removed_in().captures(&finding.summary).map(|captures| {
                let major = captures
                    .get(1)
                    .and_then(|group| group.as_str().parse::<i64>().ok())
                    .unwrap_or(0);
                let minor = captures
                    .get(2)
                    .and_then(|group| group.as_str().parse::<i64>().ok())
                    .unwrap_or(0);
                (major, minor)
            })
        } else {
            None
        };
        let Some(removed) = removed else {
            kept.push(finding.clone());
            continue;
        };
        let directory = node_dirname(&finding.location.path);
        let target = match configured {
            Some(release) => Some(release),
            None => {
                if let Some(cached) = charts.get(&directory) {
                    *cached
                } else {
                    let value = chart_target(root, &directory)?;
                    charts.insert(directory, value);
                    value
                }
            }
        };
        if target.is_none_or(|release| compare(&removed, &release) <= 0) {
            kept.push(finding.clone());
        }
    }
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_chart_constraints_like_baseline() {
        let cases: [(&str, Option<Release>); 21] = [
            (">=1.19.0-0 <1.22.0-0", Some((1, 21))),
            (">= 1.19, < 1.22.5", Some((1, 22))),
            ("<=1.24", Some((1, 24))),
            ("~1.21.0", Some((1, 21))),
            ("1.20 - 1.23", Some((1, 23))),
            ("<1.20 || >=1.22 <1.25", Some((1, 24))),
            (">=1.19.0-0", None),
            ("^1.19", None),
            ("<1.20 || >=1.25", None),
            ("latest", None),
            ("<1.0", Some((1, -1))),
            ("<1.0 <=1.9223372036854775807", Some((1, -1))),
            ("<1.0.0", Some((1, -1))),
            ("<1.0.1", Some((1, 0))),
            ("<2", Some((2, -1))),
            ("<0.0", Some((0, -1))),
            ("<=1.0", Some((1, 0))),
            ("~1.0", Some((1, 0))),
            ("1.x", Some((1, MAX_SAFE_MINOR))),
            ("1.0 - 1.2", Some((1, 2))),
            ("*", None),
        ];
        for (constraint, expected) in cases {
            assert_eq!(newest_allowed(constraint), expected, "{constraint}");
        }
    }

    #[test]
    fn compares_release_pairs() {
        assert!(compare(&(1, 22), &(1, 21)) > 0);
        assert_eq!(compare(&(1, 21), &(1, 21)), 0);
        assert!(compare(&(1, 20), &(1, 21)) < 0);
        assert!(compare(&(1, 0), &(1, -1)) > 0);
        assert_eq!(compare(&(1, i64::MAX), &(1, -1)), i32::MAX);
        assert_eq!(compare(&(1, -1), &(1, i64::MAX)), i32::MIN);
        assert_eq!(upper_bound("*"), None);
        assert_eq!(upper_bound("1.x"), Some((1, MAX_SAFE_MINOR)));
        assert_eq!(upper_bound("<1.0"), Some((1, -1)));
    }
}
