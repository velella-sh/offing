//! Port of `src/usage/dynamic-references.ts`.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::port::collation::locale_compare;
use crate::port::node_file_system::NodeFileSystem;
use crate::port::required::{CoreResult, JsError, js_number};
use crate::port::source_usage::walk_language_files;
use crate::port::usage::checkout::checkout_source_ignored;
use crate::port::usage::file_scan::SourceFile;
use crate::port::usage::masking::{MaskState, mask_code_line};
use crate::port::usage::php::{
    PHP_DYNAMIC_ARGUMENT_REASON, PhpDynamicHit, PhpRequire, PhpScanSkip, php_requires,
    php_variable_calls,
};
use crate::port::usage::ruby_invocations::{RubyKind, RubyScanSkip, ruby_invocations};
use crate::port::usage::support::{regex, split_lines, trim, utf16_index};
use crate::types::{ScanFileSystem, SourceLanguage};

const RUBY_DYNAMIC_REASON: &str =
    "the argument is not a string literal, so Offing does not attribute it to a gem";
const DART_DYNAMIC_REASON: &str =
    "the runtime lookup cannot be attributed statically to a Dart package or API";
const SWIFT_DYNAMIC_REASON: &str =
    "the runtime lookup cannot be attributed statically to a Swift package or API";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RubyDynamicReference {
    pub path: String,
    pub line: f64,
    pub column: f64,
    pub reference: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhpDynamicReference {
    pub path: String,
    pub line: f64,
    pub column: f64,
    pub reference: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DartDynamicReference {
    pub path: String,
    pub line: f64,
    pub column: f64,
    pub reference: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SwiftDynamicReference {
    pub path: String,
    pub line: f64,
    pub column: f64,
    pub reference: String,
    pub reason: String,
}

fn read_lines(file: &SourceFile, file_system: &dyn ScanFileSystem) -> CoreResult<Vec<String>> {
    let contents = file_system
        .read_text(&file.absolute_path)
        .map_err(|error| JsError::error(error.to_string()))?;
    Ok(split_lines(&contents))
}

fn mask_lines(lines: &[String], language: &SourceLanguage) -> Vec<String> {
    let mut state = MaskState::default();
    lines
        .iter()
        .map(|line| mask_code_line(line, language, &mut state))
        .collect()
}

/// `require`, `load`, `gem`, and `autoload` whose argument is not a literal, plus scan skips.
pub fn find_ruby_dynamic_references(
    root: &str,
    file_system: Option<&dyn ScanFileSystem>,
) -> CoreResult<Vec<RubyDynamicReference>> {
    let default_fs = NodeFileSystem;
    let file_system = file_system.unwrap_or(&default_fs);
    let mut found = Vec::new();
    walk_language_files(root, SourceLanguage::Ruby, file_system, &mut |file| {
        if checkout_source_ignored(&file.path) {
            return Ok(());
        }
        let lines = read_lines(&file, file_system)?;
        let masked_lines = mask_lines(&lines, &SourceLanguage::Ruby);
        let scan = ruby_invocations(&lines, &masked_lines)?;
        for RubyScanSkip {
            line,
            column,
            reference,
            reason,
        } in scan.skips
        {
            found.push(RubyDynamicReference {
                path: file.path.clone(),
                line,
                column,
                reference,
                reason,
            });
        }
        for invocation in scan.invocations {
            if invocation.kind == RubyKind::RequireRelative
                || !matches!(
                    invocation.argument,
                    crate::port::usage::ruby_invocations::RubyArgument::Dynamic
                )
            {
                continue;
            }
            found.push(RubyDynamicReference {
                path: file.path.clone(),
                line: invocation.line,
                column: invocation.keyword_column,
                reference: invocation.reference,
                reason: RUBY_DYNAMIC_REASON.to_owned(),
            });
        }
        Ok(())
    })?;
    found.sort_by(|left, right| {
        locale_compare(&left.path, &right.path)
            .then_with(|| left.line.total_cmp(&right.line))
            .then_with(|| left.column.total_cmp(&right.column))
            .then_with(|| locale_compare(&left.reference, &right.reference))
    });
    Ok(found)
}

/// `require`, `include`, dynamic calls, plus scan skips in PHP source.
pub fn find_php_dynamic_references(
    root: &str,
    file_system: Option<&dyn ScanFileSystem>,
) -> CoreResult<Vec<serde_json::Value>> {
    let default_fs = NodeFileSystem;
    let file_system = file_system.unwrap_or(&default_fs);
    let mut found = Vec::new();
    walk_language_files(root, SourceLanguage::Php, file_system, &mut |file| {
        if checkout_source_ignored(&file.path) {
            return Ok(());
        }
        let lines = read_lines(&file, file_system)?;
        let masked_lines = mask_lines(&lines, &SourceLanguage::Php);
        let scan = php_requires(&lines, &masked_lines)?;
        for PhpScanSkip {
            line,
            column,
            reference,
            reason,
        } in scan.skips
        {
            found.push(PhpDynamicReference {
                path: file.path.clone(),
                line,
                column,
                reference,
                reason,
            });
        }
        for PhpRequire {
            line,
            keyword_column,
            reference,
            argument,
        } in scan.requires
        {
            if matches!(argument, crate::port::usage::php::PhpArgument::Dynamic) {
                found.push(PhpDynamicReference {
                    path: file.path.clone(),
                    line,
                    column: keyword_column,
                    reference,
                    reason: PHP_DYNAMIC_ARGUMENT_REASON.to_owned(),
                });
            }
        }
        for PhpDynamicHit {
            line,
            column,
            reference,
            reason,
        } in php_variable_calls(&lines, &masked_lines)?
        {
            found.push(PhpDynamicReference {
                path: file.path.clone(),
                line,
                column,
                reference,
                reason,
            });
        }
        Ok(())
    })?;
    unique_php_dynamic_references(&found)
        .into_iter()
        .map(|hit| serde_json::to_value(hit).map_err(|error| JsError::error(error.to_string())))
        .collect()
}

/// One hit per path, line, column, reference, and reason, sorted so output is stable.
pub fn unique_php_dynamic_references(found: &[PhpDynamicReference]) -> Vec<PhpDynamicReference> {
    let mut unique: IndexMap<String, PhpDynamicReference> = IndexMap::new();
    for hit in found {
        let key = format!(
            "{}:{}:{}:{}:{}",
            hit.path,
            js_number(hit.line),
            js_number(hit.column),
            hit.reference,
            hit.reason
        );
        if !unique.contains_key(&key) {
            unique.insert(key, hit.clone());
        }
    }
    let mut values: Vec<PhpDynamicReference> = unique.into_values().collect();
    values.sort_by(|left, right| {
        locale_compare(&left.path, &right.path)
            .then_with(|| left.line.total_cmp(&right.line))
            .then_with(|| left.column.total_cmp(&right.column))
            .then_with(|| locale_compare(&left.reference, &right.reference))
    });
    values
}

/// Runtime lookup forms in Dart source that cannot be assigned to a package safely.
pub fn find_dart_dynamic_references(
    root: &str,
    file_system: Option<&dyn ScanFileSystem>,
) -> CoreResult<Vec<DartDynamicReference>> {
    let default_fs = NodeFileSystem;
    let file_system = file_system.unwrap_or(&default_fs);
    let lookup = regex(r"(?<![A-Za-z0-9_])Function\s*\.\s*apply\s*\(")?;
    let mirror_lookup =
        regex(r"(?<![A-Za-z0-9_])(?:reflect|reflectClass|reflectType|currentMirrorSystem)\s*\(")?;
    let import_line = regex(r"^\s*import(?![A-Za-z0-9_])")?;
    let mirrors_import = regex(r#"^\s*import\s*['"]dart:mirrors['"]"#)?;
    let mut found = Vec::new();
    walk_language_files(root, SourceLanguage::Dart, file_system, &mut |file| {
        if checkout_source_ignored(&file.path) {
            return Ok(());
        }
        let lines = read_lines(&file, file_system)?;
        let masked_lines = mask_lines(&lines, &SourceLanguage::Dart);
        let mirrors = lines.iter().enumerate().any(|(index, line)| {
            masked_lines
                .get(index)
                .is_some_and(|masked| import_line.is_match(masked).unwrap_or(false))
                && mirrors_import.is_match(line).unwrap_or(false)
        });
        let patterns: Vec<&fancy_regex::Regex> = if mirrors {
            vec![&lookup, &mirror_lookup]
        } else {
            vec![&lookup]
        };
        for (index, masked) in masked_lines.iter().enumerate() {
            for pattern in &patterns {
                for found_match in pattern.find_iter(masked) {
                    let found_match =
                        found_match.map_err(|error| JsError::error(error.to_string()))?;
                    let column = utf16_index(masked, found_match.start()) + 1;
                    found.push(DartDynamicReference {
                        path: file.path.clone(),
                        line: (index + 1) as f64,
                        column: column as f64,
                        reference: trim(lines.get(index).map_or("", String::as_str)).to_owned(),
                        reason: DART_DYNAMIC_REASON.to_owned(),
                    });
                }
            }
        }
        Ok(())
    })?;
    found.sort_by(|left, right| {
        locale_compare(&left.path, &right.path)
            .then_with(|| left.line.total_cmp(&right.line))
            .then_with(|| left.column.total_cmp(&right.column))
    });
    Ok(found)
}

/// Runtime Objective-C lookup forms in Swift source that cannot be attributed safely.
pub fn find_swift_dynamic_references(
    root: &str,
    file_system: Option<&dyn ScanFileSystem>,
) -> CoreResult<Vec<SwiftDynamicReference>> {
    let default_fs = NodeFileSystem;
    let file_system = file_system.unwrap_or(&default_fs);
    let lookup = regex(
        r"(?<![A-Za-z0-9_])(?:NSClassFromString|NSProtocolFromString|NSSelectorFromString|Selector|objc_getClass|sel_registerName|dlsym)\s*\(",
    )?;
    let mut found = Vec::new();
    walk_language_files(root, SourceLanguage::Swift, file_system, &mut |file| {
        if checkout_source_ignored(&file.path) {
            return Ok(());
        }
        let lines = read_lines(&file, file_system)?;
        let masked_lines = mask_lines(&lines, &SourceLanguage::Swift);
        for (index, masked) in masked_lines.iter().enumerate() {
            for found_match in lookup.find_iter(masked) {
                let found_match = found_match.map_err(|error| JsError::error(error.to_string()))?;
                let column = utf16_index(masked, found_match.start()) + 1;
                found.push(SwiftDynamicReference {
                    path: file.path.clone(),
                    line: (index + 1) as f64,
                    column: column as f64,
                    reference: trim(lines.get(index).map_or("", String::as_str)).to_owned(),
                    reason: SWIFT_DYNAMIC_REASON.to_owned(),
                });
            }
        }
        Ok(())
    })?;
    found.sort_by(|left, right| {
        locale_compare(&left.path, &right.path)
            .then_with(|| left.line.total_cmp(&right.line))
            .then_with(|| left.column.total_cmp(&right.column))
    });
    Ok(found)
}
