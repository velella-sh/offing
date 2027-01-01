use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use offing::differential::{Outcome, replay};
use offing::port::compat_check::facts::{
    FactExtra, RepositoryFile, VersionFact, collect_version_facts, fact, incompatibility, line_of,
    nearest, open_repository, table_purls, versions_of,
};
use offing::port::detectors::ruby::parse_gemspec::parse_gemspec;
use offing::port::drift::dockerfile_arg::arg_images;
use offing::port::drift::index::{DRIFT_COLLECTORS, analyze_drift, compare_releases};
use offing::port::drift::java::setup_java_versions;
use offing::port::drift::php::setup_php_versions;
use offing::port::drift::python::setup_python_versions;
use offing::port::drift::ruby::setup_ruby_versions;
use offing::port::drift::types::RuntimePin;
use offing::port::required::{CoreResult, JsError};
use serde::Serialize;
use serde_json::{Value, json};

const CORPUS: &str = include_str!("../../../rust/module-cases/drift.json");

const MANIFESTS: &[&str] = &[
    "package.json",
    "package-lock.json",
    "npm-shrinkwrap.json",
    "pnpm-lock.yaml",
    "yarn.lock",
    "composer.json",
    "composer.lock",
    "Gemfile",
    "Gemfile.lock",
    "go.mod",
    "go.sum",
    "go.work",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "build.sbt",
    "gradle.lockfile",
    "pubspec.yaml",
    "pubspec.lock",
    "mix.exs",
    "mix.lock",
    "Cargo.toml",
    "Cargo.lock",
    "pyproject.toml",
    "poetry.lock",
    "Pipfile",
    "Pipfile.lock",
    "requirements.txt",
    "uv.lock",
    "pdm.lock",
    "packages.lock.json",
    "Directory.Packages.props",
    "Package.swift",
    "Package.resolved",
    "Podfile",
    "Podfile.lock",
];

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

fn text<'a>(input: &'a Value, key: &str) -> Result<&'a str, String> {
    input
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("input `{key}` must be a string"))
}

fn scanner_recognizes(name: &str) -> bool {
    name.to_ascii_lowercase().contains("dockerfile")
        || MANIFESTS.contains(&name)
        || name.ends_with(".lock")
        || name.ends_with(".lockb")
        || name.ends_with(".csproj")
        || name.ends_with(".fsproj")
        || name.ends_with(".vbproj")
}

fn fixture_real_name(stored: &str) -> String {
    let Some(base) = stored.strip_suffix(".fixture") else {
        return stored.to_owned();
    };
    let segments: Vec<&str> = base
        .split('.')
        .map(|segment| {
            if segment == "image" {
                "Dockerfile"
            } else {
                segment
            }
        })
        .collect();
    let name = segments.join(".");
    if scanner_recognizes(&name) {
        name
    } else {
        stored.to_owned()
    }
}

fn copy_restored(source: &Path, target: &Path) -> Result<(), String> {
    std::fs::create_dir_all(target).map_err(|error| error.to_string())?;
    for entry in std::fs::read_dir(source).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let from = entry.path();
        if entry
            .file_type()
            .map_err(|error| error.to_string())?
            .is_dir()
        {
            copy_restored(&from, &target.join(&name))?;
        } else if entry
            .file_type()
            .map_err(|error| error.to_string())?
            .is_file()
        {
            std::fs::copy(&from, target.join(fixture_real_name(&name)))
                .map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}

struct Materialized {
    path: PathBuf,
}

impl Materialized {
    fn new(label: &str, input: &Value) -> Result<Self, String> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "offing-drift-case-{label}-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).map_err(|error| error.to_string())?;
        if let Some(fixture) = input.get("fixture").and_then(Value::as_str) {
            let source = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(fixture);
            copy_restored(&source, &path)?;
        }
        if let Some(files) = input.get("files").and_then(Value::as_object) {
            for (name, contents) in files {
                let Some(contents) = contents.as_str() else {
                    return Err(format!("file `{name}` must be a string"));
                };
                let target = path.join(name);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
                }
                std::fs::write(target, contents).map_err(|error| error.to_string())?;
            }
        }
        Ok(Self { path })
    }

    fn path(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }
}

