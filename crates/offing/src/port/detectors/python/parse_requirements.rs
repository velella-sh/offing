//! Port of `src/detectors/python/parse-requirements.ts`.

use crate::port::detectors::package_support::resolve_path;
use crate::port::detectors::python::shared::{
    add_dependency, add_exact_pin, js_split_lines, parse_requirement,
};
use crate::port::detectors::python::types::{Dependencies, ResolvedVersions};
use crate::port::required::{CoreResult, JsError, js_trim};
use regex::Regex;
use std::sync::LazyLock;

static REQUIREMENT_FILE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^requirements(?:[-_.][A-Za-z0-9_.-]+)?\.txt$").expect("requirements file")
});
static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+#.*$").expect("comment"));

pub fn requirement_files(root: &str) -> CoreResult<Vec<String>> {
    let read = match std::fs::read_dir(root) {
        Ok(read) => read,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(JsError::error(error.to_string())),
    };
    let mut files = Vec::new();
    for entry in read {
        let Ok(entry) = entry else {
            continue;
        };
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        if file_type.is_file() && REQUIREMENT_FILE.is_match(&name) {
            files.push(resolve_path(root, &[&name]));
        }
    }
    files.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    Ok(files)
}

pub fn collect_requirements_file(
    path: &str,
    contents: &str,
    target: &mut Dependencies,
    resolved: &mut ResolvedVersions,
) {
    for (index, raw_line) in js_split_lines(contents).into_iter().enumerate() {
        let stripped = COMMENT.replace(raw_line, "");
        let line = js_trim(&stripped).to_owned();
        let Some((name, constraint)) = parse_requirement(&line) else {
            continue;
        };
        add_dependency(
            target,
            path,
            contents,
            &name,
            &constraint,
            Some((index + 1) as f64),
        );
        add_exact_pin(resolved, &name, &constraint);
    }
}
