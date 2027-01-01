use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use offing::differential::{Outcome, replay};
use offing::port::cle_ingest::matching_cle_events;
use offing::port::detector_inputs::{
    declares_input, detector_sparse_patterns, trim_trailing_slashes,
};
use offing::port::diff::{
    DiffResult, compare_findings, parse_range, render_diff_text, stderr_message,
};
use offing::port::engine::detect::{
    EngineDetector, build_repo_file_index, content_hashes_equal, default_confidence,
    fingerprints_equal, should_disable_cache_for_detector,
};
use offing::port::kube_target::newest_allowed;
use offing::port::required::{CoreResult, JsError as _JsError};
use offing::port::source_usage::{SourceUsageOptions, analyze_source_usage_with_options};
use offing::port::usage::checkout::checkout_source_ignored;
use offing::port::usage::config_keys::config_key_match;
use offing::port::usage::dart::dart_imports;
use offing::port::usage::dynamic_references::{
    find_dart_dynamic_references, find_php_dynamic_references, find_ruby_dynamic_references,
    find_swift_dynamic_references,
};
use offing::port::usage::file_scan::SourceFile;
use offing::port::usage::guard_symbols::GuardSymbols;
use offing::port::usage::impact::impact_for;
use offing::port::usage::import_readers::file_imports;
use offing::port::usage::imports::ImportReference;
use offing::port::usage::javascript::analyze_javascript_file;
use offing::port::usage::javascript_imports::javascript_imports;
use offing::port::usage::masking::{MaskState, mask_code_line};
use offing::port::usage::module_matches::module_matches;
use offing::port::usage::parsers::analyze_guard_symbols;
use offing::port::usage::php::{
    PhpAlias, php_call_forms, php_requires, php_uses, php_variable_calls,
};
use offing::port::usage::python::analyze_python_source;
use offing::port::usage::ruby::{RubyAlias, ruby_aliases, ruby_receivers};
use offing::port::usage::ruby_invocations::ruby_invocations;
use offing::port::usage::rust::rust_imports;
use offing::port::usage::usage_results::ParsedUsages;
use offing::types::{
    DetectorContext, DetectorFinding, DetectorInputs, Finding, ScanFileSystem, SourceLanguage,
    SourceUsage, SourceUsageContract, UsageMatcher,
};
use serde::Serialize;
use serde_json::{Map, Value, json};

const RECORDING: &str = include_str!("../../../rust/module-cases/usage.json");

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn normalize(value: Value) -> Value {
    match value {
        Value::Number(number) => {
            if let Some(float) = number.as_f64()
                && number.is_f64()
                && float.is_finite()
                && float.fract() == 0.0
                && float.abs() <= 9_007_199_254_740_992.0
            {
                return Value::Number(serde_json::Number::from(float as i64));
            }
            Value::Number(number)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(normalize).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, item)| (key, normalize(item)))
                .collect(),
        ),
        other => other,
    }
}

fn value_outcome<T: Serialize>(value: T) -> Result<Outcome, String> {
    let value = serde_json::to_value(value).map_err(|error| error.to_string())?;
    Ok(Outcome::Value {
        value: normalize(value),
    })
}

fn result_value<T: Serialize>(result: CoreResult<T>) -> Result<Outcome, String> {
    match result {
        Ok(value) => value_outcome(value),
        Err(error) => Ok(Outcome::Error {
            name: error.name,
            message: error.message,
            code: error.code,
        }),
    }
}

fn text<'a>(input: &'a Value, key: &str) -> Result<&'a str, String> {
    input
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("input `{key}` must be a string"))
}

fn strings(input: &Value, key: &str) -> Result<Vec<String>, String> {
    input
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("input `{key}` must be an array"))?
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("input `{key}` entries must be strings"))
        })
        .collect()
}

fn parse_language(value: &str) -> Result<SourceLanguage, String> {
    serde_json::from_value(Value::String(value.to_owned()))
        .map_err(|error| format!("invalid language `{value}`: {error}"))
}

