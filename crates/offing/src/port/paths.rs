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
    let cwd = std::env::current_dir()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default();
    relative_posix_with_cwd(root, target, &cwd)
}

/// [`relative_posix`] with an explicit current directory, used by deterministic replay tests.
pub fn relative_posix_with_cwd(root: &str, target: &str, cwd: &str) -> CoreResult<String> {
    Ok(to_posix_relative(&relative_path_with_cwd(
        root,
        target,
        cfg!(windows),
        cwd,
    )))
}

fn to_posix_relative(path: &str) -> String {
    if cfg!(windows) {
        path.replace('\\', "/")
    } else {
        path.to_owned()
    }
}

fn split_utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn decode_utf16(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

fn utf16_slice(units: &[u16], start: usize, end: usize) -> String {
    decode_utf16(&units[start.min(units.len())..end.min(units.len())])
}

fn resolve_posix(path: &str, cwd: &str) -> String {
    let combined = if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("{cwd}/{path}")
    };
    let mut parts: Vec<&str> = Vec::new();
    for segment in combined.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    format!("/{}", parts.join("/"))
}

fn relative_posix_internal(from: &str, to: &str, cwd: &str) -> String {
    if from == to {
        return String::new();
    }
    let from = resolve_posix(from, cwd);
    let to = resolve_posix(to, cwd);
    if from == to {
        return String::new();
    }
    let from_units = split_utf16(&from);
    let to_units = split_utf16(&to);
    let from_start = 1usize;
    let from_end = from_units.len();
    let from_len = from_end.saturating_sub(from_start);
    let to_start = 1usize;
    let to_len = to_units.len().saturating_sub(to_start);
    let length = from_len.min(to_len);
    let mut last_common_sep: isize = -1;
    let mut index = 0usize;
    while index < length {
        let from_code = from_units[from_start + index];
        if from_code != to_units[to_start + index] {
            break;
        }
        if from_code == b'/' as u16 {
            last_common_sep = index as isize;
        }
        index += 1;
    }
    if index == length {
        if to_len > length {
            if to_units[to_start + index] == b'/' as u16 {
                return utf16_slice(&to_units, to_start + index + 1, to_units.len());
            }
            if index == 0 {
                return utf16_slice(&to_units, to_start + index, to_units.len());
            }
        } else if from_len > length {
            if from_units[from_start + index] == b'/' as u16 {
                last_common_sep = index as isize;
            } else if index == 0 {
                last_common_sep = 0;
            }
        }
    }
    let mut out = String::new();
    let mut position = (from_start as isize + last_common_sep + 1).max(0) as usize;
    while position <= from_end {
        if position == from_end || from_units[position] == b'/' as u16 {
            out.push_str(if out.is_empty() { ".." } else { "/.." });
        }
        position += 1;
    }
    let target_start = (to_start as isize + last_common_sep).max(0) as usize;
    format!(
        "{}{}",
        out,
        utf16_slice(&to_units, target_start, to_units.len())
    )
}

fn windows_device_root(text: &str) -> Option<(String, bool, usize)> {
    let units = split_utf16(text);
    if units.is_empty() {
        return None;
    }
    let is_sep = |unit: u16| unit == b'\\' as u16 || unit == b'/' as u16;
    if units.len() == 1 {
        return is_sep(units[0]).then(|| (String::new(), true, 1));
    }
    if is_sep(units[0]) {
        if is_sep(units[1]) {
            let mut cursor = 2usize;
            let mut last = cursor;
            while cursor < units.len() && !is_sep(units[cursor]) {
                cursor += 1;
            }
            if cursor < units.len() && cursor != last {
                let first_part = utf16_slice(&units, last, cursor);
                last = cursor;
                while cursor < units.len() && is_sep(units[cursor]) {
                    cursor += 1;
                }
                if cursor < units.len() && cursor != last {
                    last = cursor;
                    while cursor < units.len() && !is_sep(units[cursor]) {
                        cursor += 1;
                    }
                    if cursor == units.len() || cursor != last {
                        if first_part != "." && first_part != "?" {
                            let device = format!(
                                "\\\\{}\\{}",
                                first_part,
                                utf16_slice(&units, last, cursor.min(units.len()))
                            );
                            return Some((device, true, cursor.min(units.len())));
                        }
                        return Some((format!("\\\\{first_part}"), true, 4));
                    }
                }
            }
            return None;
        }
        return Some((String::new(), true, 1));
    }
    let first = char::from_u32(u32::from(units[0]))?;
    if first.is_ascii_alphabetic() && units[1] == b':' as u16 {
        let device = utf16_slice(&units, 0, 2);
        if units.len() > 2 && is_sep(units[2]) {
            return Some((device, true, 3));
        }
        return Some((device, false, 2));
    }
    Some((String::new(), false, 0))
}

