//! Port of `src/source-usage.ts`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde_json::Value;

use crate::port::collation::locale_compare;
use crate::port::engine::discover::resolve_path;
use crate::port::node_file_system::NodeFileSystem;
use crate::port::paths::child_posix_path;
use crate::port::required::{CoreResult, JsError};
use crate::port::source_files::{MemoryFileSystem, language_for};
use crate::port::usage::binding_budget::usage_analysis_skip;
use crate::port::usage::call_matching::match_call_usage;
use crate::port::usage::checkout::checkout_source_ignored;
use crate::port::usage::config_keys::config_key_match;
use crate::port::usage::file_scan::{FileScan, SourceFile, text_at};
use crate::port::usage::impact::impact_for;
use crate::port::usage::import_readers::file_imports;
use crate::port::usage::imports::swift_aliases;
use crate::port::usage::masking::{MaskState, mask_code_line};
use crate::port::usage::memory_guard::{HeapStatistics, MemoryGuard, open_memory_guard};
use crate::port::usage::module_matches::module_matches;
use crate::port::usage::parsers::parsed_usages;
use crate::port::usage::php::php_uses;
use crate::port::usage::ruby::ruby_aliases;
use crate::port::usage::support::{split_lines, trim};
use crate::port::usage::usage_results::{ParsedUsages, UsageRecorder};
use crate::types::{
    SourceLanguage, SourceLocation, SourceUsage, SourceUsageAnalysis, SourceUsageContract,
    SourceUsageKind, UsageMatcher,
};

const MAXIMUM_FILE_BYTES: u64 = 1_000_000;

const IGNORED_DIRECTORIES: [&str; 13] = [
    ".git",
    ".hg",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    ".tox",
    ".venv",
    "build",
    "coverage",
    "dist",
    "node_modules",
    "target",
    "venv",
];

pub struct SourceUsageOptions<'a> {
    pub parser: bool,
    pub file_system: Option<&'a dyn crate::types::ScanFileSystem>,
    pub skips: Option<&'a mut Vec<String>>,
    pub memory_statistics: Option<HeapStatistics>,
}

impl Default for SourceUsageOptions<'_> {
    fn default() -> Self {
        Self {
            parser: true,
            file_system: None,
            skips: None,
            memory_statistics: None,
        }
    }
}

fn matcher_language(matcher: &UsageMatcher) -> &SourceLanguage {
    match matcher {
        UsageMatcher::Import { language, .. }
        | UsageMatcher::Call { language, .. }
        | UsageMatcher::ConfigKey { language, .. }
        | UsageMatcher::Symbol { language, .. } => language,
    }
}

fn is_config_key(matcher: &UsageMatcher) -> bool {
    matches!(matcher, UsageMatcher::ConfigKey { .. })
}

fn skipped_read(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        std::io::ErrorKind::NotFound
            | std::io::ErrorKind::PermissionDenied
            | std::io::ErrorKind::NotADirectory
    ) || matches!(error.raw_os_error(), Some(1 | 2 | 13 | 20))
}

fn match_import_usage(
    scan: &FileScan,
    contract_id: &str,
    matcher: &UsageMatcher,
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    let UsageMatcher::Import { module, .. } = matcher else {
        return Ok(());
    };
    for reference in &scan.imports {
        if !module_matches(&reference.module, module, &scan.language) {
            continue;
        }
        let excerpt = trim(&text_at(&scan.lines, reference.line - 1.0)).to_owned();
        recorder.push(
            contract_id,
            SourceUsage {
                kind: SourceUsageKind::Import,
                language: scan.language,
                symbol: module.clone(),
                location: SourceLocation {
                    path: scan.file.path.clone(),
                    line: Some(reference.line),
                    column: Some(reference.column),
                    json_pointer: None,
                },
                excerpt,
            },
        )?;
    }
    Ok(())
}

fn match_config_key_usage(
    scan: &FileScan,
    contract_id: &str,
    matcher: &UsageMatcher,
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    let UsageMatcher::ConfigKey { key, .. } = matcher else {
        return Ok(());
    };
    for (index, line) in scan.lines.iter().enumerate() {
        let Some(column) = config_key_match(line, matcher)? else {
            continue;
        };
        recorder.push(
            contract_id,
            SourceUsage {
                kind: SourceUsageKind::ConfigKey,
                language: scan.language,
                symbol: key.clone(),
                location: SourceLocation {
                    path: scan.file.path.clone(),
                    line: Some((index + 1) as f64),
                    column: Some(column),
                    json_pointer: None,
                },
                excerpt: trim(line).to_owned(),
            },
        )?;
    }
    Ok(())
}

fn match_file_usage(
    scan: &FileScan,
    contract_id: &str,
    matcher: &UsageMatcher,
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    match matcher {
        UsageMatcher::Import { .. } => match_import_usage(scan, contract_id, matcher, recorder),
        UsageMatcher::Call { .. } => match_call_usage(scan, contract_id, matcher, recorder),
        UsageMatcher::ConfigKey { .. } => {
            match_config_key_usage(scan, contract_id, matcher, recorder)
        }
        UsageMatcher::Symbol { .. } => Ok(()),
    }
}

