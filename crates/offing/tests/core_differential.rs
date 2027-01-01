use std::collections::HashSet;

use offing::differential::{Outcome, replay};
use offing::port::required::{CoreResult, JsError};
use offing::port::*;
use offing::types::Finding;
use serde::Serialize;
use serde_json::{Map, Value, json};

const CORE: &str = include_str!("../../../rust/module-cases/core.json");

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

fn normalize_path_outcome(outcome: Outcome) -> Outcome {
    match outcome {
        Outcome::Value { value } => Outcome::Value {
            value: match value {
                Value::String(text) => Value::String(text.replace('\\', "/")),
                other => other,
            },
        },
        other => other,
    }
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

fn result_unit(result: CoreResult<()>) -> Result<Outcome, String> {
    match result {
        Ok(()) => Ok(Outcome::Undefined),
        Err(error) => error_outcome(error),
    }
}

fn finding_from_json(input: &Value) -> Result<Finding, String> {
    let mut object = input.as_object().cloned().unwrap_or_else(Map::new);
    object
        .entry("id".to_owned())
        .or_insert_with(|| json!("fixture:file:1"));
    object
        .entry("ruleId".to_owned())
        .or_insert_with(|| json!("fixture.rule"));
    object
        .entry("detector".to_owned())
        .or_insert_with(|| json!("fixture"));
    object
        .entry("title".to_owned())
        .or_insert_with(|| json!("Fixture"));
    object
        .entry("summary".to_owned())
        .or_insert_with(|| json!("Fixture summary"));
    object
        .entry("severity".to_owned())
        .or_insert_with(|| json!("medium"));
    object
        .entry("confidence".to_owned())
        .or_insert_with(|| json!("exact"));
    object
        .entry("location".to_owned())
        .or_insert_with(|| json!({"path": "fixture"}));
    object
        .entry("sources".to_owned())
        .or_insert_with(|| json!([{"title": "Source", "url": "https://example.com"}]));
    serde_json::from_value(Value::Object(object)).map_err(|error| error.to_string())
}

fn scan_result_from_json(input: &Value) -> Result<offing::types::ScanResult, String> {
    let mut object = input.as_object().cloned().unwrap_or_else(Map::new);
    object
        .entry("schemaVersion".to_owned())
        .or_insert_with(|| json!("offing.scan.v1"));
    object
        .entry("root".to_owned())
        .or_insert_with(|| json!("/fixture"));
    object
        .entry("scannedAt".to_owned())
        .or_insert_with(|| json!("2026-10-01T00:00:00.000Z"));
    object
        .entry("findings".to_owned())
        .or_insert_with(|| json!([]));
    object
        .entry("diagnostics".to_owned())
        .or_insert_with(|| json!([]));
    let mut value = Value::Object(object);
    if let Some(findings) = value.get_mut("findings").and_then(Value::as_array_mut) {
        for finding in findings {
            *finding =
                serde_json::to_value(finding_from_json(finding)?).map_err(|e| e.to_string())?;
        }
    }
    serde_json::from_value(value).map_err(|error| error.to_string())
}

fn text<'a>(input: &'a Value, key: &str) -> Result<&'a str, String> {
    input
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("input `{key}` must be a string"))
}

fn number(input: &Value, key: &str) -> Result<f64, String> {
    input
        .get(key)
        .and_then(Value::as_f64)
        .ok_or_else(|| format!("input `{key}` must be a number"))
}

