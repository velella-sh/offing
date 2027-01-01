//! Port of `src/usage/file-scan.ts`.

use std::cell::RefCell;
use std::collections::HashMap;

use fancy_regex::Regex;

use crate::port::required::{CoreResult, JsError};
use crate::port::usage::imports::{Binding, ImportReference, SwiftAlias};
use crate::port::usage::php::{PHP_MAX_LINE, PhpAlias};
use crate::port::usage::ruby::RubyAlias;
use crate::port::usage::ruby_invocations::RUBY_MAX_LINE;
use crate::port::usage::support::utf16_index;
use crate::port::usage::usage_results::UsageRecorder;
use crate::types::{SourceLanguage, SourceLocation, SourceUsage, SourceUsageKind};

/// A source file discovered by the repository walk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceFile {
    pub path: String,
    pub absolute_path: String,
    pub language: SourceLanguage,
}

/// A file's text, its mask, and the names it imports: what every matcher reads.
pub struct FileScan {
    pub file: SourceFile,
    pub language: SourceLanguage,
    pub lines: Vec<String>,
    pub masked_lines: Vec<String>,
    pub imports: Vec<ImportReference>,
    pub bindings: Vec<Binding>,
    pub ruby_aliases: Vec<RubyAlias>,
    pub php_aliases: Vec<PhpAlias>,
    pub swift_aliases: Vec<SwiftAlias>,
    pub ruby_receiver_patterns: RefCell<HashMap<String, Regex>>,
    pub php_receiver_patterns: RefCell<HashMap<String, Regex>>,
}

/// The string at `index`, or the empty string when the array is shorter.
pub fn text_at(values: &[String], index: f64) -> String {
    if !index.is_finite() || index < 0.0 || index.fract() != 0.0 {
        return String::new();
    }
    values.get(index as usize).cloned().unwrap_or_default()
}

/// What a line must look like before a call pattern runs over it.
pub struct CallHitFilter {
    pub max_line: f64,
    pub needles: Vec<String>,
    pub skip_leading_backslash: bool,
}

pub fn every_line() -> CallHitFilter {
    CallHitFilter {
        max_line: f64::INFINITY,
        needles: Vec::new(),
        skip_leading_backslash: false,
    }
}

pub fn ruby_hits() -> CallHitFilter {
    CallHitFilter {
        max_line: RUBY_MAX_LINE as f64,
        needles: vec!["(".to_owned()],
        skip_leading_backslash: false,
    }
}

pub fn php_hits() -> CallHitFilter {
    CallHitFilter {
        max_line: PHP_MAX_LINE as f64,
        needles: vec!["(".to_owned(), "new".to_owned()],
        skip_leading_backslash: true,
    }
}

/// True when a masked line is short enough, and holds enough, to scan for a call.
pub fn may_hold_call(line: &str, filter: &CallHitFilter) -> bool {
    (line.encode_utf16().count() as f64) <= filter.max_line
        && (filter.needles.is_empty() || filter.needles.iter().any(|needle| line.contains(needle)))
}

/// Every match of `pattern` in the masked lines, recorded as one call usage of `symbol`.
pub fn push_call_hits(
    scan: &FileScan,
    contract_id: &str,
    symbol: &str,
    pattern: &Regex,
    filter: &CallHitFilter,
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    for (index, line) in scan.masked_lines.iter().enumerate() {
        if !may_hold_call(line, filter) {
            continue;
        }
        for found in pattern.find_iter(line) {
            let found = found.map_err(|error| JsError::error(error.to_string()))?;
            let matched = found.as_str();
            let mut column = utf16_index(line, found.start()) + 1;
            if filter.skip_leading_backslash && matched.starts_with('\\') {
                column += 1;
            }
            let excerpt =
                crate::port::required::js_trim(&text_at(&scan.lines, index as f64)).to_owned();
            recorder.push(
                contract_id,
                SourceUsage {
                    kind: SourceUsageKind::Call,
                    language: scan.language,
                    symbol: symbol.to_owned(),
                    location: SourceLocation {
                        path: scan.file.path.clone(),
                        line: Some((index + 1) as f64),
                        column: Some(column as f64),
                        json_pointer: None,
                    },
                    excerpt,
                },
            )?;
        }
    }
    Ok(())
}

/// One regex per distinct alias form, kept for the rest of the file.
pub fn cached_pattern(
    cache: &RefCell<HashMap<String, Regex>>,
    key: &str,
    build: impl FnOnce() -> CoreResult<Regex>,
) -> CoreResult<Regex> {
    if let Some(found) = cache.borrow().get(key) {
        return Ok(found.clone());
    }
    let pattern = build()?;
    cache.borrow_mut().insert(key.to_owned(), pattern.clone());
    Ok(pattern)
}
