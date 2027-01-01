//! Port of `src/drift/dockerfile-arg.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex as FancyRegex;
use indexmap::IndexMap;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::port::drift::types::{js_fancy_regex, js_regex, split_crlf_lines};

static ARG: LazyLock<FancyRegex> = LazyLock::new(|| {
    js_fancy_regex(r#"(?i)^\s*ARG\s+([A-Za-z_][A-Za-z0-9_]*)=(["']?)([^"'\s]+)\2\s*$"#)
        .expect("dockerfile arg")
});
static FROM: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?i)^\s*FROM\s+(?:--\S+\s+)*(\S+)").expect("dockerfile from"));
static WHOLE: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^\$\{?([A-Za-z_][A-Za-z0-9_]*)\}?$").expect("whole arg reference"));
static VARIABLE: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^\$\{?([A-Za-z_][A-Za-z0-9_]*)\}?").expect("arg reference prefix"));

/// A Dockerfile `ARG` default that names the runtime image of a later `FROM`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArgImage {
    pub line: usize,
    pub value: String,
}

/// The `ARG` defaults that a `FROM` of one of `images` takes its tag from, or takes whole.
pub fn arg_images(contents: &str, images: &[String]) -> Vec<ArgImage> {
    let mut defaults: IndexMap<String, ArgImage> = IndexMap::new();
    let mut found: IndexMap<usize, ArgImage> = IndexMap::new();
    let named = js_regex(&format!(
        r"^(?:docker\.io/)?(?:library/)?(?:{})(?::(.*))?$",
        images.join("|")
    ))
    .expect("named runtime image");
    for (index, line) in split_crlf_lines(contents).into_iter().enumerate() {
        if let Ok(Some(captures)) = ARG.captures(line) {
            let name = captures.get(1).map(|m| m.as_str()).unwrap_or("");
            let value = captures.get(3).map(|m| m.as_str()).unwrap_or("");
            if !name.is_empty() && !value.is_empty() {
                defaults.insert(
                    name.to_owned(),
                    ArgImage {
                        line: index + 1,
                        value: value.to_owned(),
                    },
                );
            }
        }
        let Some(reference) = FROM.captures(line).and_then(|captures| captures.get(1)) else {
            continue;
        };
        let reference = reference.as_str();
        if let Some(whole) = WHOLE
            .captures(reference)
            .and_then(|captures| captures.get(1))
        {
            if let Some(entry) = defaults.get(whole.as_str())
                && named.is_match(&entry.value)
            {
                found.insert(entry.line, entry.clone());
            }
            continue;
        }
        let matched = named
            .captures(reference)
            .and_then(|captures| captures.get(1))
            .map(|capture| capture.as_str())
            .unwrap_or("");
        let variable = VARIABLE
            .captures(matched)
            .and_then(|captures| captures.get(1))
            .map(|capture| capture.as_str());
        if let Some(entry) = variable.and_then(|name| defaults.get(name)) {
            found.insert(entry.line, entry.clone());
        }
    }
    found.into_values().collect()
}
