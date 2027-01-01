//! Port of `src/conformance/checks/bounds.ts`.

use std::collections::HashSet;
use std::path::Path;

use crate::port::conformance::index::{ConformanceCheck, ConformanceDetector, ConformanceFixture};
use crate::port::offing_error::{js_resolve, node_fs_error};
use crate::port::paths::relative_posix;
use crate::port::required::{CoreResult, JsError, js_number};
use crate::port::sdk::DETECTOR_LIMITS;
use crate::types::DetectorFinding;

pub const CONFORMANCE_MAXIMUM_FILE_BYTES: f64 = 1_000_000.0;
pub const CONFORMANCE_MAXIMUM_DIRECTORY_DEPTH: f64 = 32.0;

fn io_error(error: std::io::Error, action: &str, path: &str) -> JsError {
    let port = node_fs_error(&error, action, path);
    JsError {
        name: port.name,
        message: port.message,
        code: port.code,
    }
}

/// Enforces the bounded-discovery limits on findings a detector returned for `fixture_root`.
pub fn run(findings: &[DetectorFinding], fixture_root: &str) -> CoreResult<()> {
    let limits = &*DETECTOR_LIMITS;
    let vendored: HashSet<&str> = limits
        .vendored_directories
        .iter()
        .map(String::as_str)
        .collect();
    for finding in findings {
        let segments: Vec<&str> = finding
            .location
            .path
            .split(['/', '\\'])
            .filter(|segment| !segment.is_empty())
            .collect();
        let directories = if segments.is_empty() {
            &segments[..]
        } else {
            &segments[..segments.len() - 1]
        };
        if let Some(segment) = directories
            .iter()
            .find(|segment| vendored.contains(*segment))
        {
            return Err(JsError::error(format!(
                "finding \"{}\" came from vendored directory \"{}\"",
                finding.id, segment
            )));
        }
        if directories.len() as f64 > limits.maximum_directory_depth {
            return Err(JsError::error(format!(
                "finding \"{}\" exceeds the directory depth limit of {}",
                finding.id,
                js_number(limits.maximum_directory_depth)
            )));
        }

        let root = js_resolve(&[fixture_root]);
        let target = js_resolve(&[&root, &finding.location.path]);
        let path_from_root = relative_posix(&root, &target)?;
        let parent_prefix = format!("..{}", std::path::MAIN_SEPARATOR);
        if path_from_root == ".."
            || path_from_root.starts_with(&parent_prefix)
            || Path::new(&path_from_root).is_absolute()
        {
            return Err(JsError::error(format!(
                "finding \"{}\" points outside the repository",
                finding.id
            )));
        }

        let metadata =
            std::fs::metadata(&target).map_err(|error| io_error(error, "stat", &target))?;
        if metadata.len() as f64 > limits.maximum_file_bytes {
            return Err(JsError::error(format!(
                "finding \"{}\" came from a file larger than {} bytes",
                finding.id,
                js_number(limits.maximum_file_bytes)
            )));
        }
    }
    Ok(())
}

/// The bounded-discovery conformance check.
pub fn bounds_check() -> ConformanceCheck {
    ConformanceCheck::new(
        "bounded discovery",
        |detector: &dyn ConformanceDetector, fixture: &ConformanceFixture| {
            let findings = detector.scan(&fixture.root)?;
            run(&findings, &fixture.root)
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::SourceLocation;

    fn finding(id: &str, path: &str) -> DetectorFinding {
        DetectorFinding {
            id: id.to_owned(),
            rule_id: id.to_owned(),
            title: "Title".to_owned(),
            summary: "Summary".to_owned(),
            severity: crate::types::Severity::Low,
            confidence: None,
            location: SourceLocation {
                path: path.to_owned(),
                line: Some(1.0),
                column: None,
                json_pointer: None,
            },
            dependency_path: None,
            replacement: None,
            requires: None,
            deadline: None,
            support: None,
            sources: Vec::new(),
            advisory_ids: None,
            usages: None,
            impact: None,
            migration: None,
            effort: None,
            packages: None,
            affected_packages: None,
        }
    }

    #[test]
    fn rejects_vendored_and_outside_paths_before_stat() {
        let error = run(&[finding("v", "node_modules/pkg/index.js")], "/tmp").unwrap_err();
        assert_eq!(
            error.message,
            "finding \"v\" came from vendored directory \"node_modules\""
        );
        let error = run(&[finding("o", "../outside.txt")], "/tmp").unwrap_err();
        assert_eq!(error.message, "finding \"o\" points outside the repository");
    }
}
