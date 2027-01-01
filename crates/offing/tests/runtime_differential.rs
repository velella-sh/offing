mod package_common;

use offing::differential::{Outcome, replay};
use offing::port::detectors::android::gradle_scan::mask_gradle_source;
use offing::port::detectors::android::index::analyze_with_rules as android_analyze;
use offing::port::detectors::android::parse_build_gradle::parse_android_build_gradle;
use offing::port::detectors::android::parse_libs_versions_toml::parse_android_libs_versions_toml;
use offing::port::detectors::android::parse_settings_gradle::parse_android_settings_gradle;
use offing::port::detectors::dotnet::index::{
    analyze_with_rules as dotnet_analyze, target_version,
};
use offing::port::detectors::dotnet::parse_global_json::parse_global_json;
use offing::port::detectors::dotnet::parse_msbuild::parse_msbuild;
use offing::port::detectors::dotnet::parse_packages_lock::parse_packages_lock;
use offing::port::detectors::java::index::analyze_with_rules as java_analyze;
use offing::port::detectors::java::parse_catalog::{parse_catalog, parse_catalog_index};
use offing::port::detectors::java::parse_gradle::parse_gradle;
use offing::port::detectors::java::parse_pins::{
    parse_java_version, parse_sdkmanrc, parse_tool_versions as parse_java_tool_versions,
};
use offing::port::detectors::java::parse_pom::parse_pom;
use offing::port::detectors::java::parse_wrapper::parse_wrapper;
use offing::port::detectors::java::xml::parse_xml;
use offing::port::detectors::ruby::index::{RubyUsageBoundary, analyze_with_rules as ruby_analyze};
use offing::port::detectors::ruby::parse_gemfile::parse_gemfile;
use offing::port::detectors::ruby::parse_gemfile_lock::parse_gemfile_lock;
use offing::port::detectors::ruby::parse_ruby_requirement::allowed_ruby_lines;
use offing::port::detectors::ruby::parse_ruby_runtime::{
    parse_ruby_version, parse_tool_versions as parse_ruby_tool_versions,
};
use offing::port::detectors::scala::index::analyze_with_rules as scala_analyze;
use offing::port::detectors::scala::parse_build_properties::parse_build_properties;
use offing::port::detectors::scala::parse_build_sbt::parse_build_sbt;
use offing::port::detectors::scala::parse_scala_version::parse_scala_version;
use offing::port::required::{CoreResult, JsError};
use offing::types::SourceUsage;
use package_common::{TempRepo, TestBoundary, context, registry_rules};
use serde::Serialize;
use serde_json::Value;

const CORPUS: &str = include_str!("../../../rust/module-cases/runtime-detectors.json");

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

fn boundary_from_input(input: &Value) -> Result<TestBoundary, String> {
    let mut boundary = TestBoundary::new();
    let Some(source_usage) = input
        .pointer("/injected/sourceUsage")
        .and_then(Value::as_object)
    else {
        return Ok(boundary);
    };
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
    if let Some(dynamic) = source_usage.get("dynamic").and_then(Value::as_array) {
        boundary.dynamic = dynamic.clone();
    }
    Ok(boundary)
}

impl RubyUsageBoundary for TestBoundary {
    fn find_ruby_dynamic_references(&self, _root: &str) -> CoreResult<Vec<Value>> {
        Ok(self.dynamic.clone())
    }
}

fn rules_for(input: &Value, name: &str) -> Result<Vec<Value>, String> {
    match input.get("rules") {
        Some(rules) => rules
            .as_array()
            .cloned()
            .ok_or_else(|| "input rules must be an array".to_owned()),
        None => Ok(registry_rules(name)),
    }
}

