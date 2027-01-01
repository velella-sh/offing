mod package_common;

use offing::differential::{Outcome, replay};
use offing::port::detectors::package_support::RecordedMasking;
use offing::port::detectors::{deno, go, npm, php, python, rust};
use offing::port::required::{CoreResult, JsError};
use offing::port::upgrade::{composer_lock, lock_graph};
use offing::port::usage::mentions;
use offing::types::{SourceLanguage, SourceUsage};
use package_common::{TempRepo, TestBoundary, context, registry_rules};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::sync::atomic::{AtomicUsize, Ordering};

const PACKAGE: &str = include_str!("../../../rust/module-cases/package-detectors.json");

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

fn map_to_json(map: &indexmap::IndexMap<String, indexmap::IndexSet<String>>) -> Value {
    Value::Object(
        map.iter()
            .map(|(name, versions)| {
                (
                    name.clone(),
                    Value::Array(
                        versions
                            .iter()
                            .map(|version| Value::String(version.clone()))
                            .collect(),
                    ),
                )
            })
            .collect(),
    )
}

fn temp_dir(label: &str) -> std::path::PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "offing-package-{label}-{}-{id}",
        std::process::id()
    ))
}

fn run_deno(input: &Value) -> Result<Outcome, String> {
    match text(input, "fn")? {
        "parseDenoJson" => result_value(deno::parse::parse_deno_json(text(input, "text")?)),
        "parseBunfig" => result_value(deno::parse::parse_bunfig(text(input, "text")?)),
        "parseBunVersion" => result_value(deno::parse::parse_bun_version(text(input, "text")?)),
        "exactVersionPin" => result_option(deno::parse::exact_version_pin(text(input, "text")?)),
        "parseToolVersions" => result_value(deno::parse_tool_versions::parse_tool_versions(text(
            input, "text",
        )?)),
        other => Err(format!("unknown deno function {other}")),
    }
}

fn run_rust(input: &Value) -> Result<Outcome, String> {
    match text(input, "fn")? {
        "parseCargoToml" => result_value(rust::parse_cargo_toml::parse_cargo_toml(text(
            input, "text",
        )?)),
        "parseCargoLock" => result_value(rust::parse_cargo_lock::parse_cargo_lock(text(
            input, "text",
        )?)),
        "parseRustToolchain" => result_value(rust::parse_rust_toolchain::parse_rust_toolchain(
            text(input, "text")?,
        )),
        other => Err(format!("unknown rust function {other}")),
    }
}

fn run_php(input: &Value) -> Result<Outcome, String> {
    let contents = text(input, "text")?;
    match text(input, "fn")? {
        "parseComposerJson" => {
            result_value(php::parse_composer_json::parse_composer_json(contents))
        }
        "parseComposerLock" => {
            result_value(php::parse_composer_lock::parse_composer_lock(contents))
        }
        "parsePhpVersion" => result_value(php::parse_php_runtime::parse_php_version(contents)),
        "parseToolVersions" => result_value(php::parse_php_runtime::parse_tool_versions(contents)),
        "parseDrupalInfo" => result_option(php::parse_drupal_info::parse_drupal_info(contents)),
        "parseWordPressReadme" => {
            result_value(php::parse_wordpress::parse_wordpress_readme(contents))
        }
        "parseWordPressPlugin" => {
            result_value(php::parse_wordpress::parse_wordpress_plugin(contents))
        }
        "parseWordPressVersion" => {
            result_value(php::parse_wordpress::parse_wordpress_version(contents))
        }
        other => Err(format!("unknown php function {other}")),
    }
}

