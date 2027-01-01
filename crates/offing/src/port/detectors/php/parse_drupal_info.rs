//! Port of `src/detectors/php/parse-drupal-info.ts`.

use crate::port::required::{CoreResult, js_trim};
use fancy_regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
static REQUIREMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^core_version_requirement\s*:\s*(["']?)([^"'#]+)\1\s*(?:#.*)?$"#)
        .expect("requirement")
});
static CORE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^core\s*[:=]\s*(["']?)([0-9]{1,2}\.x)\1\s*(?:[#;].*)?$"#).expect("core")
});

fn split_crlf_lines(contents: &str) -> Vec<&str> {
    contents
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

pub fn parse_drupal_info(contents: &str) -> CoreResult<Option<Value>> {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Ok(None);
    }
    let mut core: Option<Value> = None;
    for (index, text) in split_crlf_lines(contents).into_iter().enumerate() {
        if let Ok(Some(found)) = REQUIREMENT.captures(text)
            && let Some(requirement) = found.get(2)
        {
            let value = js_trim(requirement.as_str());
            if !value.is_empty() {
                return Ok(Some(json!({"value": value, "line": (index + 1) as f64})));
            }
        }
        if let Ok(Some(found)) = CORE.captures(text)
            && let Some(legacy) = found.get(2)
        {
            core = Some(json!({"value": legacy.as_str(), "line": (index + 1) as f64}));
        }
    }
    Ok(core)
}