fn adapter(input: &Value) -> Result<Outcome, String> {
    let op = text(input, "op")?;
    let mode = input.get("mode").and_then(Value::as_str).unwrap_or("");
    match op {
        "version" => value_outcome(version::VERSION),
        "jsonc.strip" => result_value(jsonc::strip_jsonc(text(input, "text")?)),
        "paths.toPosix" => result_value(paths::to_posix_path(
            text(input, "path")?,
            input.get("separator").and_then(Value::as_str),
        )),
        "paths.child" => result_value(paths::child_posix_path(
            text(input, "prefix")?,
            text(input, "name")?,
        )),
        "paths.relative" => match input.get("cwd").and_then(Value::as_str) {
            Some(cwd) => result_value(paths::relative_posix_with_cwd(
                text(input, "root")?,
                text(input, "target")?,
                cwd,
            )),
            None => result_value(paths::relative_posix(
                text(input, "root")?,
                text(input, "target")?,
            )),
        },
        "jsonLines.read" => {
            let options = json!({"comments": input.get("comments").and_then(Value::as_bool).unwrap_or(false)});
            let node = detectors::json_lines::read_json_lines(text(input, "text")?, &options)
                .map_err(|error| error.message)?;
            match (node, input.get("key").and_then(Value::as_str)) {
                (Some(node), Some(key)) => {
                    let member = detectors::json_lines::member(Some(&node), key)
                        .map_err(|error| error.message)?;
                    option_outcome(member)
                }
                (Some(node), None) => value_outcome(node),
                (None, _) => Ok(Outcome::Undefined),
            }
        }
        "image.parse" => result_option(detectors::container::parse_image::parse_image_reference(
            text(input, "value")?,
        )),
        "vcpkg.parse" => result_value(detectors::cpp::parse_vcpkg::parse_vcpkg_json(text(
            input, "text",
        )?)),
        "jdk" => match mode {
            "parse" => result_option(detectors::java::jdk_version::parse_jdk_version(text(
                input, "text",
            )?)),
            "dynamic" => result_value(detectors::java::jdk_version::is_dynamic_version(text(
                input, "text",
            )?)),
            "rule" => result_value(detectors::java::jdk_version::jdk_rule_version(number(
                input, "major",
            )?)),
            _ => result_option(detectors::java::jdk_version::jdk_declaration(
                input.get("role").unwrap_or(&Value::Null),
                text(input, "text")?,
                number(input, "line")?,
            )),
        },
        "goMod.parse" => result_value(detectors::go::parse_go_mod::parse_go_mod(text(
            input, "text",
        )?)),
        "goWork.parse" => result_value(detectors::go::parse_go_work::parse_go_work(text(
            input, "text",
        )?)),
        "goWork.uses" => result_value(detectors::go::parse_go_work::go_work_uses(text(
            input, "text",
        )?)),
        "apiVersion" => match mode {
            "split" => result_option(detectors::kubernetes::api_version::split_api_version(text(
                input, "value",
            )?)),
            "kind" => result_value(detectors::kubernetes::api_version::is_kind(text(
                input, "value",
            )?)),
            _ => result_option(detectors::kubernetes::api_version::rule_version(text(
                input, "value",
            )?)),
        },
        "tomlLines" => match mode {
            "strip" => result_value(detectors::rust::toml_lines::strip_comment(text(
                input, "text",
            )?)),
            "string" => result_option(detectors::rust::toml_lines::string_value(
                input.get("value").and_then(Value::as_str),
            )),
            _ => result_option(detectors::rust::toml_lines::read_toml_lines(text(
                input, "text",
            )?)),
        },
        "terraform" => match mode {
            "file" => result_value(
                detectors::terraform::parse_version_files::parse_terraform_version_file(text(
                    input, "text",
                )?),
            ),
            _ => result_value(
                detectors::terraform::parse_version_files::parse_tool_versions_terraform(text(
                    input, "text",
                )?),
            ),
        },
        "toolVersions.parse" => {
            result_value(version_files::tool_versions::parse_tool_version_entries(
                text(input, "text")?,
                input.get("options"),
            ))
        }
        "npmManifest" => match mode {
            "declared" => {
                let manifest = detectors::npm::manifest::parse_package_manifest(
                    &input
                        .get("manifest")
                        .cloned()
                        .unwrap_or(Value::Null)
                        .to_string(),
                )
                .map_err(|error| error.message)?;
                let declared = detectors::npm::manifest::declared_dependencies(&manifest)
                    .map_err(|error| error.message)?;
                value_outcome(declared)
            }
            "line" => result_value(detectors::npm::manifest::declaration_line(
                text(input, "text")?,
                text(input, "section")?,
                text(input, "name")?,
            )),
            "offset" => result_option(detectors::npm::manifest::declaration_offset(
                text(input, "text")?,
                text(input, "section")?,
                text(input, "name")?,
            )),
            _ => result_value(detectors::npm::manifest::parse_package_manifest(text(
                input, "text",
            )?)),
        },
        "sdk" => match mode {
            "rule" => result_value(sdk::is_deprecation_rule(
                input.get("value").unwrap_or(&Value::Null),
            )),
            "assert" => result_unit(sdk::assert_detector_compatible(
                input.get("value").unwrap_or(&Value::Null),
            )),
            _ => {
                let value = input.get("value").cloned().unwrap_or(Value::Null);
                let defined = match sdk::define_detector_value(&value) {
                    Ok(value) => value,
                    Err(error) => return error_outcome(error),
                };
                if mode == "define" {
                    value_outcome(json!({
                        "apiVersion": defined.get("apiVersion").cloned().unwrap_or(Value::Null),
                        "id": defined.get("id").cloned().unwrap_or(Value::Null),
                        "scan": "function",
                    }))
                } else {
                    value_outcome(defined)
                }
            }
        },
        "cachePaths" => {
            let outcome = match mode {
                "cache" => result_value(cache_paths::default_cache_directory(
                    input.get("env"),
                    input.get("platform"),
                    input.get("home").and_then(Value::as_str),
                ))?,
                "scan" => {
                    result_value(cache_paths::default_scan_cache_directory(input.get("env")))?
                }
                "scanFile" => result_value(cache_paths::scan_manifest_file(
                    text(input, "directory")?,
                    text(input, "root")?,
                ))?,
                _ => result_value(cache_paths::detector_manifest_file(
                    text(input, "directory")?,
                    text(input, "root")?,
                    text(input, "detectorId")?,
                ))?,
            };
            Ok(normalize_path_outcome(outcome))
        }
        "baseline" => match mode {
            "issues" => result_value(baseline::suppression_issues(
                input.get("entry").unwrap_or(&Value::Null),
            )),
            "days" => result_value(baseline::days_between(
                text(input, "from")?,
                text(input, "to")?,
            )),
            "merge" => result_value(baseline::merge_baselines(
                input
                    .get("baselines")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
            )),
            "append" => result_value(baseline::append_history(
                input
                    .get("history")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice),
                input.get("entry").unwrap_or(&Value::Null),
            )),
            "trend" => result_value(baseline::debt_trend_line(
                input
                    .get("history")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
            )),
            "fingerprint" => {
                let finding = finding_from_json(input.get("finding").unwrap_or(&Value::Null))?;
                result_value(baseline::finding_fingerprint(&finding))
            }
            "expiredFail" => result_value(baseline::expired_suppressions_fail(
                input.get("policy"),
                input
                    .get("expired")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
            )),
            _ => result_value(baseline::expiring_suppressions(
                input
                    .get("matched")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
                text(input, "today")?,
                number(input, "warnWithinDays")?,
            )),
        },
        "planTouch" => {
            let finding = finding_from_json(input.get("finding").unwrap_or(&Value::Null))?;
            result_value(plan_touch_set::touch_set(
                &finding,
                input.get("context").unwrap_or(&Value::Null),
            ))
        }
        "ruleResources" => match mode {
            "uri" => result_value(rule_resources::rule_uri(text(input, "id")?)),
            _ => result_value(rule_resources::to_rule_document(
                input.get("rule").unwrap_or(&Value::Null),
            )),
        },
        "dataText" => match mode {
            "stale" => result_value(data_text::stale_data_warning(
                input.get("info").unwrap_or(&Value::Null),
            )),
            "status" => result_value(data_text::render_data_status_text(
                input.get("status").unwrap_or(&Value::Null),
            )),
            _ => result_value(data_text::render_data_update_text(
                input.get("result").unwrap_or(&Value::Null),
            )),
        },
        "forecastTimeline" => match mode {
            "buckets" => result_value(forecast_timeline::forecast_buckets(
                input.get("forecast").unwrap_or(&Value::Null),
                input
                    .get("predictions")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice),
            )),
            "prediction" => result_value(forecast_timeline::prediction_text(
                input.get("prediction").unwrap_or(&Value::Null),
            )),
            _ => result_value(forecast_timeline::render_forecast_timeline(
                input.get("forecast").unwrap_or(&Value::Null),
                input.get("options"),
            )),
        },
        "forecastCore" => match mode {
            "weather" => result_value(forecast_core::forecast_weather(
                input
                    .get("events")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
                input
                    .get("hasNoData")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            )),
            "singleLine" => result_value(forecast_core::single_line(text(input, "text")?)),
            "location" => {
                let location: offing::types::SourceLocation =
                    serde_json::from_value(input.get("location").cloned().unwrap_or(Value::Null))
                        .map_err(|error| error.to_string())?;
                result_value(forecast_core::location_text(&location))
            }
            _ => result_value(forecast_core::render_forecast_text(
                input.get("forecast").unwrap_or(&Value::Null),
            )),
        },
        "mermaid" => match mode {
            "escape" => result_value(mermaid::escape_mermaid(text(input, "value")?)),
            "label" => result_value(mermaid::escape_mermaid_label(text(input, "value")?)),
            "scan" => {
                let result = scan_result_from_json(input.get("result").unwrap_or(&Value::Null))?;
                result_value(mermaid::render_scan_mermaid(&result, text(input, "asOf")?))
            }
            _ => result_value(mermaid::render_forecast_mermaid(
                input.get("forecast").unwrap_or(&Value::Null),
            )),
        },
        "sarif.render" => {
            let result = scan_result_from_json(input.get("result").unwrap_or(&Value::Null))?;
            result_value(reporters::sarif::render_sarif(
                &result,
                input.get("options"),
            ))
        }
        "packageFiles" => result_option(package_files::parse_bounded_json(text(input, "text")?)),
        "usageLog" => match mode {
            "path" => result_option(usage_log::usage_log_path(input.get("env"))),
            _ => result_value(usage_log::render_usage_text(
                input.get("summary").unwrap_or(&Value::Null),
            )),
        },
        "sourceFiles.language" => result_option(source_files::language_for(text(input, "path")?)),
        "verdict.overlaps" => result_value(verdict::rule_overlaps(
            input.get("rule").unwrap_or(&Value::Null),
            text(input, "range")?,
        )),
        "versionCeiling" => match mode {
            "compare" => result_value(version_ceiling::compare_versions(
                input.get("left").unwrap_or(&Value::Null),
                input.get("right").unwrap_or(&Value::Null),
            )),
            "ceiling" => result_option(version_ceiling::ceiling_rule(
                input
                    .get("rules")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
                text(input, "constraint")?,
                number(input, "segment")?,
                input.get("step"),
            )),
            _ => result_option(version_ceiling::containing_rule(
                input
                    .get("rules")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
                text(input, "exact")?,
            )),
        },
        "resolve" => match mode {
            "matches" => result_value(engine::resolve::scan_selector_matches(
                text(input, "value")?,
                text(input, "detector")?,
                text(input, "ruleId")?,
            )),
            "selection" => {
                let result = scan_result_from_json(input.get("result").unwrap_or(&Value::Null))?;
                let selection: offing::types::ScanSelection =
                    serde_json::from_value(input.get("selection").cloned().unwrap_or(Value::Null))
                        .map_err(|error| error.to_string())?;
                result_value(engine::resolve::apply_scan_selection(&result, &selection))
            }
            "sortReferences" => {
                let references: Vec<offing::types::UnclassifiedReference> = serde_json::from_value(
                    input
                        .get("references")
                        .cloned()
                        .unwrap_or_else(|| json!([])),
                )
                .map_err(|error| error.to_string())?;
                result_value(engine::resolve::sort_references(&references))
            }
            "advisories" => {
                let mut findings = Vec::new();
                for value in input
                    .get("findings")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    findings.push(finding_from_json(value)?);
                }
                let mut advisories = Map::new();
                if let Some(pairs) = input.get("advisories").and_then(Value::as_array) {
                    for pair in pairs {
                        if let Some(items) = pair.as_array()
                            && let (Some(key), Some(ids)) =
                                (items.first().and_then(Value::as_str), items.get(1))
                        {
                            advisories.insert(key.to_owned(), ids.clone());
                        }
                    }
                }
                result_value(engine::resolve::with_advisories(
                    &findings,
                    &Value::Object(advisories),
                ))
            }
            _ => {
                let mut findings = Vec::new();
                for value in input
                    .get("findings")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    findings.push(finding_from_json(value)?);
                }
                result_value(engine::resolve::sort_findings(&findings))
            }
        },
        "workspaces" => match mode {
            "glob" => value_outcome(
                workspaces::glob_to_reg_exp(text(input, "pattern")?)
                    .is_match(text(input, "actual")?),
            ),
            _ => value_outcome(workspaces::npm_workspace_patterns(
                input.get("manifest").and_then(Value::as_str),
                input.get("pnpm").and_then(Value::as_str),
                input.get("lerna").and_then(Value::as_str),
            )),
        },
        "githubActions" => match mode {
            "runners" => {
                let declared: HashSet<String> = input
                    .get("declared")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect();
                value_outcome(detectors::github_actions_runners::runner_labels(
                    text(input, "text")?,
                    (!declared.is_empty()).then_some(&declared),
                ))
            }
            "matrixNote" => {
                let combinations: Vec<String> = input
                    .get("combinations")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect();
                value_outcome(detectors::github_actions_matrix::matrix_note(Some(
                    combinations.as_slice(),
                )))
            }
            "classify" => value_outcome(detectors::github_actions_dotnet::classify_dotnet_version(
                text(input, "value")?,
            )),
            "dotnet" => value_outcome(detectors::github_actions_dotnet::setup_dotnet_versions(
                text(input, "text")?,
            )),
            _ => {
                use detectors::github_actions_matrix::{
                    expand_matrix, map_get, parse_document, to_js,
                };
                let Some(document) = parse_document(text(input, "text")?) else {
                    return Ok(Outcome::Undefined);
                };
                let Some(jobs) = map_get(&document.contents, "jobs") else {
                    return Ok(Outcome::Undefined);
                };
                let Some(entry) = jobs.map_entries().and_then(|entries| entries.first()) else {
                    return Ok(Outcome::Undefined);
                };
                if !entry.value.is_map() {
                    return Ok(Outcome::Undefined);
                }
                let Some(matrix) = expand_matrix(&document, &entry.value) else {
                    return Ok(Outcome::Undefined);
                };
                let combinations: Vec<Value> = matrix
                    .combinations
                    .iter()
                    .map(|combination| {
                        let mut object = Map::new();
                        for (key, node) in combination {
                            object.insert(key.clone(), normalize(to_js(&document, node)));
                        }
                        Value::Object(object)
                    })
                    .collect();
                value_outcome(json!({"dynamic": matrix.dynamic, "combinations": combinations}))
            }
        },
        "helm" => match mode {
            "chart" => value_outcome(detectors::kubernetes::parse_helm::parse_chart(text(
                input, "text",
            )?)),
            "template" => value_outcome(detectors::kubernetes::parse_helm::parse_template(text(
                input, "text",
            )?)),
            _ => option_outcome(detectors::kubernetes::parse_helm::visible_template_lines(
                text(input, "text")?,
            )),
        },
        "conda.parse" => value_outcome(version_files::conda::parse_conda_environment(text(
            input, "text",
        )?)),
        "mise.parse" => result_value(version_files::mise::parse_mise_pins(text(input, "text")?)),
        "paidSupport" => {
            let finding = finding_from_json(input.get("finding").unwrap_or(&Value::Null))?;
            let finding_value =
                normalize(serde_json::to_value(&finding).map_err(|e| e.to_string())?);
            paid_support::with_paid_support(
                &finding_value,
                input.get("support").unwrap_or(&Value::Null),
            )
            .map_err(|error| error.message)?;
            let declarations = input
                .get("declarations")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            result_value(paid_support::apply_paid_support(
                &[finding],
                declarations,
                text(input, "today")?,
            ))
        }
        "forecastVersion" => {
            let finding = finding_from_json(input.get("finding").unwrap_or(&Value::Null))?;
            let finding_value =
                normalize(serde_json::to_value(&finding).map_err(|e| e.to_string())?);
            let version = input.get("version").and_then(Value::as_str);
            forecast_version::with_forecast_version(&finding_value, version)
                .map_err(|error| error.message)?;
            let cached = forecast_version::cache_finding_version(&finding, &finding_value)
                .map_err(|error| error.message)?;
            if input
                .get("public")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                let cached_finding: Finding =
                    serde_json::from_value(cached).map_err(|error| error.to_string())?;
                let public = forecast_version::public_finding(&cached_finding)
                    .map_err(|error| error.message)?;
                let public_value =
                    normalize(serde_json::to_value(&public).map_err(|e| e.to_string())?);
                let version = forecast_version::forecast_version(&public_value)
                    .map_err(|error| error.message)?;
                value_outcome(json!({"result": public_value, "version": version}))
            } else {
                let version = forecast_version::forecast_version(&finding_value)
                    .map_err(|error| error.message)?;
                value_outcome(json!({"result": cached, "version": version}))
            }
        }
        "ruleFinding" => {
            if mode == "sort" {
                let mut findings = Vec::new();
                for value in input
                    .get("findings")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    let finding = finding_from_json(value)?;
                    findings.push(
                        serde_json::from_value::<offing::types::DetectorFinding>(
                            serde_json::to_value(finding).map_err(|error| error.to_string())?,
                        )
                        .map_err(|error| error.to_string())?,
                    );
                }
                if let Err(error) = rule_finding::sort_findings(&mut findings) {
                    return error_outcome(error);
                }
                value_outcome(
                    findings
                        .into_iter()
                        .map(|finding| finding.id)
                        .collect::<Vec<_>>(),
                )
            } else {
                result_value(rule_finding::rule_finding(
                    input.get("rule").unwrap_or(&Value::Null),
                    text(input, "path")?,
                    number(input, "line")?,
                    text(input, "summary")?,
                ))
            }
        }
        "define" => {
            let run_definition = |entry: &Value| -> Result<Outcome, String> {
                let entry_mode = entry.get("mode").and_then(Value::as_str).unwrap_or("");
                let mut definition = entry
                    .get("definition")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                if let Some(object) = definition.as_object_mut() {
                    let plan = match entry.get("plan").and_then(Value::as_str) {
                        Some("filtered") => json!({"useFilteredResult": true}),
                        Some("empty") => json!([]),
                        _ => Value::Null,
                    };
                    object.insert("plan".to_owned(), plan);
                }
                let fixer = match fix::kit::define::define_codemod(&definition) {
                    Ok(value) => value,
                    Err(error) => return error_outcome(error),
                };
                if entry_mode == "covers" {
                    return result_value(fix::kit::define::define_codemod_covers_for(
                        &fixer,
                        entry.get("finding").unwrap_or(&Value::Null),
                    ));
                }
                let result = json!({
                    "root": entry.get("root").cloned().unwrap_or_else(|| json!("")),
                    "findings": entry.get("findings").cloned().unwrap_or_else(|| json!([])),
                });
                if let Err(error) = fix::kit::define::define_codemod_take_refusals() {
                    return error_outcome(error);
                }
                let plan = match fix::kit::define::define_codemod_plan_for(
                    &fixer,
                    &result,
                    &Value::Null,
                ) {
                    Ok(value) => value,
                    Err(error) => return error_outcome(error),
                };
                let refusals = match fix::kit::define::define_codemod_take_refusals() {
                    Ok(value) => value,
                    Err(error) => return error_outcome(error),
                };
                let refusals: Vec<Value> = refusals
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|entry| {
                        json!({
                            "ruleId": entry.pointer("/finding/ruleId").cloned().unwrap_or(Value::Null),
                            "reason": entry.get("reason").cloned().unwrap_or(Value::Null),
                        })
                    })
                    .collect();
                value_outcome(json!({"result": plan, "refusals": refusals}))
            };
            if mode == "independent" {
                let mut outcomes = Vec::new();
                for entry in input
                    .get("definitions")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    match run_definition(entry)? {
                        Outcome::Value { value } => outcomes.push(value),
                        other => return Ok(other),
                    }
                }
                value_outcome(outcomes)
            } else {
                run_definition(input)
            }
        }
        "pythonStdlib" => {
            let analyses = input
                .get("analyses")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            match upgrade::python_stdlib::analyze_with_recorded(
                "app.py",
                text(input, "version")?,
                &analyses,
            ) {
                Ok(issues) => value_outcome(issues),
                Err(error) => error_outcome(error),
            }
        }
        "lifecycleEvent" => match mode {
            "support" => result_value(lifecycle_event::is_support_phase_milestone(
                input.get("event").unwrap_or(&Value::Null),
            )),
            "impact" => result_value(lifecycle_event::is_component_impact_rule(
                input.get("rule").unwrap_or(&Value::Null),
            )),
            _ => result_value(lifecycle_event::report_lifecycle_event(
                input.get("event").unwrap_or(&Value::Null),
            )),
        },
        "treeSitterHelpers" => match mode {
            "grammar" => {
                let language: offing::types::SourceLanguage =
                    serde_json::from_value(input.get("language").cloned().unwrap_or(Value::Null))
                        .map_err(|error| error.to_string())?;
                match usage::tree_sitter::grammar_for(&language, text(input, "path")?) {
                    Ok(grammar) => option_outcome(grammar.map(|value| value.name())),
                    Err(error) => error_outcome(error),
                }
            }
            "locate" => {
                let locate = match usage::tree_sitter::line_locator(text(input, "source")?) {
                    Ok(locate) => locate,
                    Err(error) => return error_outcome(error),
                };
                let (line, column) = locate(number(input, "offset")?);
                value_outcome(json!({"line": line, "column": column}))
            }
            _ => {
                let lines: Vec<String> = input
                    .get("lines")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect();
                result_value(usage::tree_sitter::line_excerpt(
                    &lines,
                    number(input, "line")?,
                ))
            }
        },
        "scanCache" => {
            let directory = input
                .get("directory")
                .and_then(Value::as_str)
                .unwrap_or("cache");
            let files = input.get("files").cloned().unwrap_or_else(|| json!({}));
            scan_cache::scan_cache_new(Some(directory), Some(&json!({"files": files})))
                .map_err(|error| error.message)?;
            let mut entry = input.get("entry").cloned().unwrap_or_else(|| json!({}));
            let outcome = (|| -> CoreResult<Option<Value>> {
                match mode {
                    "get" => scan_cache::scan_cache_get(&entry),
                    "get-miss" => {
                        if let Some(object) = entry.as_object_mut() {
                            object.insert("fileHash".to_owned(), json!("b".repeat(64)));
                        }
                        scan_cache::scan_cache_get(&entry)
                    }
                    "set-get" => {
                        scan_cache::scan_cache_set(&entry)?;
                        scan_cache::scan_cache_get(&entry)
                    }
                    "invalidate" => {
                        scan_cache::scan_cache_set(&entry)?;
                        scan_cache::scan_cache_invalidate(&entry)?;
                        scan_cache::scan_cache_get(&entry)
                    }
                    _ => Err(offing::port::required::JsError::type_error(
                        "unsupported scan cache fixture",
                    )),
                }
            })();
            match outcome {
                Ok(value) => option_outcome(value),
                Err(error) => error_outcome(error),
            }
        }
        "sourceFiles" => {
            let files = input.get("files").cloned().unwrap_or_else(|| json!({}));
            if mode == "has" {
                let language: offing::types::SourceLanguage =
                    serde_json::from_value(input.get("language").cloned().unwrap_or(Value::Null))
                        .map_err(|error| error.to_string())?;
                result_value(source_files::has_source_files(
                    text(input, "root")?,
                    &language,
                    Some(&files),
                ))
            } else {
                let wanted = json!({
                    "include": input.get("include").cloned().unwrap_or_else(|| json!([])),
                    "stopAtFirst": input.get("stopAtFirst").and_then(Value::as_bool).unwrap_or(false),
                });
                match source_files::source_files(text(input, "root")?, &wanted, Some(&files)) {
                    Ok(found) => value_outcome(
                        found
                            .into_iter()
                            .map(|file| {
                                json!({
                                    "path": file.get("path").cloned().unwrap_or(Value::Null),
                                    "language": file.get("language").cloned().unwrap_or(Value::Null),
                                })
                            })
                            .collect::<Vec<_>>(),
                    ),
                    Err(error) => error_outcome(error),
                }
            }
        }
        "runtimeSchedule" => result_value(runtime_lines::runtime_schedule(
            input.get("key").unwrap_or(&Value::Null),
            text(input, "asOf")?,
        )),
        other => Err(format!("unhandled core recording op {other}")),
    }
}

