//! Port of `src/paths.ts`.

use crate::port::required::CoreResult;

/// Rewrites a platform path with forward slashes.
pub fn to_posix_path(path: &str, separator: Option<&str>) -> CoreResult<String> {
    let separator = separator.unwrap_or(std::path::MAIN_SEPARATOR_STR);
    Ok(if separator == "/" {
        path.to_owned()
    } else {
        path.split(separator).collect::<Vec<_>>().join("/")
    })
}

/// The repository-relative path of a directory entry below `prefix`, written with forward slashes.
pub fn child_posix_path(prefix: &str, name: &str) -> CoreResult<String> {
    Ok(if prefix.is_empty() {
        name.to_owned()
    } else {
        format!("{prefix}/{name}")
    })
}

/// The path of `target` relative to `root`, always written with forward slashes.
pub fn relative_posix(root: &str, target: &str) -> CoreResult<String> {
    let relative = relative_path(root, target);
    to_posix_path(&relative, None)
}

fn normalize_path(path: &str) -> (bool, Vec<String>) {
    let absolute = path.starts_with('/');
    let mut parts: Vec<String> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => match parts.last() {
                Some(last) if last != ".." => {
                    parts.pop();
                }
                _ if !absolute => parts.push("..".to_owned()),
                _ => {}
            },
            other => parts.push(other.to_owned()),
        }
    }
    (absolute, parts)
}

fn relative_path(root: &str, target: &str) -> String {
    let (root_absolute, root_parts) = normalize_path(root);
    let (target_absolute, target_parts) = normalize_path(target);
    if root_absolute != target_absolute {
        return target.to_owned();
    }
    let mut common = 0;
    while common < root_parts.len()
        && common < target_parts.len()
        && root_parts[common] == target_parts[common]
    {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in &root_parts[common..] {
        parts.push("..".to_owned());
    }
    parts.extend(target_parts[common..].iter().cloned());
    if parts.is_empty() {
        return String::new();
    }
    parts.join(std::path::MAIN_SEPARATOR_STR)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posix_paths_match_baseline() {
        assert_eq!(
            to_posix_path(".github\\workflows\\ci.yml", Some("\\")).unwrap(),
            ".github/workflows/ci.yml"
        );
        assert_eq!(
            to_posix_path(".github/workflows/ci.yml", Some("/")).unwrap(),
            ".github/workflows/ci.yml"
        );
        assert_eq!(
            child_posix_path("", "package.json").unwrap(),
            "package.json"
        );
        assert_eq!(
            child_posix_path(".github", "workflows").unwrap(),
            ".github/workflows"
        );
        assert_eq!(
            relative_posix("some/repo", "some/repo/.github/workflows/ci.yml").unwrap(),
            ".github/workflows/ci.yml"
        );
        assert_eq!(relative_posix("a", "./a/x").unwrap(), "x");
        assert_eq!(
            relative_posix("some/repo", "some/repo/../other").unwrap(),
            "../other"
        );
        assert_eq!(relative_posix("a/./b", "a/c/../b/d").unwrap(), "d");
    }
}
