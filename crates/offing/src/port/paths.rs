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

fn relative_path(root: &str, target: &str) -> String {
    use std::path::{Component, Path};
    let root_path = Path::new(root);
    let target_path = Path::new(target);
    let root_components: Vec<Component<'_>> = root_path.components().collect();
    let target_components: Vec<Component<'_>> = target_path.components().collect();
    if root_path.is_absolute() != target_path.is_absolute() {
        return target.to_owned();
    }
    let mut common = 0;
    while common < root_components.len()
        && common < target_components.len()
        && root_components[common] == target_components[common]
    {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for component in &root_components[common..] {
        if matches!(component, Component::Normal(_)) {
            parts.push("..".to_owned());
        }
    }
    for component in &target_components[common..] {
        if let Component::Normal(part) = component {
            parts.push(part.to_string_lossy().into_owned());
        }
    }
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
    }
}