fn match_file_contract(
    scan: &FileScan,
    contract: &SourceUsageContract,
    has_parser: bool,
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    for matcher in &contract.matchers {
        if *matcher_language(matcher) != scan.language {
            continue;
        }
        if has_parser && !is_config_key(matcher) {
            continue;
        }
        match_file_usage(scan, &contract.id, matcher, recorder)?;
    }
    Ok(())
}

fn open_file_scan(file: SourceFile, lines: Vec<String>) -> CoreResult<FileScan> {
    let mut mask_state = MaskState::default();
    let masked_lines: Vec<String> = lines
        .iter()
        .map(|line| mask_code_line(line, &file.language, &mut mask_state))
        .collect();
    let uses = if file.language == SourceLanguage::Php {
        Some(php_uses(&lines, &masked_lines)?)
    } else {
        None
    };
    let imports = file_imports(&file.language, &lines, &masked_lines, uses.as_ref())?;
    let bindings = imports
        .iter()
        .flat_map(|reference| reference.bindings.iter().cloned())
        .collect();
    let ruby_aliases = if file.language == SourceLanguage::Ruby {
        ruby_aliases(&masked_lines)?
    } else {
        Vec::new()
    };
    let php_aliases = uses
        .as_ref()
        .map(|uses| uses.aliases.clone())
        .unwrap_or_default();
    let swift_aliases = if file.language == SourceLanguage::Swift {
        swift_aliases(&masked_lines)?
    } else {
        Vec::new()
    };
    Ok(FileScan {
        language: file.language,
        file,
        lines,
        masked_lines,
        imports,
        bindings,
        ruby_aliases,
        php_aliases,
        swift_aliases,
        ruby_receiver_patterns: RefCell::new(HashMap::new()),
        php_receiver_patterns: RefCell::new(HashMap::new()),
    })
}

fn scan_source_file(
    file: SourceFile,
    contracts: &[SourceUsageContract],
    parser: bool,
    file_system: &dyn crate::types::ScanFileSystem,
    skips: &mut Option<&mut Vec<String>>,
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    if matches!(file.language, SourceLanguage::Ruby | SourceLanguage::Php)
        && checkout_source_ignored(&file.path)
    {
        return Ok(());
    }
    let contents = file_system
        .read_text(&file.absolute_path)
        .map_err(|error| JsError::error(error.to_string()))?;
    recorder.start_file();
    let parsed: Option<ParsedUsages> = if parser {
        parsed_usages(&file, &contents, contracts)?
    } else {
        None
    };
    if let Some(parsed) = &parsed {
        if parsed.analysis_capped
            && let Some(list) = skips.as_mut()
        {
            list.push(usage_analysis_skip(&file.path));
        }
        for (contract_id, usages) in &parsed.by_contract {
            for usage in usages {
                recorder.push(contract_id, usage.clone())?;
            }
        }
        let needs_config_keys = contracts.iter().any(|contract| {
            contract.matchers.iter().any(|matcher| {
                is_config_key(matcher) && *matcher_language(matcher) == file.language
            })
        });
        if !needs_config_keys {
            return Ok(());
        }
    }
    let lines = split_lines(&contents);
    let scan = open_file_scan(file, lines)?;
    for contract in contracts {
        match_file_contract(&scan, contract, parsed.is_some(), recorder)?;
    }
    Ok(())
}

pub(crate) fn walk_language_files(
    root: &str,
    language: SourceLanguage,
    file_system: &dyn crate::types::ScanFileSystem,
    visit: &mut dyn FnMut(SourceFile) -> CoreResult<()>,
) -> CoreResult<()> {
    let relevant: HashSet<SourceLanguage> = [language].into_iter().collect();
    let resolved_root = resolve_path(root);
    let mut error = None;
    walk_usage_files(
        &resolved_root,
        "",
        &relevant,
        file_system,
        visit,
        &mut error,
    )?;
    if let Some(error) = error {
        return Err(error);
    }
    Ok(())
}

pub fn compare_usage_position(left: &SourceUsage, right: &SourceUsage) -> std::cmp::Ordering {
    let path_order = locale_compare(&left.location.path, &right.location.path);
    if path_order != std::cmp::Ordering::Equal {
        return path_order;
    }
    let line_order = left.location.line.unwrap_or(0.0) - right.location.line.unwrap_or(0.0);
    if line_order != 0.0 {
        return if line_order < 0.0 {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        };
    }
    let column_order = left.location.column.unwrap_or(0.0) - right.location.column.unwrap_or(0.0);
    if column_order < 0.0 {
        std::cmp::Ordering::Less
    } else if column_order > 0.0 {
        std::cmp::Ordering::Greater
    } else {
        std::cmp::Ordering::Equal
    }
}