fn normalize_windows_tail(text: &str, allow_parent: bool) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for segment in text.split(['\\', '/']) {
        match segment {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|last| last != "..") {
                    parts.pop();
                } else if allow_parent {
                    parts.push("..".to_owned());
                }
            }
            other => parts.push(other.to_owned()),
        }
    }
    parts
}

fn resolve_windows(path: &str, cwd: &str) -> String {
    if path.is_empty() {
        return resolve_windows(cwd, cwd);
    }
    let (device, absolute, root_end) = windows_device_root(path).unwrap_or_default();
    let units = split_utf16(path);
    let tail = utf16_slice(&units, root_end, units.len());
    if absolute {
        let mut resolved_device = device;
        if resolved_device.is_empty()
            && let Some((cwd_device, _, _)) = windows_device_root(cwd)
        {
            resolved_device = cwd_device;
        }
        let parts = normalize_windows_tail(&tail, false);
        return format!("{resolved_device}\\{}", parts.join("\\"));
    }
    let cwd_units = split_utf16(cwd);
    let (cwd_device, cwd_absolute, cwd_root) = windows_device_root(cwd).unwrap_or_default();
    if !device.is_empty() {
        let same_drive = cwd_device.eq_ignore_ascii_case(&device);
        let base_tail = if cwd_absolute && same_drive {
            utf16_slice(&cwd_units, cwd_root, cwd_units.len())
        } else {
            String::new()
        };
        let combined = if base_tail.is_empty() {
            tail
        } else {
            format!("{base_tail}\\{tail}")
        };
        let parts = normalize_windows_tail(&combined, false);
        return format!("{}\\{}", device, parts.join("\\"));
    }
    let combined = if cwd_absolute {
        format!(
            "{}\\{}",
            utf16_slice(&cwd_units, cwd_root, cwd_units.len()),
            tail
        )
    } else {
        tail
    };
    let parts = normalize_windows_tail(&combined, !cwd_absolute);
    let joined = parts.join("\\");
    if cwd_absolute {
        format!("{cwd_device}\\{joined}")
    } else {
        joined
    }
}

fn lowercase_utf16(units: &[u16]) -> Vec<u16> {
    decode_utf16(units).to_lowercase().encode_utf16().collect()
}