fn run_python(input: &Value) -> Result<Outcome, String> {
    use python::shared;
    let function = text(input, "fn")?;
    match function {
        "normalizePackageName" => {
            value_outcome(shared::normalize_package_name(text(input, "value")?))
        }
        "lineContaining" => value_outcome(shared::line_containing(
            text(input, "contents")?,
            text(input, "needle")?,
        )),
        "keyDeclarationLine" => value_outcome(shared::key_declaration_line(
            text(input, "contents")?,
            text(input, "key")?,
        )),
        "parseRequirement" => match shared::parse_requirement(text(input, "value")?) {
            Some((name, constraint)) => {
                value_outcome(json!({"name": name, "constraint": constraint}))
            }
            None => Ok(Outcome::Undefined),
        },
        "parseTomlDocument" => match shared::parse_toml_document(text(input, "text")?) {
            Some(document) => value_outcome(document),
            None => Ok(Outcome::Undefined),
        },
        "parsedClassifierLists" => value_outcome(python::classifiers::parsed_classifier_lists(
            text(input, "text")?,
        )),
        "pythonClassifierVersion" => option_outcome(
            python::classifiers::python_classifier_version(text(input, "value")?),
        ),
        "toxPythonVersions" => value_outcome(
            python::parse_ini::tox_python_versions(text(input, "value")?)
                .into_iter()
                .collect::<Vec<_>>(),
        ),
        "collectIniRuntime" => {
            let name = python::parse_ini::IniFile::from_name(text(input, "name")?)
                .ok_or_else(|| "unknown ini name".to_owned())?;
            result_value(python::parse_ini::collect_ini_runtime(
                text(input, "path")?,
                text(input, "contents")?,
                name,
            ))
        }
        "parseNotebook" => {
            option_outcome(python::parse_notebook::parse_notebook(text(input, "text")?))
        }
        "scriptBlock" => match python::script_block::script_block(text(input, "text")?) {
            Some(block) => {
                let toml = python::script_block::script_toml(&block);
                value_outcome(json!({"block": block, "toml": toml}))
            }
            None => Ok(Outcome::Undefined),
        },
        "parsePyprojectRuntime" => {
            let Some(document) = shared::parse_toml_document_typed(text(input, "text")?) else {
                return Ok(Outcome::Undefined);
            };
            result_value(python::parse_pyproject::collect_pyproject_runtime(
                text(input, "path")?,
                text(input, "text")?,
                &document,
            ))
        }
        "parsePyprojectDependencies" => {
            let Some(document) = shared::parse_toml_document_typed(text(input, "text")?) else {
                return Ok(Outcome::Undefined);
            };
            let mut dependencies = python::types::Dependencies::new();
            let mut resolved = python::types::ResolvedVersions::new();
            python::parse_pyproject::collect_pyproject_dependencies(
                text(input, "path")?,
                text(input, "text")?,
                &document,
                &mut dependencies,
                &mut resolved,
            );
            let dependency_values: Map<String, Value> = dependencies
                .iter()
                .map(|(name, value)| {
                    (
                        name.clone(),
                        serde_json::to_value(value).unwrap_or(Value::Null),
                    )
                })
                .collect();
            value_outcome(json!({
                "dependencies": Value::Object(dependency_values),
                "resolved": map_to_json(&resolved),
            }))
        }
        "collectRequirements" => {
            let mut dependencies = python::types::Dependencies::new();
            let mut resolved = python::types::ResolvedVersions::new();
            python::parse_requirements::collect_requirements_file(
                text(input, "path")?,
                text(input, "text")?,
                &mut dependencies,
                &mut resolved,
            );
            let dependency_values: Map<String, Value> = dependencies
                .iter()
                .map(|(name, value)| {
                    (
                        name.clone(),
                        serde_json::to_value(value).unwrap_or(Value::Null),
                    )
                })
                .collect();
            value_outcome(json!({
                "dependencies": Value::Object(dependency_values),
                "resolved": map_to_json(&resolved),
            }))
        }
        other => Err(format!("unknown python function {other}")),
    }
}

fn run_python_lockfiles(input: &Value) -> Result<Outcome, String> {
    let root = temp_dir("locks");
    std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    let files = input
        .get("files")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for (name, contents) in &files {
        if let Some(contents) = contents.as_str() {
            std::fs::write(root.join(name), contents).map_err(|error| error.to_string())?;
        }
    }
    let mut resolved = python::types::ResolvedVersions::new();
    let result =
        python::parse_lockfiles::collect_lockfiles(root.to_str().unwrap_or(""), &mut resolved);
    let _ = std::fs::remove_dir_all(&root);
    match result {
        Ok(()) => value_outcome(map_to_json(&resolved)),
        Err(error) => error_outcome(error),
    }
}

fn run_npm_lock(input: &Value) -> Result<Outcome, String> {
    let lockfiles: Vec<Option<String>> = input
        .get("lockfiles")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let data = match npm::lockfiles::index::parse_lock_contents(&lockfiles) {
        Ok(data) => data,
        Err(error) => return error_outcome(error),
    };
    let mut value = npm::lockfiles::shared::lock_data_to_value(&data);
    value = normalize(value);
    Ok(Outcome::Value { value })
}