pub fn summarize_usage(
    contracts: &[SourceUsageContract],
    recorder: &UsageRecorder,
) -> CoreResult<Vec<SourceUsageAnalysis>> {
    let mut analyses = Vec::with_capacity(contracts.len());
    for contract in contracts {
        let mut usages = recorder.results(&contract.id)?.to_vec();
        usages.sort_by(compare_usage_position);
        let impact = impact_for(&usages);
        analyses.push(SourceUsageAnalysis {
            contract_id: contract.id.clone(),
            usages,
            impact,
        });
    }
    Ok(analyses)
}

fn analyze_with_file_system(
    root: &str,
    contracts: &[SourceUsageContract],
    parser: bool,
    skips: &mut Option<&mut Vec<String>>,
    file_system: &dyn crate::types::ScanFileSystem,
    mut guard: MemoryGuard,
) -> CoreResult<Vec<SourceUsageAnalysis>> {
    let relevant: HashSet<SourceLanguage> = contracts
        .iter()
        .flat_map(|contract| {
            contract
                .matchers
                .iter()
                .map(|matcher| *matcher_language(matcher))
        })
        .collect();
    let mut recorder = UsageRecorder::new(contracts);
    let resolved_root = resolve_path(root);
    let mut walk_error: Option<JsError> = None;
    {
        let mut visit = |file: SourceFile| -> CoreResult<()> {
            guard.check()?;
            scan_source_file(file, contracts, parser, file_system, skips, &mut recorder)
        };
        walk_usage_files(
            &resolved_root,
            "",
            &relevant,
            file_system,
            &mut visit,
            &mut walk_error,
        )?;
    }
    if let Some(error) = walk_error {
        return Err(error);
    }
    summarize_usage(contracts, &recorder)
}

fn walk_usage_files(
    directory: &str,
    prefix: &str,
    relevant: &HashSet<SourceLanguage>,
    file_system: &dyn crate::types::ScanFileSystem,
    visit: &mut dyn FnMut(SourceFile) -> CoreResult<()>,
    error: &mut Option<JsError>,
) -> CoreResult<()> {
    if error.is_some() {
        return Ok(());
    }
    let entries = match file_system.read_directory(directory) {
        Ok(entries) => entries,
        Err(read_error) if skipped_read(&read_error) => return Ok(()),
        Err(read_error) => {
            *error = Some(JsError::error(read_error.to_string()));
            return Ok(());
        }
    };
    for entry in entries {
        if error.is_some() {
            return Ok(());
        }
        if entry.is_directory {
            if IGNORED_DIRECTORIES.contains(&entry.name.as_str()) {
                continue;
            }
            let child = Path::new(directory)
                .join(&entry.name)
                .to_string_lossy()
                .into_owned();
            let child_prefix = child_posix_path(prefix, &entry.name)?;
            walk_usage_files(&child, &child_prefix, relevant, file_system, visit, error)?;
            continue;
        }
        if !entry.is_file {
            continue;
        }
        let Some(language) = language_for(&entry.name)? else {
            continue;
        };
        if !relevant.contains(&language) {
            continue;
        }
        let path = Path::new(directory)
            .join(&entry.name)
            .to_string_lossy()
            .into_owned();
        let size = match file_system.size(&path) {
            Ok(size) => size,
            Err(read_error) => {
                *error = Some(JsError::error(read_error.to_string()));
                return Ok(());
            }
        };
        if size > MAXIMUM_FILE_BYTES {
            continue;
        }
        let relative = child_posix_path(prefix, &entry.name)?;
        if let Err(visit_error) = visit(SourceFile {
            path: relative,
            absolute_path: path,
            language,
        }) {
            *error = Some(visit_error);
            return Ok(());
        }
    }
    Ok(())
}

/// Finds every use of the given contracts in a repository and summarizes the impact.
pub fn analyze_source_usage_with_options(
    root: &str,
    contracts: &[SourceUsageContract],
    options: &mut SourceUsageOptions<'_>,
) -> CoreResult<Vec<SourceUsageAnalysis>> {
    let default_file_system = NodeFileSystem;
    let file_system = options.file_system.unwrap_or(&default_file_system);
    let parser = options.parser;
    let mut skips = options.skips.take();
    let guard = open_memory_guard(options.memory_statistics.take());
    let result = analyze_with_file_system(root, contracts, parser, &mut skips, file_system, guard);
    options.skips = skips;
    result
}

/// Analyze with a JSON option object, matching the scaffold boundary used by recordings.
pub fn analyze_source_usage(
    root: &str,
    contracts: &[SourceUsageContract],
    options: Option<&Value>,
) -> CoreResult<Vec<SourceUsageAnalysis>> {
    let parser = options
        .and_then(|options| options.get("parser"))
        .and_then(Value::as_bool)
        != Some(false);
    let memory = options
        .and_then(|options| options.get("fileSystem"))
        .and_then(MemoryFileSystem::from_value);
    if let Some(memory) = memory {
        let mut skips = None;
        return analyze_with_file_system(
            root,
            contracts,
            parser,
            &mut skips,
            &memory,
            open_memory_guard(None),
        );
    }
    let mut skips = None;
    let default_file_system = NodeFileSystem;
    analyze_with_file_system(
        root,
        contracts,
        parser,
        &mut skips,
        &default_file_system,
        open_memory_guard(None),
    )
}