fn relative_windows_internal(from: &str, to: &str, cwd: &str) -> String {
    if from == to {
        return String::new();
    }
    let from_orig = resolve_windows(from, cwd);
    let to_orig = resolve_windows(to, cwd);
    if from_orig == to_orig {
        return String::new();
    }
    let from_orig_units = split_utf16(&from_orig);
    let to_orig_units = split_utf16(&to_orig);
    let from_units = lowercase_utf16(&from_orig_units);
    let to_units = lowercase_utf16(&to_orig_units);
    if from_units == to_units {
        return String::new();
    }
    if from_orig_units.len() != from_units.len() || to_orig_units.len() != to_units.len() {
        let from_split: Vec<String> = from_orig.split('\\').map(str::to_owned).collect::<Vec<_>>();
        let mut from_split = from_split;
        let mut to_split: Vec<String> = to_orig.split('\\').map(str::to_owned).collect();
        if from_split.last().is_some_and(String::is_empty) {
            from_split.pop();
        }
        if to_split.last().is_some_and(String::is_empty) {
            to_split.pop();
        }
        let from_len = from_split.len();
        let to_len = to_split.len();
        let length = from_len.min(to_len);
        let mut i = 0usize;
        while i < length && from_split[i].to_lowercase() == to_split[i].to_lowercase() {
            i += 1;
        }
        if i == 0 {
            return to_orig;
        }
        if i == length {
            if to_len > length {
                return to_split[i..].join("\\");
            }
            if from_len > length {
                return format!("{}{}", "..\\".repeat(from_len - 1 - i), "..");
            }
            return String::new();
        }
        return format!(
            "{}{}",
            "..\\".repeat(from_len - i),
            to_split[i..].join("\\")
        );
    }
    let from_start = from_units
        .iter()
        .take_while(|unit| **unit == b'\\' as u16)
        .count();
    let mut from_end = from_units.len();
    while from_end > from_start + 1 && from_units[from_end - 1] == b'\\' as u16 {
        from_end -= 1;
    }
    let to_start = to_units
        .iter()
        .take_while(|unit| **unit == b'\\' as u16)
        .count();
    let mut to_end = to_units.len();
    while to_end > to_start + 1 && to_units[to_end - 1] == b'\\' as u16 {
        to_end -= 1;
    }
    let from_len = from_end - from_start;
    let to_len = to_end - to_start;
    let length = from_len.min(to_len);
    let mut last_common_sep: isize = -1;
    let mut index = 0usize;
    while index < length {
        let from_code = from_units[from_start + index];
        if from_code != to_units[to_start + index] {
            break;
        }
        if from_code == b'\\' as u16 {
            last_common_sep = index as isize;
        }
        index += 1;
    }
    if index != length {
        if last_common_sep == -1 {
            return to_orig;
        }
    } else {
        if to_len > length {
            if to_units[to_start + index] == b'\\' as u16 {
                return utf16_slice(&to_orig_units, to_start + index + 1, to_end);
            }
            if index == 2 {
                return utf16_slice(&to_orig_units, to_start + index, to_end);
            }
        }
        if from_len > length {
            if from_units[from_start + index] == b'\\' as u16 {
                last_common_sep = index as isize;
            } else if index == 2 {
                last_common_sep = 3;
            }
        }
        if last_common_sep == -1 {
            last_common_sep = 0;
        }
    }
    let mut out = String::new();
    let mut position = (from_start as isize + last_common_sep + 1).max(0) as usize;
    let from_limit = from_end;
    while position <= from_limit {
        if position == from_limit || from_units[position] == b'\\' as u16 {
            out.push_str(if out.is_empty() { ".." } else { "\\.." });
        }
        position += 1;
    }
    let target_start = (to_start as isize + last_common_sep).max(0) as usize;
    if !out.is_empty() {
        return format!(
            "{}{}",
            out,
            utf16_slice(&to_orig_units, target_start, to_end)
        );
    }
    let mut start = target_start;
    if start < to_orig_units.len() && to_orig_units[start] == b'\\' as u16 {
        start += 1;
    }
    utf16_slice(&to_orig_units, start, to_end)
}