fn run_semver(input: &Value) -> Result<Outcome, String> {
    use npm::semver_shim;
    match text(input, "fn")? {
        "valid" => option_outcome(semver_shim::valid(text(input, "value")?)),
        "validRange" => option_outcome(semver_shim::valid_range(text(input, "value")?)),
        "satisfies" => value_outcome(semver_shim::satisfies(
            text(input, "version")?,
            text(input, "range")?,
        )),
        "compare" => result_value(semver_shim::compare(
            text(input, "left")?,
            text(input, "right")?,
        )),
        "minVersion" => result_option(semver_shim::min_version(text(input, "range")?)),
        "intersects" => result_value(semver_shim::intersects(
            text(input, "left")?,
            text(input, "right")?,
        )),
        other => Err(format!("unknown semver function {other}")),
    }
}

fn files_repo(label: &str, input: &Value) -> TempRepo {
    let repo = TempRepo::new(label);
    let files: Vec<(String, String)> = input
        .get("files")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(name, contents)| {
            contents
                .as_str()
                .map(|text| (name.clone(), text.to_owned()))
        })
        .collect();
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, contents)| (name.as_str(), contents.as_str()))
        .collect();
    repo.write(&borrowed);
    repo
}

fn run_lockgraph(input: &Value) -> Result<Outcome, String> {
    match text(input, "fn")? {
        "object" => result_value(lock_graph::object(
            input.get("value").unwrap_or(&Value::Null),
        )),
        "list" => result_value(lock_graph::list(input.get("value").unwrap_or(&Value::Null))),
        "sections" => {
            let names: Vec<String> = input
                .get("names")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            result_value(lock_graph::sections(
                input.get("entry").unwrap_or(&Value::Null),
                &names,
            ))
        }
        "lockedChain" => result_option(lock_graph::locked_chain(
            input.get("graph").unwrap_or(&Value::Null),
            text(input, "id")?,
        )),
        other => Err(format!("unknown lockgraph function {other}")),
    }
}

fn run_mentions(input: &Value) -> Result<Outcome, String> {
    match text(input, "fn")? {
        "scan" => {
            let names: Vec<String> = input
                .get("names")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            let (root, memory);
            let repo;
            let file_system = if let Some(memory_files) = input
                .get("memoryFiles")
                .and_then(Value::as_object)
                .filter(|entries| !entries.is_empty())
            {
                let root_text = input.get("root").and_then(Value::as_str).unwrap_or("/mem");
                let prefix = root_text.trim_end_matches('/');
                let mapped: Map<String, Value> = memory_files
                    .iter()
                    .map(|(path, contents)| {
                        (
                            format!("{prefix}/{}", path.trim_start_matches('/')),
                            contents.clone(),
                        )
                    })
                    .collect();
                root = root_text.to_owned();
                memory = Value::Object(mapped);
                Some(&memory)
            } else {
                repo = files_repo("mentions-scan", input);
                root = repo.path().to_owned();
                None
            };
            let found = mentions::package_mentions_typed(&root, &names, file_system)
                .map_err(|error| error.message)?;
            let mut map = Map::new();
            for name in &names {
                let entries = found.get(name).cloned().unwrap_or_default();
                map.insert(name.clone(), Value::Array(entries));
            }
            Ok(Outcome::Value {
                value: normalize(Value::Object(map)),
            })
        }
        "usageText" => {
            let name = text(input, "name")?;
            let contents = text(input, "contents")?;
            result_value(mentions::usage_text(name, contents))
        }
        "pattern" => {
            let pattern =
                mentions::mention_pattern(text(input, "packageName")?, text(input, "file")?)
                    .map_err(|error| error.message)?;
            value_outcome(
                pattern
                    .is_match(text(input, "text")?)
                    .map_err(|error| error.to_string())?,
            )
        }
        other => Err(format!("unknown mentions function {other}")),
    }
}

fn masking_from_input(input: &Value) -> RecordedMasking {
    RecordedMasking::from_value(
        input
            .get("injected")
            .and_then(|injected| injected.get("masking"))
            .unwrap_or(&Value::Null),
    )
}

