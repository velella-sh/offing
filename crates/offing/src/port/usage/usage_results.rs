//! Port of `src/usage/usage-results.ts`.

use std::collections::HashSet;

use indexmap::IndexMap;

use crate::port::required::{CoreResult, JsError};
use crate::port::usage::support::{split_lines, trim};
use crate::port::usage::tree_sitter::line_locator;
use crate::types::{
    SourceLanguage, SourceLocation, SourceUsage, SourceUsageContract, SourceUsageKind,
};

/// Where the usages of one file are located: path, language, source lines, and offset mapping.
pub struct UsageContext {
    pub path: String,
    pub language: SourceLanguage,
    pub lines: Vec<String>,
    pub locate: Box<dyn Fn(f64) -> (f64, f64)>,
}

impl UsageContext {
    pub fn new(path: &str, language: SourceLanguage, source: &str) -> CoreResult<Self> {
        Ok(Self {
            path: path.to_owned(),
            language,
            lines: split_lines(source),
            locate: line_locator(source)?,
        })
    }
}

fn line_excerpt(lines: &[String], line: f64) -> CoreResult<String> {
    if !line.is_finite() || line.fract() != 0.0 || line < 1.0 || line - 1.0 >= lines.len() as f64 {
        return Err(JsError::error("missing the source line"));
    }
    let index = (line - 1.0) as usize;
    let text = lines
        .get(index)
        .ok_or_else(|| JsError::error("missing the source line"))?;
    Ok(trim(text).to_owned())
}

/// The location and excerpt of the source at one offset.
pub fn describe_at(context: &UsageContext, offset: f64) -> CoreResult<(SourceLocation, String)> {
    let (line, column) = (context.locate)(offset);
    Ok((
        SourceLocation {
            path: context.path.clone(),
            line: Some(line),
            column: Some(column),
            json_pointer: None,
        },
        line_excerpt(&context.lines, line)?,
    ))
}

fn usage_kind_text(kind: SourceUsageKind) -> &'static str {
    match kind {
        SourceUsageKind::Import => "import",
        SourceUsageKind::Call => "call",
        SourceUsageKind::ConfigKey => "config-key",
        SourceUsageKind::Symbol => "symbol",
    }
}

fn option_number_text(value: Option<f64>) -> String {
    match value {
        Some(value) => crate::port::required::js_number(value),
        None => "undefined".to_owned(),
    }
}

/// The contracts found so far, with usages deduplicated by position and symbol per file.
pub struct UsageRecorder {
    results: IndexMap<String, Vec<SourceUsage>>,
    seen: IndexMap<String, HashSet<String>>,
}

impl UsageRecorder {
    pub fn new(contracts: &[SourceUsageContract]) -> Self {
        let mut results = IndexMap::new();
        let mut seen = IndexMap::new();
        for contract in contracts {
            results.insert(contract.id.clone(), Vec::new());
            seen.insert(contract.id.clone(), HashSet::new());
        }
        Self { results, seen }
    }

    pub fn push(&mut self, contract_id: &str, usage: SourceUsage) -> CoreResult<()> {
        let key = format!(
            "{}:{}:{}:{}:{}",
            usage_kind_text(usage.kind),
            usage.location.path,
            option_number_text(usage.location.line),
            option_number_text(usage.location.column),
            usage.symbol
        );
        let contract_seen = self.seen.get_mut(contract_id).ok_or_else(|| {
            crate::port::required::JsError::error(format!(
                "missing source-usage entry for {contract_id}"
            ))
        })?;
        if contract_seen.contains(&key) {
            return Ok(());
        }
        contract_seen.insert(key);
        self.results
            .get_mut(contract_id)
            .ok_or_else(|| {
                crate::port::required::JsError::error(format!(
                    "missing source-usage entry for {contract_id}"
                ))
            })?
            .push(usage);
        Ok(())
    }

    pub fn start_file(&mut self) {
        for keys in self.seen.values_mut() {
            keys.clear();
        }
    }

    pub fn results(&self, contract_id: &str) -> CoreResult<&[SourceUsage]> {
        self.results
            .get(contract_id)
            .map(Vec::as_slice)
            .ok_or_else(|| {
                crate::port::required::JsError::error(format!(
                    "missing source-usage entry for {contract_id}"
                ))
            })
    }
}

/// The usages a parser found per contract in one file.
#[derive(Clone, Debug, Default)]
pub struct ParsedUsages {
    pub by_contract: IndexMap<String, Vec<SourceUsage>>,
    pub analysis_capped: bool,
}

/// A usage of the given kind and symbol at one offset of the file.
pub fn usage_at(
    context: &UsageContext,
    kind: crate::types::SourceUsageKind,
    symbol: &str,
    offset: f64,
) -> CoreResult<SourceUsage> {
    let (location, excerpt) = describe_at(context, offset)?;
    Ok(SourceUsage {
        kind,
        language: context.language,
        symbol: symbol.to_owned(),
        location,
        excerpt,
    })
}

/// The usages one contract finds in one file, deduplicated by kind, position, and symbol.
pub struct UsageList {
    usages: Vec<SourceUsage>,
    seen: HashSet<String>,
}

impl Default for UsageList {
    fn default() -> Self {
        Self::new()
    }
}

impl UsageList {
    pub fn new() -> Self {
        Self {
            usages: Vec::new(),
            seen: HashSet::new(),
        }
    }

    pub fn add(&mut self, usage: SourceUsage) {
        let key = format!(
            "{:?}:{:?}:{:?}:{}",
            usage.kind, usage.location.line, usage.location.column, usage.symbol
        );
        if self.seen.contains(&key) {
            return;
        }
        self.seen.insert(key);
        self.usages.push(usage);
    }

    /// The usages in source order.
    pub fn sorted(mut self) -> Vec<SourceUsage> {
        self.usages.sort_by(|left, right| {
            let left_line = left.location.line.unwrap_or(0.0);
            let right_line = right.location.line.unwrap_or(0.0);
            left_line.total_cmp(&right_line).then_with(|| {
                left.location
                    .column
                    .unwrap_or(0.0)
                    .total_cmp(&right.location.column.unwrap_or(0.0))
            })
        });
        self.usages
    }
}
