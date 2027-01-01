//! Port of `src/detectors/read-optional.ts`.

use crate::port::required::{CoreResult, JsError};

#[cfg(unix)]
fn os_error_code(error: &std::io::Error) -> Option<&'static str> {
    match error.raw_os_error()? {
        1 => Some("EPERM"),
        2 => Some("ENOENT"),
        5 => Some("EIO"),
        13 => Some("EACCES"),
        20 => Some("ENOTDIR"),
        21 => Some("EISDIR"),
        36 => Some("ENAMETOOLONG"),
        40 => Some("ELOOP"),
        _ => None,
    }
}

#[cfg(windows)]
fn os_error_code(error: &std::io::Error) -> Option<&'static str> {
    match error.raw_os_error()? {
        2 | 3 | 123 => Some("ENOENT"),
        5 => Some("EACCES"),
        1 => Some("EISDIR"),
        32 => Some("EBUSY"),
        _ => None,
    }
}

#[cfg(not(any(unix, windows)))]
fn os_error_code(_error: &std::io::Error) -> Option<&'static str> {
    None
}

fn io_error(error: std::io::Error, path: &str) -> JsError {
    let code = os_error_code(&error);
    let message = match code {
        Some(code) => format!("{code}: {}, open '{path}'", error.without_os_suffix()),
        None => error.to_string(),
    };
    let error = JsError::error(message);
    match code {
        Some(code) => error.with_code(code),
        None => error,
    }
}

trait WithoutOsSuffix {
    fn without_os_suffix(self) -> String;
}

impl WithoutOsSuffix for std::io::Error {
    fn without_os_suffix(self) -> String {
        let text = self.to_string();
        match text.rfind(" (os error ") {
            Some(index) if text.ends_with(')') => text[..index].to_owned(),
            _ => text,
        }
    }
}

/// ```typescript
/// readOptional(path: string): Promise<string | undefined>
/// ```
pub fn read_optional(path: &str) -> CoreResult<Option<String>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error(error, path)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn reads_existing_and_returns_none_for_missing() {
        let directory = std::env::temp_dir().join(format!(
            "offing-read-optional-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("file.txt");
        {
            let mut file = std::fs::File::create(&path).unwrap();
            file.write_all(b"hello\n").unwrap();
        }
        assert_eq!(
            read_optional(path.to_str().unwrap()).unwrap(),
            Some("hello\n".to_owned())
        );
        let missing = directory.join("missing.txt");
        assert_eq!(read_optional(missing.to_str().unwrap()).unwrap(), None);
        let error = read_optional(directory.to_str().unwrap()).unwrap_err();
        assert_eq!(error.name, "Error");
        assert!(error.code.is_some());
        std::fs::remove_dir_all(&directory).unwrap();
    }
}