impl Drop for Materialized {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn ignored_for(input: &Value) -> impl Fn(&str) -> bool {
    let prefixes: Vec<String> = input
        .get("ignored")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    move |candidate| {
        prefixes
            .iter()
            .any(|prefix| candidate == prefix || candidate.starts_with(&format!("{prefix}/")))
    }
}

fn adapter(input: &Value) -> Result<Outcome, String> {
    match text(input, "op")? {
        "collect" => {
            let runtime = text(input, "runtime")?;
            let repo = Materialized::new("collect", input)?;
            let collector = DRIFT_COLLECTORS
                .iter()
                .find(|collector| collector.runtime == runtime)
                .ok_or_else(|| format!("unknown runtime {runtime}"))?;
            result_value(collector_collect(collector, &repo.path()))
        }
        "analyze" => {
            let repo = Materialized::new("analyze", input)?;
            let root = repo.path();
            match input.get("runtime").and_then(Value::as_str) {
                Some(runtime) => {
                    let collector = DRIFT_COLLECTORS
                        .iter()
                        .find(|collector| collector.runtime == runtime)
                        .ok_or_else(|| format!("unknown runtime {runtime}"))?;
                    result_value(analyze_drift(&root, Some(std::slice::from_ref(collector))))
                }
                None => result_value(analyze_drift(&root, None)),
            }
        }
        "align" => {
            let runtime = text(input, "runtime")?;
            let pin: RuntimePin = serde_json::from_value(
                input
                    .get("pin")
                    .cloned()
                    .ok_or_else(|| "missing pin".to_owned())?,
            )
            .map_err(|error| error.to_string())?;
            let collector = DRIFT_COLLECTORS
                .iter()
                .find(|collector| collector.runtime == runtime)
                .ok_or_else(|| format!("unknown runtime {runtime}"))?;
            let Some(align) = collector.align else {
                return Ok(Outcome::Undefined);
            };
            option_outcome(align(&pin, text(input, "line")?, text(input, "release")?))
        }
        "compareReleases" => value_outcome(compare_releases(text(input, "a")?, text(input, "b")?)),
        "gemspec" => value_outcome(parse_gemspec(text(input, "text")?)),
        "argImages" => {
            let images: Vec<String> = input
                .get("images")
                .and_then(Value::as_array)
                .ok_or_else(|| "images must be an array".to_owned())?
                .iter()
                .map(|value| {
                    value
                        .as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| "image must be a string".to_owned())
                })
                .collect::<Result<_, _>>()?;
            value_outcome(arg_images(text(input, "text")?, &images))
        }
        "setupVersions" => {
            let contents = text(input, "text")?;
            match text(input, "runtime")? {
                "java" => value_outcome(setup_java_versions(contents)),
                "php" => value_outcome(setup_php_versions(contents)),
                "python" => value_outcome(setup_python_versions(contents)),
                "ruby" => value_outcome(setup_ruby_versions(contents)),
                other => Err(format!("unknown setup runtime {other}")),
            }
        }
        "lineOf" => value_outcome(line_of(text(input, "contents")?, text(input, "needle")?)),
        "versionsOf" => {
            let version = text(input.get("fact").ok_or("missing fact")?, "version")?.to_owned();
            let line = input
                .get("fact")
                .and_then(|fact| fact.get("line"))
                .and_then(Value::as_bool);
            let fact = VersionFact {
                purl: String::new(),
                version,
                location: offing::types::SourceLocation {
                    path: String::new(),
                    line: None,
                    column: None,
                    json_pointer: None,
                },
                workspace: String::new(),
                line,
                build: None,
            };
            value_outcome(versions_of(&fact))
        }
        "nearest" => {
            let subject: VersionFact = parse_field(input, "subject")?;
            let candidates: Vec<VersionFact> = parse_field(input, "candidates")?;
            value_outcome(nearest(&subject, &candidates))
        }
        "incompatibility" => {
            let domain = parse_field(input, "domain")?;
            let subject: VersionFact = parse_field(input, "subject")?;
            let requires: VersionFact = parse_field(input, "requires")?;
            let source = parse_field(input, "source")?;
            value_outcome(incompatibility(
                domain,
                &subject,
                &requires,
                text(input, "constraint")?,
                &source,
            ))
        }
        "fact" => {
            let file: RepositoryFile = parse_field(input, "file")?;
            let extra: FactExtra = input
                .get("extra")
                .cloned()
                .map(serde_json::from_value)
                .transpose()
                .map_err(|error| error.to_string())?
                .unwrap_or_default();
            let line = input.get("line").and_then(Value::as_f64).unwrap_or(0.0);
            value_outcome(fact(
                &file,
                text(input, "purl")?,
                text(input, "version")?,
                line,
                extra,
            ))
        }
        "tablePurls" => result_value(table_purls().map(|set| set.into_iter().collect::<Vec<_>>())),
        "openRepository" => {
            let repo = Materialized::new("open", input)?;
            let ignored = ignored_for(input);
            let repository =
                open_repository(&repo.path(), &ignored).map_err(|error| error.message)?;
            let wanted: Option<Vec<&str>> = input
                .get("wanted")
                .and_then(Value::as_array)
                .map(|items| items.iter().filter_map(Value::as_str).collect());
            let wanted_fn =
                |name: &str, _path: &str| wanted.as_ref().is_none_or(|names| names.contains(&name));
            let files = repository.read(&wanted_fn).map_err(|error| error.message)?;
            value_outcome(json!({
                "paths": repository.paths,
                "files": files,
            }))
        }
        "collectVersionFacts" => {
            let repo = Materialized::new("facts", input)?;
            let ignored = ignored_for(input);
            let repository =
                open_repository(&repo.path(), &ignored).map_err(|error| error.message)?;
            result_value(collect_version_facts(&repository, &ignored))
        }
        other => Err(format!("unknown drift op {other}")),
    }
}

fn parse_field<T: serde::de::DeserializeOwned>(input: &Value, key: &str) -> Result<T, String> {
    let value = input
        .get(key)
        .cloned()
        .ok_or_else(|| format!("missing {key}"))?;
    serde_json::from_value(value).map_err(|error| error.to_string())
}

fn collector_collect(
    collector: &offing::port::drift::types::DriftCollector,
    root: &str,
) -> CoreResult<Vec<RuntimePin>> {
    (collector.collect)(root)
}

#[test]
fn replays_drift_module_recording() {
    replay(CORPUS, adapter).unwrap();
}

#[test]
fn drift_examples_match_the_committed_golden_report() {
    let repo = Materialized::new("golden", &json!({ "fixture": "examples/drift" })).unwrap();
    let report = analyze_drift(&repo.path(), None).unwrap();
    let actual = normalize(serde_json::to_value(report).unwrap());
    let expected: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/drift-golden/examples.json"
    ))
    .unwrap();
    assert_eq!(actual, normalize(expected));
}
