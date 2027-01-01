//! Port of `src/test-runners/files.ts`.

use std::fs::OpenOptions;
use std::io::Read;

use serde_json::Value;

use crate::port::required::{CoreResult, JsError};

#[cfg(unix)]
fn open_flags() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0004 | 0x0100 // O_NONBLOCK | O_NOFOLLOW
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        0o4000 | 0o400000 // O_NONBLOCK | O_NOFOLLOW
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux",
        target_os = "android"
    )))]
    {
        0
    }
}

fn limit_value(limit: Option<&Value>) -> f64 {
    match limit {
        None => (1024 * 1024) as f64,
        Some(Value::Number(number)) => number.as_f64().unwrap_or(f64::NAN),
        Some(Value::Null) => 0.0,
        Some(Value::Bool(flag)) => {
            if *flag {
                1.0
            } else {
                0.0
            }
        }
        Some(Value::String(text)) => text.trim().parse::<f64>().unwrap_or(f64::NAN),
        Some(_) => f64::NAN,
    }
}

/// Reads one bounded regular file, with no final symlink following or FIFO blocking.
pub fn read_runner_text(path: &str, limit: Option<&Value>) -> CoreResult<Option<String>> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(open_flags());
    }
    let Ok(file) = options.open(path) else {
        return Ok(None);
    };
    let metadata = file
        .metadata()
        .map_err(|error| JsError::error(error.to_string()))?;
    if !metadata.is_file() || metadata.len() as f64 > limit_value(limit) {
        return Ok(None);
    }
    let size = metadata.len();
    let mut buffer = Vec::with_capacity(size as usize + 1);
    (&file)
        .take(size + 1)
        .read_to_end(&mut buffer)
        .map_err(|error| JsError::error(error.to_string()))?;
    if buffer.len() as u64 != size {
        return Ok(None);
    }
    Ok(Some(String::from_utf8_lossy(&buffer).into_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_bounded_regular_files_only() {
        let root = std::env::temp_dir().join(format!("offing-runner-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&root);
        let file = root.join("a.txt");
        std::fs::write(&file, "hello").unwrap();
        assert_eq!(
            read_runner_text(&file.to_string_lossy(), None).unwrap(),
            Some("hello".to_owned())
        );
        assert_eq!(
            read_runner_text(&file.to_string_lossy(), Some(&json!(4))).unwrap(),
            None
        );
        assert_eq!(read_runner_text("/definitely/absent", None).unwrap(), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