fn files_repo(label: &str, input: &Value) -> Result<TempRepo, String> {
    let repo = TempRepo::new(label);
    let files = input
        .get("files")
        .and_then(Value::as_object)
        .ok_or_else(|| "input files must be an object".to_owned())?;
    let owned: Vec<(String, String)> = files
        .iter()
        .map(|(name, contents)| {
            contents
                .as_str()
                .map(|text| (name.clone(), text.to_owned()))
                .ok_or_else(|| format!("file `{name}` must be a string"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let borrowed: Vec<(&str, &str)> = owned
        .iter()
        .map(|(name, contents)| (name.as_str(), contents.as_str()))
        .collect();
    repo.write(&borrowed);
    Ok(repo)
}

fn analysis_outcome(
    result: CoreResult<offing::types::DetectorAnalysis>,
) -> Result<Outcome, String> {
    match result {
        Ok(analysis) => value_outcome(analysis),
        Err(error) => error_outcome(error),
    }
}

fn runtime_adapter(input: &Value) -> Result<Outcome, String> {
    let op = text(input, "op")?;
    match op {
        "android.mask" => option_outcome(mask_gradle_source(text(input, "text")?)),
        "android.buildGradle" => value_outcome(parse_android_build_gradle(text(input, "text")?)),
        "android.settingsGradle" => {
            value_outcome(parse_android_settings_gradle(text(input, "text")?))
        }
        "android.libsToml" => value_outcome(parse_android_libs_versions_toml(text(input, "text")?)),
        "dotnet.globalJson" => result_value(parse_global_json(text(input, "text")?)),
        "dotnet.msbuild" => value_outcome(parse_msbuild(text(input, "text")?)),
        "dotnet.packagesLock" => result_value(parse_packages_lock(text(input, "text")?)),
        "dotnet.targetVersion" => value_outcome(target_version(text(input, "text")?)),
        "dotnet.analyze" => {
            let rules = rules_for(input, "dotnet")?;
            let boundary = boundary_from_input(input)?;
            let repo = files_repo("runtime-dotnet", input)?;
            analysis_outcome(dotnet_analyze(&context(repo.path()), &rules, &boundary))
        }
        "android.analyze" => {
            let rules = rules_for(input, "android")?;
            let boundary = boundary_from_input(input)?;
            let repo = files_repo("runtime-android", input)?;
            analysis_outcome(android_analyze(&context(repo.path()), &rules, &boundary))
        }
        "java.pom" => result_value(parse_pom(text(input, "text")?)),
        "java.xml" => option_outcome(parse_xml(text(input, "text")?)),
        "java.gradle" => {
            let catalog = input
                .get("catalog")
                .and_then(Value::as_str)
                .map(parse_catalog_index);
            value_outcome(parse_gradle(text(input, "text")?, catalog.as_ref()))
        }
        "java.wrapper" => value_outcome(parse_wrapper(text(input, "text")?)),
        "java.javaVersion" => result_value(parse_java_version(text(input, "text")?)),
        "java.sdkmanrc" => result_value(parse_sdkmanrc(text(input, "text")?)),
        "java.toolVersions" => result_value(parse_java_tool_versions(text(input, "text")?)),
        "java.catalog" => result_value(parse_catalog(text(input, "text")?)),
        "java.analyze" => {
            let rules = rules_for(input, "java")?;
            let boundary = boundary_from_input(input)?;
            let repo = files_repo("runtime-java", input)?;
            analysis_outcome(java_analyze(&context(repo.path()), &rules, &boundary))
        }
        "ruby.runtime" => value_outcome(parse_ruby_version(text(input, "text")?)),
        "ruby.toolVersions" => result_value(parse_ruby_tool_versions(text(input, "text")?)),
        "ruby.requirement" => {
            let requirements: Vec<String> = input
                .get("requirements")
                .and_then(Value::as_array)
                .ok_or_else(|| "requirements must be an array".to_owned())?
                .iter()
                .map(|value| {
                    value
                        .as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| "requirement must be a string".to_owned())
                })
                .collect::<Result<Vec<_>, _>>()?;
            option_outcome(allowed_ruby_lines(&requirements))
        }
        "ruby.gemfile" => value_outcome(parse_gemfile(text(input, "text")?)),
        "ruby.gemfileLock" => value_outcome(parse_gemfile_lock(text(input, "text")?)),
        "ruby.analyze" => {
            let rules = rules_for(input, "ruby")?;
            let boundary = boundary_from_input(input)?;
            let repo = files_repo("runtime-ruby", input)?;
            analysis_outcome(ruby_analyze(&context(repo.path()), &rules, &boundary))
        }
        "scala.version" => value_outcome(parse_scala_version(text(input, "text")?)),
        "scala.buildSbt" => value_outcome(parse_build_sbt(text(input, "text")?)),
        "scala.buildProperties" => value_outcome(parse_build_properties(text(input, "text")?)),
        "scala.analyze" => {
            let rules = rules_for(input, "scala")?;
            let repo = files_repo("runtime-scala", input)?;
            analysis_outcome(scala_analyze(&context(repo.path()), &rules))
        }
        other => Err(format!("unhandled runtime recording op {other}")),
    }
}

#[test]
fn replays_runtime_detector_module_recording() {
    replay(CORPUS, runtime_adapter).unwrap();
}
