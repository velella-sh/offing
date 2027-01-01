//! Port of `src/bundled-assets.ts`.

use crate::port::required::{CoreResult, JsError};

/// Reads a file that ships inside the Offing package. The location may be a path or a `file:` URL string.
pub fn read_bundled_text(location: &serde_json::Value) -> CoreResult<String> {
    let raw = location
        .as_str()
        .or_else(|| location.get("href").and_then(serde_json::Value::as_str))
        .ok_or_else(|| JsError::type_error("bundled asset location must be a path or URL"))?;
    let path = if let Some(rest) = raw.strip_prefix("file://") {
        // Node fileURLToPath decodes percent escapes.
        percent_decode(rest)
    } else {
        raw.to_owned()
    };
    std::fs::read_to_string(&path).map_err(|error| JsError::error(error.to_string()))
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let Ok(hex) = std::str::from_utf8(&bytes[index + 1..index + 3])
            && let Ok(byte) = u8::from_str_radix(hex, 16)
        {
            output.push(byte);
            index += 3;
            continue;
        }
        output.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}
