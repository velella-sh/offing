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

fn normalize_path(path: &str, windows: bool) -> (bool, String, Vec<String>) {
    let mut rest = path;
    let mut prefix = String::new();
    let mut absolute = false;
    if windows {
        let bytes = rest.as_bytes();
        if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            prefix = rest[..2].to_ascii_uppercase();
            rest = &rest[2..];
            if rest.starts_with('/') || rest.starts_with('\\') {
                absolute = true;
                rest = rest.trim_start_matches(['/', '\\']);
            }
        } else if rest.starts_with("\\\\") || rest.starts_with("//") {
            let mut segments = rest[2..].splitn(3, ['/', '\\']);
            let server = segments.next().unwrap_or("");
            let share = segments.next().unwrap_or("");
            let tail = segments.next().unwrap_or("");
            prefix = format!("//{server}/{share}");
            absolute = true;
            rest = tail;
        } else if rest.starts_with('/') || rest.starts_with('\\') {
            absolute = true;
            rest = rest.trim_start_matches(['/', '\\']);
        }
    } else if let Some(stripped) = rest.strip_prefix('/') {
        absolute = true;
        rest = stripped.trim_start_matches('/');
    }
    let mut parts: Vec<String> = Vec::new();
    for segment in rest.split(|character: char| character == '/' || (windows && character == '\\'))
    {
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
    (absolute, prefix, parts)
}

fn parts_equal(left: &str, right: &str, windows: bool) -> bool {
    if windows {
        left.to_lowercase() == right.to_lowercase()
    } else {
        left == right
    }
}

fn relative_path_with(root: &str, target: &str, windows: bool) -> String {
    let (root_absolute, root_prefix, root_parts) = normalize_path(root, windows);
    let (target_absolute, target_prefix, target_parts) = normalize_path(target, windows);
    if root_absolute != target_absolute
        || !parts_equal(&root_prefix, &target_prefix, windows)
        || root_prefix.is_empty() != target_prefix.is_empty()
    {
        return target.to_owned();
    }
    let mut common = 0;
    while common < root_parts.len()
        && common < target_parts.len()
        && parts_equal(&root_parts[common], &target_parts[common], windows)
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
    let separator = if windows { '\\' } else { '/' };
    parts.join(&separator.to_string())
}

fn relative_path(root: &str, target: &str) -> String {
    relative_path_with(root, target, cfg!(windows))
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
        assert_eq!(
            relative_path_with("C:\\repo", "C:\\repo\\src\\a.ts", true),
            "src\\a.ts"
        );
        assert_eq!(
            relative_path_with("C:\\repo", "C:\\repo\\..\\other", true),
            "..\\other"
        );
        assert_eq!(
            relative_path_with("c:\\Repo", "C:\\repo\\src\\a.ts", true),
            "src\\a.ts"
        );
        assert_eq!(relative_path_with("C:\\Ü", "C:\\ü\\x", true), "x");
    }
}
