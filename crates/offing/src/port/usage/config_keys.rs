//! Port of `src/usage/config-keys.ts`.

use crate::port::required::CoreResult;
use crate::port::usage::patterns::escape_pattern;
use crate::port::usage::support::{find_utf16, regex, utf16_index};
use crate::types::{SourceLanguage, UsageMatcher};

/// The one-based UTF-16 column where `line` names the matcher's configuration key.
pub fn config_key_match(line: &str, matcher: &UsageMatcher) -> CoreResult<Option<f64>> {
    let UsageMatcher::ConfigKey {
        language,
        key,
        value_includes,
    } = matcher
    else {
        return Ok(None);
    };
    let escaped = escape_pattern(key);
    let source = if *language == SourceLanguage::Json {
        format!("[\"']{escaped}[\"']\\s*:")
    } else if *language == SourceLanguage::Yaml {
        format!("^\\s*{escaped}\\s*:")
    } else {
        format!("^\\s*{escaped}\\s*=")
    };
    let pattern = regex(&source)?;
    let Some(found) = pattern.find(line).map_err(|error| {
        crate::port::required::JsError::error(format!("config key regex failed: {error}"))
    })?
    else {
        return Ok(None);
    };
    if let Some(includes) = value_includes
        && !line.contains(includes)
    {
        return Ok(None);
    }
    let start = found.start();
    let column = find_utf16(line, key, start).unwrap_or_else(|| utf16_index(line, start) + 1);
    Ok(Some(column as f64))
}