#[test]
fn replays_core_module_recording() {
    replay(CORE, adapter).unwrap();
}

#[test]
fn discovers_npm_and_python_workspaces_with_the_shared_walker() {
    let root = std::env::temp_dir().join(format!("offing-core-workspaces-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let write = |path: &str, text: &str| {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    };
    write("package.json", r#"{"workspaces":["packages/*","apps/**"]}"#);
    write("packages/a/package.json", "{}");
    write("packages/b/package.json", "{}");
    write("packages/b/nested/package.json", "{}");
    write("packages/empty/readme.md", "x");
    write("apps/web/package.json", "{}");
    write("node_modules/dep/package.json", "{}");
    write(
        "pyproject.toml",
        "[project]\nname = \"root\"\n\n[tool.uv.workspace]\nmembers = [\"libs/*\"]\nexclude = [\"libs/old\"]\n",
    );
    write("libs/core/pyproject.toml", "[project]\nname = \"core\"\n");
    write("libs/old/pyproject.toml", "[project]\nname = \"old\"\n");
    write("libs/readme/README.md", "x");
    assert_eq!(
        workspaces::discover_npm_workspaces(root.to_str().unwrap()).unwrap(),
        vec!["apps/web", "packages/a", "packages/b"]
    );
    assert_eq!(
        workspaces::discover_python_workspaces(root.to_str().unwrap()).unwrap(),
        vec!["libs/core"]
    );
    let usages = vec![
        json!({"location": {"path": "a.js"}}),
        json!({"location": {"path": "packages/a/x.js"}}),
        json!({"location": {"path": "packages/a/sub/y.js"}}),
    ];
    let projects = vec![
        "".to_owned(),
        "packages/a".to_owned(),
        "packages/a/sub".to_owned(),
    ];
    assert_eq!(
        workspaces::usages_owned_by(&usages, "packages/a", &projects),
        vec![json!({"location": {"path": "packages/a/x.js"}})]
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn node_file_system_and_bounded_reads_work_on_real_files() {
    use offing::types::ScanFileSystem;
    let root = node_file_system::NodeFileSystem::new()
        .make_temporary_directory("offing-core-fs-")
        .unwrap();
    let file = format!("{root}/nested/file.json");
    let fs = node_file_system::NodeFileSystem::new();
    fs.write_text(&file, r#"{"engines":{"node":"^20.0.0"}}"#)
        .unwrap();
    assert!(fs.exists(&file).unwrap());
    assert_eq!(
        fs.read_text(&file).unwrap(),
        r#"{"engines":{"node":"^20.0.0"}}"#
    );
    let read = package_files::read_bounded_file(&file).unwrap().unwrap();
    assert_eq!(read["contents"], r#"{"engines":{"node":"^20.0.0"}}"#);
    assert!(read.get("skipped").is_none());
    let parsed = package_files::parse_bounded_json(read["contents"].as_str().unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(parsed["value"]["engines"]["node"], "^20.0.0");
    assert_eq!(package_files::json_nesting_depth("[[]]").unwrap(), 2.0);
    assert!(package_files::parse_bounded_json("{").unwrap().is_none());
    let big = format!("{root}/big.json");
    fs.write_text(&big, &"x".repeat(1_048_577)).unwrap();
    let skipped = package_files::read_bounded_file(&big).unwrap().unwrap();
    assert_eq!(skipped["skipped"]["reason"], "file-too-large");
    fs.write_text_atomically(&file, "replaced").unwrap();
    assert_eq!(fs.read_text(&file).unwrap(), "replaced");
    fs.copy(&file, &format!("{root}/copy.txt")).unwrap();
    assert_eq!(
        fs.read_text(&format!("{root}/copy.txt")).unwrap(),
        "replaced"
    );
    fs.remove(&root).unwrap();
    assert!(!fs.exists(&root).unwrap());
}

#[allow(dead_code)]
fn input(ids: &[&str]) -> Vec<Value> {
    let corpus: Value = serde_json::from_str(CORE).unwrap();
    corpus["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| ids.contains(&case["id"].as_str().unwrap_or("")))
        .map(|case| case["input"].clone())
        .collect()
}