fn relative_path_with_cwd(root: &str, target: &str, windows: bool, cwd: &str) -> String {
    if windows {
        relative_windows_internal(root, target, cwd)
    } else {
        relative_posix_internal(root, target, cwd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::required::CoreResult;

    #[test]
    fn posix_paths_match_baseline() -> CoreResult<()> {
        assert_eq!(
            to_posix_path(".github\\workflows\\ci.yml", Some("\\"))?,
            ".github/workflows/ci.yml"
        );
        assert_eq!(
            to_posix_path(".github/workflows/ci.yml", Some("/"))?,
            ".github/workflows/ci.yml"
        );
        assert_eq!(child_posix_path("", "package.json")?, "package.json");
        assert_eq!(
            child_posix_path(".github", "workflows")?,
            ".github/workflows"
        );
        assert_eq!(
            relative_path_with_cwd(
                "some/repo",
                "some/repo/.github/workflows/ci.yml",
                false,
                "/work"
            ),
            ".github/workflows/ci.yml"
        );
        assert_eq!(relative_path_with_cwd("a", "./a/x", false, "/work"), "x");
        assert_eq!(
            relative_path_with_cwd("some/repo", "some/repo/../other", false, "/work"),
            "../other"
        );
        assert_eq!(
            relative_path_with_cwd("a/./b", "a/c/../b/d", false, "/work"),
            "d"
        );
        assert_eq!(
            relative_path_with_cwd("/", "./src", false, "/work"),
            "work/src"
        );
        assert_eq!(
            relative_path_with_cwd("/", "./src", false, "/tmp/offing paths"),
            "tmp/offing paths/src"
        );
        assert_eq!(relative_posix("some/repo", "some/repo/src/a.ts")?, {
            let expected = relative_path_with_cwd(
                "some/repo",
                "some/repo/src/a.ts",
                cfg!(windows),
                &std::env::current_dir()
                    .map(|path| path.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            );
            if cfg!(windows) {
                expected.replace('\\', "/")
            } else {
                expected
            }
        });
        Ok(())
    }

    #[test]
    fn windows_drive_and_unc_paths_match_baseline() {
        let cwd = "C:\\work";
        assert_eq!(
            relative_path_with_cwd("C:\\repo", "C:\\repo\\src\\a.ts", true, cwd),
            "src\\a.ts"
        );
        assert_eq!(
            relative_path_with_cwd("C:\\repo", "C:\\repo\\..\\other", true, cwd),
            "..\\other"
        );
        assert_eq!(
            relative_path_with_cwd("c:\\Repo", "C:\\repo\\src\\a.ts", true, cwd),
            "src\\a.ts"
        );
        assert_eq!(relative_path_with_cwd("C:\\Ü", "C:\\ü\\x", true, cwd), "x");
        assert_eq!(
            relative_path_with_cwd("C:\\repo", "D:\\repo\\x", true, cwd),
            "D:\\repo\\x"
        );
        assert_eq!(
            relative_path_with_cwd("C:\\repo", "\\rooted\\x", true, cwd),
            "..\\rooted\\x"
        );
        assert_eq!(
            relative_path_with_cwd("\\repo", "C:\\repo\\x", true, cwd),
            "x"
        );
        assert_eq!(relative_path_with_cwd("C:\\", "C:\\src", true, cwd), "src");
        assert_eq!(
            relative_path_with_cwd("C:\\", "..\\..\\src", true, cwd),
            "src"
        );
        assert_eq!(
            relative_path_with_cwd(
                "\\\\server\\share\\",
                "..\\..\\src",
                true,
                "\\\\server\\share\\work"
            ),
            "src"
        );
        assert_eq!(
            relative_path_with_cwd("C:\\repo", ".\\src", true, cwd),
            "..\\work\\src"
        );
        assert_eq!(
            relative_path_with_cwd("C:\\repo", "D:rel", true, "D:\\drive"),
            "D:\\drive\\rel"
        );
        assert_eq!(
            relative_path_with_cwd("C:\\repo", "D:rel", true, cwd),
            "D:\\rel"
        );
        assert_eq!(
            relative_path_with_cwd("\\\\server\\share\\a", "\\\\server\\share\\b\\c", true, cwd),
            "..\\b\\c"
        );
        assert_eq!(
            relative_path_with_cwd("\\\\server\\share\\a", "\\\\server\\other\\b", true, cwd),
            "..\\..\\other\\b"
        );
        assert_eq!(
            relative_path_with_cwd("\\\\server1\\share\\a", "\\\\server2\\share\\a", true, cwd),
            "\\\\server2\\share\\a"
        );
        assert_eq!(
            relative_path_with_cwd("\\\\server\\share\\a", "\\\\SERVER\\SHARE\\b", true, cwd),
            "..\\b"
        );
    }

    #[cfg(windows)]
    #[test]
    fn relative_posix_converts_windows_separators() {
        assert_eq!(
            relative_posix("C:\\repo", "C:\\repo\\src\\a.ts").unwrap(),
            "src/a.ts"
        );
        assert_eq!(
            relative_posix("\\\\server\\share\\a", "\\\\server\\share\\b\\c").unwrap(),
            "../b/c"
        );
        assert_eq!(
            relative_posix_with_cwd("C:\\", "..\\..\\src", "C:\\work").unwrap(),
            "src"
        );
    }
}
