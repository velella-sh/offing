use offing::differential::{Outcome, replay};
use offing::port::detectors::cpp::parse_cmakelists;
use offing::port::detectors::cpp::parse_conan;
use offing::port::detectors::dart::index as dart_index;
use offing::port::detectors::dart::parse_dart_constraint;
use offing::port::detectors::dart::parse_fvm;
use offing::port::detectors::dart::parse_pubspec;
use offing::port::detectors::dart::parse_pubspec_lock;
use offing::port::detectors::elixir::parse_elixir_runtime;
use offing::port::detectors::elixir::parse_mix_exs;
use offing::port::detectors::elixir::parse_mix_lock;
use offing::port::detectors::game_engines::parse_godot;
use offing::port::detectors::game_engines::parse_unity;
use offing::port::detectors::more_languages::parse as more_parse;
use offing::port::detectors::package_support::impact_for;
use offing::port::detectors::special_support::SpecialUsageBoundary;
use offing::port::detectors::swift::parse_package_resolved;
use offing::port::detectors::swift::parse_package_swift;
use offing::port::detectors::swift::parse_swift_toolchain;
use offing::port::detectors::swift::parse_xcode_project;
use offing::port::detectors::{
    browser_extensions, cpp, elixir, game_engines, more_languages, swift,
};
use offing::port::required::{CoreResult, JsError};
use offing::port::upgrade::dart_sdk;
use offing::types::{DetectorContext, SourceUsage, SourceUsageAnalysis, SourceUsageContract};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const SPECIAL: &str = include_str!("../../../rust/module-cases/special-detectors.json");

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

fn text<'a>(input: &'a Value, key: &str) -> Result<&'a str, String> {
    input
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("input `{key}` must be a string"))
}

fn error_outcome(error: JsError) -> Result<Outcome, String> {
    Ok(Outcome::Error {
        name: error.name,
        message: error.message,
        code: error.code,
    })
}

fn value_outcome<T: Serialize>(value: T) -> Result<Outcome, String> {
    let value = serde_json::to_value(value).map_err(|error| error.to_string())?;
    Ok(Outcome::Value {
        value: normalize(value),
    })
}

fn option_outcome<T: Serialize>(value: Option<T>) -> Result<Outcome, String> {
    match value {
        Some(value) => value_outcome(value),
        None => Ok(Outcome::Undefined),
    }
}

fn result_value<T: Serialize>(result: CoreResult<T>) -> Result<Outcome, String> {
    match result {
        Ok(value) => value_outcome(value),
        Err(error) => error_outcome(error),
    }
}

fn result_option<T: Serialize>(result: CoreResult<Option<T>>) -> Result<Outcome, String> {
    match result {
        Ok(value) => option_outcome(value),
        Err(error) => error_outcome(error),
    }
}

fn temp_repo(files: &Value) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("offing-special-{}-{id}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    if let Some(entries) = files.as_object() {
        for (name, contents) in entries {
            if let Some(contents) = contents.as_str() {
                let path = root.join(name);
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(path, contents).unwrap();
            }
        }
    }
    root
}

fn context_for(root: &Path) -> DetectorContext {
    DetectorContext {
        root: root.to_string_lossy().into_owned(),
        scanned_at: None,
    }
}

fn rules_from(input: &Value) -> Option<Vec<Value>> {
    input.get("rules").and_then(Value::as_array).cloned()
}

#[derive(Default)]
struct RecordedBoundary {
    analyses: HashMap<String, Vec<SourceUsage>>,
    dart_dynamic: Vec<Value>,
    swift_dynamic: Vec<Value>,
}

impl RecordedBoundary {
    fn from_input(input: &Value) -> Result<Self, String> {
        let mut boundary = Self::default();
        let Some(injected) = input.get("injected") else {
            return Ok(boundary);
        };
        if let Some(analyses) = injected.get("analyses").and_then(Value::as_object) {
            for (id, usages) in analyses {
                let parsed = usages
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|usage| {
                        serde_json::from_value::<SourceUsage>(usage.clone())
                            .map_err(|error| error.to_string())
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                boundary.analyses.insert(id.clone(), parsed);
            }
        }
        if let Some(items) = injected.get("dartDynamic").and_then(Value::as_array) {
            boundary.dart_dynamic = items.clone();
        }
        if let Some(items) = injected.get("swiftDynamic").and_then(Value::as_array) {
            boundary.swift_dynamic = items.clone();
        }
        Ok(boundary)
    }
}

impl SpecialUsageBoundary for RecordedBoundary {
    fn analyze(
        &self,
        _root: &str,
        contracts: &[SourceUsageContract],
        _options: Option<&Value>,
    ) -> CoreResult<Vec<SourceUsageAnalysis>> {
        Ok(contracts
            .iter()
            .map(|contract| {
                let usages = self.analyses.get(&contract.id).cloned().unwrap_or_default();
                SourceUsageAnalysis {
                    contract_id: contract.id.clone(),
                    impact: impact_for(&usages),
                    usages,
                }
            })
            .collect())
    }