fn parse_contracts(input: &Value) -> Result<Vec<SourceUsageContract>, String> {
    serde_json::from_value(
        input
            .get("contracts")
            .cloned()
            .ok_or_else(|| "input `contracts` must be an array".to_owned())?,
    )
    .map_err(|error| format!("invalid contracts: {error}"))
}

fn masked_lines(lines: &[String], language: &SourceLanguage) -> Vec<String> {
    let mut state = MaskState::default();
    lines
        .iter()
        .map(|line| mask_code_line(line, language, &mut state))
        .collect()
}

struct TempTree {
    root: PathBuf,
}

impl TempTree {
    fn from_input(input: &Value) -> Result<Self, String> {
        let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("offing-usage-module-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
        if let Some(files) = input.get("files").and_then(Value::as_object) {
            for (path, contents) in files {
                let target = root.join(path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
                }
                let contents = contents
                    .as_str()
                    .ok_or_else(|| "file contents must be strings".to_owned())?;
                std::fs::write(&target, contents).map_err(|error| error.to_string())?;
            }
        }
        Ok(Self { root })
    }

    fn path(&self) -> &str {
        self.root.to_str().unwrap_or("")
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

struct JsonDetector {
    api_version: String,
    id: String,
    inputs: Option<DetectorInputs>,
}

impl EngineDetector for JsonDetector {
    fn api_version(&self) -> &str {
        &self.api_version
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn inputs(&self) -> Option<&DetectorInputs> {
        self.inputs.as_ref()
    }
    fn scan(&self, _context: &DetectorContext) -> CoreResult<Vec<DetectorFinding>> {
        Ok(Vec::new())
    }
}

fn parsed_outcome(parsed: Option<ParsedUsages>) -> Result<Outcome, String> {
    let Some(parsed) = parsed else {
        return Ok(Outcome::Undefined);
    };
    let entries: Vec<Value> = parsed
        .by_contract
        .into_iter()
        .map(|(id, usages)| {
            let usages = serde_json::to_value(usages).map_err(|error| error.to_string())?;
            Ok(json!([id, usages]))
        })
        .collect::<Result<_, String>>()?;
    let mut object = Map::new();
    object.insert("entries".into(), Value::Array(entries));
    if parsed.analysis_capped {
        object.insert("analysisCapped".into(), Value::Bool(true));
    }
    Ok(Outcome::Value {
        value: normalize(Value::Object(object)),
    })
}

fn adapter(input: &Value) -> Result<Outcome, String> {
    let op = text(input, "op")?;
    match op {
        "mask" => {
            let language = parse_language(text(input, "language")?)?;
            let lines = strings(input, "lines")?;
            value_outcome(masked_lines(&lines, &language))
        }
        "imports" => {
            let language = parse_language(text(input, "language")?)?;
            let lines = strings(input, "lines")?;
            let masked = masked_lines(&lines, &language);
            let uses = if language == SourceLanguage::Php {
                Some(php_uses(&lines, &masked).map_err(|error| error.message)?)
            } else {
                None
            };
            result_value(file_imports(&language, &lines, &masked, uses.as_ref()))
        }
        "js.imports" => {
            let lines = strings(input, "lines")?;
            let mut references: Vec<ImportReference> = Vec::new();
            for (index, line) in lines.iter().enumerate() {
                references.extend(
                    javascript_imports(line, (index + 1) as f64).map_err(|error| error.message)?,
                );
            }
            value_outcome(references)
        }
        "ruby.invocations" => {
            let lines = strings(input, "lines")?;
            let masked = masked_lines(&lines, &SourceLanguage::Ruby);
            result_value(ruby_invocations(&lines, &masked))
        }
        "ruby.aliases" => {
            let lines = strings(input, "lines")?;
            let masked = masked_lines(&lines, &SourceLanguage::Ruby);
            result_value(ruby_aliases(&masked))
        }
        "ruby.receivers" => {
            let aliases: Vec<RubyAlias> = serde_json::from_value(
                input
                    .get("aliases")
                    .cloned()
                    .unwrap_or(Value::Array(Vec::new())),
            )
            .map_err(|error| error.to_string())?;
            value_outcome(ruby_receivers(text(input, "target")?, &aliases))
        }
        "php.uses" => {
            let lines = strings(input, "lines")?;
            let masked = masked_lines(&lines, &SourceLanguage::Php);
            result_value(php_uses(&lines, &masked))
        }
        "php.requires" => {
            let lines = strings(input, "lines")?;
            let masked = masked_lines(&lines, &SourceLanguage::Php);
            result_value(php_requires(&lines, &masked))
        }
        "php.variableCalls" => {
            let lines = strings(input, "lines")?;
            let masked = masked_lines(&lines, &SourceLanguage::Php);
            result_value(php_variable_calls(&lines, &masked))
        }
        "php.callForms" => {
            let aliases: Vec<PhpAlias> = serde_json::from_value(
                input
                    .get("aliases")
                    .cloned()
                    .unwrap_or(Value::Array(Vec::new())),
            )
            .map_err(|error| error.to_string())?;
            value_outcome(php_call_forms(text(input, "target")?, &aliases))
        }
        "rust.imports" => {
            let lines = strings(input, "lines")?;
            let masked = masked_lines(&lines, &SourceLanguage::Rust);
            result_value(rust_imports(&lines, &masked))
        }
        "dart.imports" => {
            let lines = strings(input, "lines")?;
            let masked = masked_lines(&lines, &SourceLanguage::Dart);
            result_value(dart_imports(&lines, &masked))
        }
        "moduleMatches" => value_outcome(module_matches(
            text(input, "actual")?,
            text(input, "expected")?,
            &parse_language(text(input, "language")?)?,
        )),
        "configKeyMatch" => {
            let matcher: UsageMatcher = serde_json::from_value(
                input
                    .get("matcher")
                    .cloned()
                    .ok_or_else(|| "input `matcher` is required".to_owned())?,
            )
            .map_err(|error| error.to_string())?;
            match config_key_match(text(input, "line")?, &matcher).map_err(|error| error.message)? {
                Some(column) => value_outcome(column),
                None => value_outcome(Value::Null),
            }
        }
        "impactFor" => {
            let usages: Vec<SourceUsage> = serde_json::from_value(
                input
                    .get("usages")
                    .cloned()
                    .ok_or_else(|| "input `usages` is required".to_owned())?,
            )
            .map_err(|error| error.to_string())?;
            value_outcome(impact_for(&usages))
        }
        "checkoutIgnored" => value_outcome(checkout_source_ignored(text(input, "path")?)),
        "guard" => match analyze_guard_symbols(text(input, "path")?, text(input, "source")?)
            .map_err(|error| error.message)?
        {
            Some(symbols) => value_outcome(symbols),
            None => Ok(Outcome::Undefined),
        },
        "analyze.js" => {
            let language = parse_language(
                input
                    .get("language")
                    .and_then(Value::as_str)
                    .unwrap_or("javascript"),
            )?;
            let contracts = parse_contracts(input)?;
            let parsed = analyze_javascript_file(
                text(input, "path")?,
                language,
                text(input, "source")?,
                &contracts,
            )
            .map_err(|error| error.message)?;
            parsed_outcome(parsed)
        }
        "analyze.py" => {
            let contracts = parse_contracts(input)?;
            let parsed =
                analyze_python_source(text(input, "path")?, text(input, "source")?, &contracts)
                    .map_err(|error| error.message)?;
            parsed_outcome(parsed)
        }
        "source" => {
            let tree = TempTree::from_input(input)?;
            let contracts = parse_contracts(input)?;
            let parser = input.get("parser").and_then(Value::as_bool) != Some(false);
            let collect_skips = input
                .get("collectSkips")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let mut skips = Vec::new();
            let mut options = SourceUsageOptions {
                parser,
                file_system: None,
                skips: if collect_skips {
                    Some(&mut skips)
                } else {
                    None
                },
                memory_statistics: None,
            };
            let analyses = analyze_source_usage_with_options(tree.path(), &contracts, &mut options)
                .map_err(|error| error.message)?;
            value_outcome(json!({ "analyses": analyses, "skips": skips }))
        }
        "dynamic" => {
            let tree = TempTree::from_input(input)?;
            match text(input, "language")? {
                "ruby" => {
                    result_value(find_ruby_dynamic_references(tree.path(), None).map_err(to_js))
                }
                "php" => {
                    result_value(find_php_dynamic_references(tree.path(), None).map_err(to_js))
                }
                "dart" => {
                    result_value(find_dart_dynamic_references(tree.path(), None).map_err(to_js))
                }
                "swift" => {
                    result_value(find_swift_dynamic_references(tree.path(), None).map_err(to_js))
                }
                other => Err(format!("unknown dynamic language {other}")),
            }
        }
        "detectorInputs" => match text(input, "call")? {
            "trim" => value_outcome(trim_trailing_slashes(text(input, "value")?)),
            "declares" => {
                let declarations: DetectorInputs = serde_json::from_value(
                    input
                        .get("inputs")
                        .cloned()
                        .ok_or_else(|| "input `inputs` is required".to_owned())?,
                )
                .map_err(|error| error.to_string())?;
                result_value(declares_input(&declarations, text(input, "path")?))
            }
            "sparse" => {
                let declarations: Vec<DetectorInputs> = serde_json::from_value(
                    input
                        .get("declarations")
                        .cloned()
                        .ok_or_else(|| "input `declarations` is required".to_owned())?,
                )
                .map_err(|error| error.to_string())?;
                result_value(detector_sparse_patterns(&declarations))
            }
            other => Err(format!("unknown detectorInputs call {other}")),
        },
        "engineHelpers" => match text(input, "call")? {
            "buildRepoFileIndex" => {
                let files = strings(input, "repoFiles")?;
                let index = build_repo_file_index(&files);
                let by_base: Vec<Value> = index
                    .by_base_name
                    .into_iter()
                    .map(|(key, paths)| json!([key, paths]))
                    .collect();
                let by_extension: Vec<Value> = index
                    .by_extension
                    .into_iter()
                    .map(|(key, paths)| json!([key, paths]))
                    .collect();
                value_outcome(json!({
                    "byBaseName": by_base,
                    "byExtension": by_extension,
                    "all": index.all,
                }))
            }
            "fingerprintsEqual" => {
                let recorded = input
                    .get("recorded")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let live: Vec<Option<Value>> = input
                    .get("live")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|value| if value.is_null() { None } else { Some(value) })
                    .collect();
                value_outcome(fingerprints_equal(&recorded, &live))
            }
            "contentHashesEqual" => {
                let recorded = input
                    .get("recorded")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let live = input
                    .get("live")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                value_outcome(content_hashes_equal(&recorded, &live))
            }
            "defaultConfidence" => {
                let finding: DetectorFinding = serde_json::from_value(
                    input
                        .get("finding")
                        .cloned()
                        .ok_or_else(|| "input `finding` is required".to_owned())?,
                )
                .map_err(|error| error.to_string())?;
                result_value(default_confidence(&finding))
            }
            "shouldDisable" => {
                let raw = input
                    .get("detector")
                    .ok_or_else(|| "input `detector` is required".to_owned())?;
                let detector = JsonDetector {
                    api_version: raw
                        .get("apiVersion")
                        .and_then(Value::as_str)
                        .unwrap_or("offing.detector.v1")
                        .to_owned(),
                    id: raw
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or("fixture")
                        .to_owned(),
                    inputs: raw
                        .get("inputs")
                        .cloned()
                        .map(serde_json::from_value)
                        .transpose()
                        .map_err(|error| error.to_string())?,
                };
                value_outcome(should_disable_cache_for_detector(&detector))
            }
            other => Err(format!("unknown engineHelpers call {other}")),
        },
        "diffHelpers" => match text(input, "call")? {
            "parseRange" => result_value(
                parse_range(text(input, "range")?)
                    .map(|(base, head)| json!({ "base": base, "head": head })),
            ),
            "compareFindings" => {
                let base: Vec<Finding> = serde_json::from_value(
                    input
                        .get("base")
                        .cloned()
                        .unwrap_or(Value::Array(Vec::new())),
                )
                .map_err(|error| error.to_string())?;
                let head: Vec<Finding> = serde_json::from_value(
                    input
                        .get("head")
                        .cloned()
                        .unwrap_or(Value::Array(Vec::new())),
                )
                .map_err(|error| error.to_string())?;
                let result = compare_findings(&base, &head).map_err(|error| error.message)?;
                value_outcome(json!({
                    "introduced": result.introduced,
                    "fixed": result.fixed,
                    "unchanged": result.unchanged,
                }))
            }
            "renderDiffText" => {
                let result: DiffResult = serde_json::from_value(
                    input
                        .get("result")
                        .cloned()
                        .ok_or_else(|| "input `result` is required".to_owned())?,
                )
                .map_err(|error| error.to_string())?;
                value_outcome(render_diff_text(&result))
            }
            "stderrMessage" => {
                let raw = input.get("error").cloned().unwrap_or(Value::Null);
                let error = if let Some(buffer) = raw.get("buffer").and_then(Value::as_str) {
                    let bytes: Vec<Value> =
                        buffer.as_bytes().iter().map(|byte| json!(*byte)).collect();
                    json!({ "stderr": bytes })
                } else {
                    raw
                };
                match stderr_message((!error.is_null()).then_some(&error)) {
                    Some(message) => value_outcome(message),
                    None => value_outcome(Value::Null),
                }
            }
            other => Err(format!("unknown diffHelpers call {other}")),
        },
        "kube" => match text(input, "call")? {
            "newestAllowed" => match newest_allowed(text(input, "constraint")?) {
                Some((major, minor)) => value_outcome(json!([major, minor])),
                None => value_outcome(Value::Null),
            },
            other => Err(format!("unknown kube call {other}")),
        },
        "cleEvents" => {
            let document = input
                .get("document")
                .cloned()
                .ok_or_else(|| "input `document` is required".to_owned())?;
            let events = matching_cle_events(
                &document,
                text(input, "purl")?,
                text(input, "version")?,
                text(input, "asOf")?,
            )
            .map_err(|error| error.message)?;
            value_outcome(events)
        }
        other => Err(format!("unknown usage fixture op: {other}")),
    }
}

fn to_js(error: _JsError) -> _JsError {
    error
}

#[test]
fn replays_the_source_usage_module_fixtures() {
    replay(RECORDING, adapter).unwrap();
}

#[test]
fn covers_usage_languages_and_edge_cases() {
    let recording: Value = serde_json::from_str(RECORDING).unwrap();
    let cases = recording["cases"].as_array().unwrap();
    let ids: std::collections::HashSet<&str> = cases
        .iter()
        .filter_map(|case| case["id"].as_str())
        .collect();
    for expected in [
        "mask-ruby-heredoc",
        "mask-swift-nested",
        "imports-php",
        "imports-rust-multiline",
        "analyze-js-alias",
        "analyze-python-symbol-option",
        "source-python-config",
        "source-go",
        "source-ruby",
        "source-php",
        "source-rust",
        "dynamic-php",
        "guard-csharp",
    ] {
        assert!(ids.contains(expected), "missing {expected}");
    }
    assert_eq!(cases.len(), 70);
}

#[allow(dead_code)]
fn _unused(_: &dyn ScanFileSystem, _: Option<GuardSymbols>, _: SourceFile, _: SourceUsageContract) {
}