fn boundary_from_input(input: &Value) -> Result<TestBoundary, String> {
    let mut boundary = TestBoundary::new();
    let Some(injected) = input.get("injected").and_then(Value::as_object) else {
        return Ok(boundary);
    };
    if let Some(source_usage) = injected.get("sourceUsage").and_then(Value::as_object) {
        if let Some(analyses) = source_usage.get("analyses").and_then(Value::as_array) {
            for analysis in analyses {
                let Some(id) = analysis.get("contractId").and_then(Value::as_str) else {
                    continue;
                };
                let Some(usages) = analysis.get("usages").and_then(Value::as_array) else {
                    continue;
                };
                let parsed = usages
                    .iter()
                    .map(|usage| {
                        serde_json::from_value::<SourceUsage>(usage.clone())
                            .map_err(|error| error.to_string())
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                boundary.analyses.insert(id.to_owned(), parsed);
            }
        }
        if let Some(skips) = source_usage.get("skips").and_then(Value::as_array) {
            boundary.skips = skips
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
        }
    }
    if let Some(python) = injected.get("python").and_then(Value::as_object) {
        for (path, map) in python {
            boundary.python.insert(path.clone(), map.clone());
        }
    }
    Ok(boundary)
}

fn run_specifiers(input: &Value) -> Result<Outcome, String> {
    let language: SourceLanguage =
        serde_json::from_value(Value::String(text(input, "language")?.to_owned()))
            .map_err(|error| error.to_string())?;
    let masking = masking_from_input(input);
    let specifiers =
        npm::specifiers::import_specifiers_with(text(input, "source")?, language, &masking)
            .map_err(|error| error.message)?;
    value_outcome(npm::specifiers::import_specifiers_to_value(&specifiers))
}

fn analysis_outcome(
    result: CoreResult<offing::types::DetectorAnalysis>,
) -> Result<Outcome, String> {
    match result {
        Ok(analysis) => value_outcome(analysis),
        Err(error) => error_outcome(error),
    }
}

fn run_analyze(input: &Value, op: &str) -> Result<Outcome, String> {
    let repo = files_repo("analyze", input);
    let ctx = context(repo.path());
    let boundary = boundary_from_input(input)?;
    let masking = masking_from_input(input);
    match op {
        "deno.analyze" => analysis_outcome(deno::index::analyze_with_rules(
            &ctx,
            &registry_rules("deno"),
        )),
        "go.analyze" => analysis_outcome(go::index::analyze_with_rules(
            &ctx,
            &registry_rules("go"),
            &boundary,
        )),
        "rust.analyze" => analysis_outcome(rust::index::analyze_with_rules(
            &ctx,
            &registry_rules("rust"),
            &boundary,
        )),
        "php.analyze" => analysis_outcome(php::index::analyze_with_rules(
            &ctx,
            &registry_rules("php"),
            &boundary,
        )),
        "python.analyze" => {
            let rules = python::rules::prepare_rules(&registry_rules("python"))
                .map_err(|error| error.message)?;
            analysis_outcome(python::index::analyze_with_rules(&ctx, &rules, &boundary))
        }
        "npm.analyze" => {
            let rules = npm::index::load_all_rules().map_err(|error| error.message)?;
            analysis_outcome(npm::index::analyze_with_rules(
                &ctx, &rules, &boundary, &masking,
            ))
        }
        other => Err(format!("unknown detector analyze op {other}")),
    }
}

fn run_composer_analyze(input: &Value) -> Result<Outcome, String> {
    let repo = files_repo("composer-analyze", input);
    let target = input.get("target").cloned().unwrap_or(Value::Null);
    result_value(composer_lock::analyze(repo.path(), &target))
}

fn package_adapter(input: &Value) -> Result<Outcome, String> {
    let op = text(input, "op")?;
    match op {
        "deno.parse" => run_deno(input),
        "rust.parse" => run_rust(input),
        "php.parse" => run_php(input),
        "php.constraint" => result_option(php::parse_php_constraint::allowed_php_lines(text(
            input,
            "constraint",
        )?)),
        "composer" => match text(input, "fn")? {
            "parsePhpVersion" => {
                result_option(composer_lock::parse_php_version_json(text(input, "text")?))
            }
            "matches" => result_option(composer_lock::matches_composer_constraint(
                text(input, "constraint")?,
                text(input, "version")?,
            )),
            other => Err(format!("unknown composer function {other}")),
        },
        "composer.analyze" => run_composer_analyze(input),
        "python" => run_python(input),
        "python.collectLockfiles" => run_python_lockfiles(input),
        "npm.lock" => run_npm_lock(input),
        "npm.semver" => run_semver(input),
        "npm.specifiers" => run_specifiers(input),
        "lockgraph" => run_lockgraph(input),
        "mentions" => run_mentions(input),
        "deno.analyze" | "go.analyze" | "rust.analyze" | "php.analyze" | "python.analyze"
        | "npm.analyze" => run_analyze(input, op),
        other => Err(format!("unhandled package recording op {other}")),
    }
}

#[test]
fn replays_package_detector_module_recording() {
    replay(PACKAGE, package_adapter).unwrap();
}