    fn find_dart_dynamic_references(&self, _root: &str) -> CoreResult<Vec<Value>> {
        Ok(self.dart_dynamic.clone())
    }

    fn find_swift_dynamic_references(&self, _root: &str) -> CoreResult<Vec<Value>> {
        Ok(self.swift_dynamic.clone())
    }
}

fn adapter(input: &Value) -> Result<Outcome, String> {
    let op = text(input, "op")?;
    match op {
        "browser.parse" => result_option(browser_extensions::parse::parse_browser_extensions(
            text(input, "text")?,
        )),
        "browser.analyze" => {
            let repo = temp_repo(input.get("files").unwrap_or(&Value::Null));
            let result = browser_extensions::scan(&context_for(&repo));
            let _ = std::fs::remove_dir_all(&repo);
            result_value(result)
        }
        "cpp.parseCmake" => result_value(parse_cmakelists::parse_cmake_lists(text(input, "text")?)),
        "cpp.parseConanTxt" => result_value(parse_conan::parse_conanfile_txt(text(input, "text")?)),
        "cpp.parseConanPy" => result_value(parse_conan::parse_conanfile_py(text(input, "text")?)),
        "cpp.analyze" => {
            let repo = temp_repo(input.get("files").unwrap_or(&Value::Null));
            let context = context_for(&repo);
            let result = match rules_from(input) {
                Some(rules) => cpp::index::analyze_with_rules(&context, &rules),
                None => cpp::index::analyze(&context),
            };
            let _ = std::fs::remove_dir_all(&repo);
            result_value(result)
        }
        "dart.constraint" => result_option(parse_dart_constraint::allowed_dart_lines(text(
            input, "text",
        )?)),
        "dart.parseFvmrc" => result_value(parse_fvm::parse_fvmrc(text(input, "text")?)),
        "dart.parseFvmConfig" => {
            result_value(parse_fvm::parse_fvm_config_json(text(input, "text")?))
        }
        "dart.parsePubspec" => result_value(parse_pubspec::parse_pubspec(text(input, "text")?)),
        "dart.parsePubspecLock" => {
            result_value(parse_pubspec_lock::parse_pubspec_lock(text(input, "text")?))
        }
        "dart.analyze" => {
            let repo = temp_repo(input.get("files").unwrap_or(&Value::Null));
            let context = context_for(&repo);
            let boundary = RecordedBoundary::from_input(input)?;
            let result = match rules_from(input) {
                Some(rules) => {
                    dart_index::analyze_with_rules_and_usage(&context, &rules, &boundary)
                }
                None => dart_index::analyze(&context),
            };
            let _ = std::fs::remove_dir_all(&repo);
            result_value(result)
        }
        "elixir.parseToolVersions" => match input.get("fn").and_then(Value::as_str) {
            Some("elixirVersion") => {
                value_outcome(parse_elixir_runtime::elixir_version(text(input, "text")?))
            }
            Some("otp") => option_outcome(parse_elixir_runtime::otp_from_elixir_pin(text(
                input, "text",
            )?)),
            _ => result_value(parse_elixir_runtime::parse_tool_versions(text(
                input, "text",
            )?)),
        },
        "elixir.parseMixExs" => result_value(parse_mix_exs::parse_mix_exs(text(input, "text")?)),
        "elixir.parseMixLock" => result_value(parse_mix_lock::parse_mix_lock(text(input, "text")?)),
        "elixir.analyze" => {
            let repo = temp_repo(input.get("files").unwrap_or(&Value::Null));
            let context = context_for(&repo);
            let result = match rules_from(input) {
                Some(rules) => elixir::index::analyze_with_rules(&context, &rules),
                None => elixir::index::analyze(&context),
            };
            let _ = std::fs::remove_dir_all(&repo);
            result_value(result)
        }
        "game.parse" => match input.get("fn").and_then(Value::as_str) {
            Some("unity") => result_value(parse_unity::parse_unity_version(text(input, "text")?)),
            _ => result_value(parse_godot::parse_godot_project(text(input, "text")?)),
        },
        "game.analyze" => {
            let repo = temp_repo(input.get("files").unwrap_or(&Value::Null));
            let context = context_for(&repo);
            let result = game_engines::scan(&context);
            let _ = std::fs::remove_dir_all(&repo);
            result_value(result)
        }
        "more.parse" => {
            let contents = text(input, "text")?;
            match text(input, "fn")? {
                "rockspec" => result_value(more_parse::parse_rockspec(contents)),
                "cpanfile" => result_value(more_parse::parse_cpanfile(contents)),
                "stack" => result_value(more_parse::parse_stack_yaml(contents)),
                "cabal" => result_value(more_parse::parse_cabal(contents)),
                "juliaProject" => result_value(more_parse::parse_julia_project(contents)),
                "juliaManifest" => result_value(more_parse::parse_julia_manifest(contents)),
                other => Err(format!("unknown more parse {other}")),
            }
        }
        "more.analyze" => {
            let repo = temp_repo(input.get("files").unwrap_or(&Value::Null));
            let context = context_for(&repo);
            let result = more_languages::scan(&context);
            let _ = std::fs::remove_dir_all(&repo);
            result_value(result)
        }
        "swift.parse" => {
            let contents = text(input, "text")?;
            match text(input, "fn")? {
                "swiftVersion" => {
                    result_value(parse_swift_toolchain::parse_swift_version(contents))
                }
                "xcodeVersion" => {
                    result_value(parse_swift_toolchain::parse_xcode_version(contents))
                }
                "packageSwift" => result_value(parse_package_swift::parse_package_swift(contents)),
                "packageResolved" => {
                    result_value(parse_package_resolved::parse_package_resolved(contents))
                }
                "xcodeProject" => result_value(
                    parse_xcode_project::parse_xcode_project_ios_deployment_targets(contents),
                ),
                "stripComments" => {
                    value_outcome(parse_package_swift::strip_block_comments(contents))
                }
                "maskStrings" => value_outcome(
                    parse_package_swift::blank_strings_and_line_comments(contents),
                ),
                other => Err(format!("unknown swift parse {other}")),
            }
        }
        "swift.analyze" => {
            let repo = temp_repo(input.get("files").unwrap_or(&Value::Null));
            let context = context_for(&repo);
            let boundary = RecordedBoundary::from_input(input)?;
            let result = match rules_from(input) {
                Some(rules) => {
                    swift::index::analyze_with_rules_and_usage(&context, &rules, &boundary)
                }
                None => swift::index::analyze(&context),
            };
            let _ = std::fs::remove_dir_all(&repo);
            result_value(result)
        }
        "dartSdk" => {
            let function = text(input, "fn")?;
            match function {
                "parseVersion" => result_option(dart_sdk::parse_version(text(input, "text")?)),
                "parseTargetVersion" => {
                    result_option(dart_sdk::parse_target_version(text(input, "text")?))
                }
                "compareVersions" => result_value(dart_sdk::compare_versions(
                    input.get("left").unwrap_or(&Value::Null),
                    input.get("right").unwrap_or(&Value::Null),
                )),
                "comparePrerelease" => {
                    let left: Vec<String> = serde_json::from_value(
                        input.get("left").cloned().unwrap_or_else(|| json!([])),
                    )
                    .map_err(|error| error.to_string())?;
                    let right: Vec<String> = serde_json::from_value(
                        input.get("right").cloned().unwrap_or_else(|| json!([])),
                    )
                    .map_err(|error| error.to_string())?;
                    result_value(dart_sdk::compare_prerelease(&left, &right))
                }
                "comparePrereleaseIdentifier" => {
                    let left = input.get("left").and_then(Value::as_str);
                    let right = input.get("right").and_then(Value::as_str);
                    result_value(dart_sdk::compare_prerelease_identifier(left, right))
                }
                "caretUpper" => result_value(dart_sdk::caret_upper(
                    input.get("value").unwrap_or(&Value::Null),
                )),
                "matchesConstraint" => result_value(dart_sdk::matches_dart_constraint(
                    text(input, "version")?,
                    text(input, "constraint")?,
                )),
                "applies" => {
                    let repo = temp_repo(input.get("files").unwrap_or(&Value::Null));
                    let result = dart_sdk::dart_sdk_analyzer_applies(&repo.to_string_lossy());
                    let _ = std::fs::remove_dir_all(&repo);
                    result_value(result)
                }
                "analyze" => {
                    let repo = temp_repo(input.get("files").unwrap_or(&Value::Null));
                    let target = input.get("target").cloned().unwrap_or(Value::Null);
                    let result =
                        dart_sdk::dart_sdk_analyzer_analyze(&repo.to_string_lossy(), &target);
                    let _ = std::fs::remove_dir_all(&repo);
                    result_value(result)
                }
                other => Err(format!("unknown dartSdk fn {other}")),
            }
        }
        other => Err(format!("unhandled special detector op {other}")),
    }
}

#[test]
fn replays_special_detector_module_recording() {
    replay(SPECIAL, adapter).unwrap();
}
