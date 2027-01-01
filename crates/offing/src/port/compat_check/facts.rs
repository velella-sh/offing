//! Port of `src/compat-check/facts.ts`.

use std::collections::HashMap;
use std::sync::LazyLock;

use indexmap::{IndexMap, IndexSet};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::port::detectors::android::parse_libs_versions_toml::parse_android_libs_versions_toml;
use crate::port::detectors::android::parse_settings_gradle::parse_android_settings_gradle;
use crate::port::detectors::container::parse_compose::parse_compose;
use crate::port::detectors::java::parse_gradle::parse_gradle;
use crate::port::detectors::java::parse_pom::parse_pom;
use crate::port::detectors::java::parse_wrapper::parse_wrapper;
use crate::port::detectors::npm::lockfiles::index::collect_lock_data;
use crate::port::detectors::npm::lockfiles::shared::ResolvedVersions;
use crate::port::detectors::package_support::{
    js_ordered_keys, replace_lone_surrogates, resolve_path,
};
use crate::port::detectors::python::parse_lockfiles::collect_lockfiles;
use crate::port::detectors::python::parse_pyproject::collect_pyproject_dependencies;
use crate::port::detectors::python::shared::{parse_requirement, parse_toml_document};
use crate::port::detectors::python::types::Dependencies;
use crate::port::drift::java::JAVA_COLLECTOR;
use crate::port::drift::nodejs::NODEJS_DRIFT_COLLECTOR;
use crate::port::drift::python::PYTHON_COLLECTOR;
use crate::port::drift::types::{
    DriftSource, js_regex, parse_image_ref, posix_dirname, posix_join, split_crlf_lines,
};
use crate::port::engine::discover::list_repository_files;
use crate::port::node_file_system::NodeFileSystem;
use crate::port::package_files::read_bounded_file;
use crate::port::required::{CoreResult, JsError};
use crate::types::{Incompatibility, IncompatibilityDomain, IncompatibilitySource, SourceLocation};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionFact {
    pub purl: String,
    pub version: String,
    pub location: SourceLocation,
    pub workspace: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct FactExtra {
    pub line: Option<bool>,
    pub build: Option<String>,
    pub workspace: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryFile {
    pub path: String,
    pub workspace: String,
    pub contents: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repository {
    pub root: String,
    pub paths: Vec<String>,
}

impl Repository {
    /// The files whose base name passes `wanted`, skipping unreadable and oversized ones.
    pub fn read(&self, wanted: &dyn Fn(&str, &str) -> bool) -> CoreResult<Vec<RepositoryFile>> {
        let mut files = Vec::new();
        for path in &self.paths {
            let name = path.rsplit('/').next().unwrap_or(path);
            if !wanted(name, path) {
                continue;
            }
            let candidate = resolve_path(&self.root, &[path]);
            let Ok(Some(value)) = read_bounded_file(&candidate) else {
                continue;
            };
            let Some(contents) = value.get("contents").and_then(Value::as_str) else {
                continue;
            };
            files.push(RepositoryFile {
                path: path.clone(),
                workspace: posix_dirname(path),
                contents: contents.to_owned(),
            });
        }
        Ok(files)
    }
}

pub fn open_repository(root: &str, ignored: &dyn Fn(&str) -> bool) -> CoreResult<Repository> {
    let file_system = NodeFileSystem::new();
    let paths = list_repository_files(root, &file_system, None)?
        .into_iter()
        .filter(|path| !ignored(path))
        .collect();
    Ok(Repository {
        root: root.to_owned(),
        paths,
    })
}

/// The PURLs any Ebb compatibility table names, as a subject or as a requirement.
pub fn table_purls() -> CoreResult<IndexSet<String>> {
    let tables = velella_ebb::compat::bundled_compatibility_tables()
        .map_err(|error| JsError::error(error.message))?;
    let mut purls = IndexSet::new();
    for table in tables {
        for row in table
            .get("rows")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(subject) = row.get("subject").and_then(Value::as_str) {
                purls.insert(subject.to_owned());
            }
            for requirement in row
                .get("requires")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                if let Some(purl) = requirement.get("purl").and_then(Value::as_str) {
                    purls.insert(purl.to_owned());
                }
            }
        }
    }
    Ok(purls)
}

pub fn line_of(contents: &str, needle: &str) -> f64 {
    match contents.find(needle) {
        None => 1.0,
        Some(index) => (contents[..index].matches('\n').count() + 1) as f64,
    }
}

pub fn fact(
    file: &RepositoryFile,
    purl: &str,
    version: &str,
    line: f64,
    extra: FactExtra,
) -> VersionFact {
    VersionFact {
        purl: purl.to_owned(),
        version: version.to_owned(),
        location: SourceLocation {
            path: file.path.clone(),
            line: Some(line),
            column: None,
            json_pointer: None,
        },
        workspace: extra.workspace.unwrap_or_else(|| file.workspace.clone()),
        line: extra.line,
        build: extra.build,
    }
}

fn object_like(value: Option<&Value>) -> Map<String, Value> {
    match value {
        Some(Value::Object(map)) => js_ordered_keys(map)
            .into_iter()
            .filter_map(|key| map.get(&key).map(|item| (key, item.clone())))
            .collect(),
        Some(Value::Array(items)) => items
            .iter()
            .enumerate()
            .map(|(index, item)| (index.to_string(), item.clone()))
            .collect(),
        _ => Map::new(),
    }
}

fn json(contents: &str) -> Map<String, Value> {
    match serde_json::from_str::<Value>(&replace_lone_surrogates(contents)) {
        Ok(value) => object_like(Some(&value)),
        Err(_) => Map::new(),
    }
}

fn record(value: Option<&Value>) -> Map<String, Value> {
    object_like(value)
}

fn declaration_str<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn declaration_line(value: &Value) -> f64 {
    value.get("line").and_then(Value::as_f64).unwrap_or(0.0)
}

fn locked_version(
    root: &str,
    workspace: &str,
    name: &str,
    cache: &mut HashMap<String, ResolvedVersions>,
    load: &mut dyn FnMut(&str) -> CoreResult<ResolvedVersions>,
) -> CoreResult<Option<String>> {
    let mut directory = workspace.to_owned();
    loop {
        let resolved = match cache.get(&directory) {
            Some(resolved) => resolved.clone(),
            None => {
                let resolved = load(&resolve_path(root, &[&directory]))?;
                cache.insert(directory.clone(), resolved.clone());
                resolved
            }
        };
        if let Some(versions) = resolved.get(name) {
            return Ok(if versions.len() == 1 {
                versions.iter().next().cloned()
            } else {
                None
            });
        }
        if directory == "." {
            return Ok(None);
        }
        directory = posix_dirname(&directory);
    }
}

static EXACT_NPM: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^v?(\d+\.\d+\.\d+(?:-[A-Za-z0-9_.]+)?)$").expect("npm exact"));

pub fn npm_facts(
    repository: &Repository,
    known: &IndexSet<String>,
) -> CoreResult<Vec<VersionFact>> {
    let mut cache: HashMap<String, ResolvedVersions> = HashMap::new();
    let mut load = |directory: &str| -> CoreResult<ResolvedVersions> {
        Ok(collect_lock_data(directory)?.versions)
    };
    let mut facts = Vec::new();
    for file in repository.read(&|name, _| name == "package.json")? {
        let manifest = json(&file.contents);
        let mut declared = object_like(manifest.get("devDependencies"));
        for (name, value) in object_like(manifest.get("dependencies")) {
            declared.insert(name, value);
        }
        for (name, spec) in declared {
            let encoded = name
                .strip_prefix('@')
                .map_or_else(|| name.clone(), |rest| format!("%40{rest}"));
            let purl = format!("pkg:npm/{encoded}");
            if !known.contains(&purl) {
                continue;
            }
            let Value::String(spec) = spec else {
                continue;
            };
            let exact = EXACT_NPM
                .captures(&spec)
                .and_then(|captures| captures.get(1))
                .map(|matched| matched.as_str().to_owned());
            let version = match exact {
                Some(version) => Some(version),
                None => locked_version(
                    &repository.root,
                    &file.workspace,
                    &name,
                    &mut cache,
                    &mut load,
                )?,
            };
            if let Some(version) = version {
                let line = line_of(&file.contents, &format!("\"{name}\""));
                facts.push(fact(&file, &purl, &version, line, FactExtra::default()));
            }
        }
    }
    Ok(facts)
}

pub struct PythonDependency {
    pub name: String,
    pub constraint: String,
    pub line: f64,
}

static REQUIREMENT_COMMENT: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"(?P<space>\s)#.*$").expect("requirement comment"));

fn strip_requirement_comment(text: &str) -> String {
    match REQUIREMENT_COMMENT.captures(text) {
        Some(captures) => {
            let key = captures.get(1).map(|matched| matched.start()).unwrap_or(0);
            text[..key].to_owned()
        }
        None => text.to_owned(),
    }
}

pub fn python_dependencies(file: &RepositoryFile) -> Vec<PythonDependency> {
    if file.path.ends_with("pyproject.toml") {
        let Some(document) = parse_toml_document(&file.contents) else {
            return Vec::new();
        };
        let mut found: Dependencies = Dependencies::new();
        collect_pyproject_dependencies(
            &file.path,
            &file.contents,
            &document,
            &mut found,
            &mut IndexMap::new(),
        );
        return found
            .into_values()
            .map(|dependency| PythonDependency {
                name: dependency.name,
                constraint: dependency.constraint,
                line: dependency.line,
            })
            .collect();
    }
    split_crlf_lines(&file.contents)
        .into_iter()
        .enumerate()
        .filter_map(|(index, text)| {
            let clean = strip_requirement_comment(text);
            let (name, constraint) = parse_requirement(&clean)?;
            Some(PythonDependency {
                name,
                constraint,
                line: (index + 1) as f64,
            })
        })
        .collect()
}

static EXACT_PYTHON: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(
        r"^\s*={2,3}\s*(\d+(?:\.\d+)*(?:(?:a|b|rc|\.post)\d+)?)(?:\+([A-Za-z0-9_]+))?\s*(?:;.*)?$",
    )
    .expect("python exact")
});
static PYTORCH_INDEX: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"download\.pytorch\.org/whl/(cu\d+|cpu)\b").expect("pytorch index"));
static REQUIREMENTS_NAME: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^requirements.*\.txt$").expect("requirements name"));

pub fn python_facts(
    repository: &Repository,
    known: &IndexSet<String>,
) -> CoreResult<Vec<VersionFact>> {
    let mut cache: HashMap<String, ResolvedVersions> = HashMap::new();
    let mut load = |directory: &str| -> CoreResult<ResolvedVersions> {
        let mut resolved = ResolvedVersions::new();
        collect_lockfiles(directory, &mut resolved)?;
        Ok(resolved)
    };
    let manifests =
        repository.read(&|name, _| name == "pyproject.toml" || REQUIREMENTS_NAME.is_match(name))?;
    let mut facts = Vec::new();
    for file in manifests {
        let index_build = PYTORCH_INDEX
            .captures(&file.contents)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str().to_owned());
        for dependency in python_dependencies(&file) {
            let purl = format!("pkg:pypi/{}", dependency.name);
            if !known.contains(&purl) {
                continue;
            }
            let exact = EXACT_PYTHON.captures(&dependency.constraint);
            let exact_version = exact
                .as_ref()
                .and_then(|captures| captures.get(1))
                .map(|matched| matched.as_str().to_owned());
            let locked = match exact_version {
                Some(version) => Some(version),
                None => locked_version(
                    &repository.root,
                    &file.workspace,
                    &dependency.name,
                    &mut cache,
                    &mut load,
                )?,
            };
            let Some(locked) = locked else {
                continue;
            };
            let (version, local) = match locked.split_once('+') {
                Some((version, local)) => (version.to_owned(), Some(local.to_owned())),
                None => (locked.clone(), None),
            };
            let exact_build = exact
                .as_ref()
                .and_then(|captures| captures.get(2))
                .map(|matched| matched.as_str().to_owned());
            let build = exact_build.or(local).or_else(|| {
                (dependency.name == "torch")
                    .then(|| index_build.clone())
                    .flatten()
            });
            facts.push(fact(
                &file,
                &purl,
                &version,
                dependency.line,
                FactExtra {
                    build,
                    ..FactExtra::default()
                },
            ));
        }
    }
    Ok(facts)
}

fn add_bioconductor(
    facts: &mut Vec<VersionFact>,
    file: &RepositoryFile,
    known: &IndexSet<String>,
    purl: &str,
    version: Option<&Value>,
    needle: &str,
) {
    if !known.contains(purl) {
        return;
    }
    let Some(Value::String(version)) = version else {
        return;
    };
    facts.push(fact(
        file,
        purl,
        version,
        line_of(&file.contents, needle),
        FactExtra::default(),
    ));
}

pub fn bioconductor_facts(
    repository: &Repository,
    known: &IndexSet<String>,
) -> CoreResult<Vec<VersionFact>> {
    let mut facts = Vec::new();
    for file in repository.read(&|name, _| name == "renv.lock")? {
        let lock = json(&file.contents);
        let r = record(lock.get("R"));
        add_bioconductor(
            &mut facts,
            &file,
            known,
            "pkg:generic/r",
            r.get("Version"),
            "\"R\"",
        );
        let bioconductor = record(lock.get("Bioconductor"));
        add_bioconductor(
            &mut facts,
            &file,
            known,
            "pkg:generic/bioconductor",
            bioconductor.get("Version"),
            "\"Bioconductor\"",
        );
        for (name, entry) in record(lock.get("Packages")) {
            let package = record(Some(&entry));
            if package.get("Source").and_then(Value::as_str) != Some("Bioconductor") {
                continue;
            }
            add_bioconductor(
                &mut facts,
                &file,
                known,
                &format!("pkg:bioconductor/{name}"),
                package.get("Version"),
                &format!("\"{name}\""),
            );
        }
    }
    Ok(facts)
}

const KOTLIN: &str = "pkg:maven/org.jetbrains.kotlin/kotlin-gradle-plugin";
const AGP: &str = "pkg:generic/android/agp";

pub fn gradle_build_facts(file: &RepositoryFile) -> Vec<VersionFact> {
    let mut facts = Vec::new();
    for declaration in parse_gradle(&file.contents, None) {
        match declaration_str(&declaration, "kind") {
            "kotlin-plugin" => facts.push(fact(
                file,
                KOTLIN,
                declaration_str(&declaration, "value"),
                declaration_line(&declaration),
                FactExtra::default(),
            )),
            "dependency" => {
                let purl = format!(
                    "pkg:maven/{}/{}",
                    declaration_str(&declaration, "group"),
                    declaration_str(&declaration, "artifact")
                );
                facts.push(fact(
                    file,
                    &purl,
                    declaration_str(&declaration, "version"),
                    declaration_line(&declaration),
                    FactExtra::default(),
                ));
            }
            _ => {}
        }
    }
    for declaration in parse_android_settings_gradle(&file.contents) {
        let purl = if declaration_str(&declaration, "kind") == "agp" {
            AGP
        } else {
            KOTLIN
        };
        facts.push(fact(
            file,
            purl,
            declaration_str(&declaration, "value"),
            declaration_line(&declaration),
            FactExtra::default(),
        ));
    }
    facts
}

pub fn build_file_facts(file: &RepositoryFile) -> CoreResult<Vec<VersionFact>> {
    let name = file.path.rsplit('/').next().unwrap_or(&file.path);
    if name == "pom.xml" {
        let mut facts = Vec::new();
        for declaration in parse_pom(&file.contents)? {
            if declaration_str(&declaration, "kind") != "dependency" {
                continue;
            }
            let purl = format!(
                "pkg:maven/{}/{}",
                declaration_str(&declaration, "group"),
                declaration_str(&declaration, "artifact")
            );
            facts.push(fact(
                file,
                &purl,
                declaration_str(&declaration, "version"),
                declaration_line(&declaration),
                FactExtra::default(),
            ));
        }
        return Ok(facts);
    }
    if name == "gradle-wrapper.properties" {
        let workspace = posix_join(&[&file.workspace, "..", ".."]);
        return Ok(parse_wrapper(&file.contents)
            .into_iter()
            .map(|declaration| {
                fact(
                    file,
                    "pkg:generic/gradle",
                    declaration_str(&declaration, "value"),
                    declaration_line(&declaration),
                    FactExtra {
                        workspace: Some(workspace.clone()),
                        ..FactExtra::default()
                    },
                )
            })
            .collect());
    }
    if name == "libs.versions.toml" {
        let workspace = if file.workspace.rsplit('/').next().unwrap_or(&file.workspace) == "gradle"
        {
            posix_dirname(&file.workspace)
        } else {
            file.workspace.clone()
        };
        return Ok(parse_android_libs_versions_toml(&file.contents)
            .into_iter()
            .map(|declaration| {
                let purl = if declaration_str(&declaration, "kind") == "agp" {
                    AGP
                } else {
                    KOTLIN
                };
                fact(
                    file,
                    purl,
                    declaration_str(&declaration, "value"),
                    declaration_line(&declaration),
                    FactExtra {
                        workspace: Some(workspace.clone()),
                        ..FactExtra::default()
                    },
                )
            })
            .collect());
    }
    Ok(gradle_build_facts(file))
}

static BUILD_FILE: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(
        r"^(?:pom\.xml|(?:build|settings)\.gradle(?:\.kts)?|gradle-wrapper\.properties|libs\.versions\.toml)$",
    )
    .expect("build file")
});
static COMPOSE_FILE: LazyLock<Regex> = LazyLock::new(|| {
    js_regex(r"^(?:docker-)?compose[A-Za-z0-9_.-]*\.ya?ml$").expect("compose file")
});
static IMAGE_VERSION: LazyLock<Regex> =
    LazyLock::new(|| js_regex(r"^\d+(?:\.\d+)?").expect("image version"));

fn database_purl(repository: &str) -> Option<&'static str> {
    match repository {
        "library/postgres" => Some("pkg:generic/postgresql"),
        "library/mysql" => Some("pkg:generic/mysql"),
        _ => None,
    }
}

pub fn server_facts(repository: &Repository) -> CoreResult<Vec<VersionFact>> {
    let mut facts = Vec::new();
    for file in repository.read(&|name, _| COMPOSE_FILE.is_match(name))? {
        for declaration in parse_compose(&file.contents)? {
            if declaration.kind != "image" {
                continue;
            }
            let Some(image) = parse_image_ref(&declaration.value) else {
                continue;
            };
            let Some(purl) = database_purl(&image.repository) else {
                continue;
            };
            let Some(version) = image
                .tag
                .as_deref()
                .and_then(|tag| IMAGE_VERSION.find(tag))
                .map(|matched| matched.as_str().to_owned())
            else {
                continue;
            };
            facts.push(fact(
                &file,
                purl,
                &version,
                declaration.line as f64,
                FactExtra {
                    line: Some(true),
                    ..FactExtra::default()
                },
            ));
        }
    }
    Ok(facts)
}

fn is_compile_level(path: &str) -> bool {
    path.ends_with(".gradle") || path.ends_with(".gradle.kts") || path.ends_with("pom.xml")
}

pub fn runtime_facts(root: &str, ignored: &dyn Fn(&str) -> bool) -> CoreResult<Vec<VersionFact>> {
    let collectors: [(&str, crate::port::drift::types::DriftCollector); 3] = [
        ("pkg:generic/nodejs", NODEJS_DRIFT_COLLECTOR),
        ("pkg:generic/python", PYTHON_COLLECTOR),
        ("pkg:generic/java", JAVA_COLLECTOR),
    ];
    let mut facts = Vec::new();
    for (purl, collector) in collectors {
        for pin in collector.collect(root)? {
            if pin.kind != crate::port::drift::types::PinKind::Pin {
                continue;
            }
            let Some(release) = pin.release.as_deref() else {
                continue;
            };
            if ignored(&pin.path) || is_compile_level(&pin.path) {
                continue;
            }
            facts.push(VersionFact {
                purl: purl.to_owned(),
                version: release.to_owned(),
                location: SourceLocation {
                    path: pin.path.clone(),
                    line: Some(pin.line as f64),
                    column: None,
                    json_pointer: None,
                },
                workspace: posix_dirname(&pin.path),
                line: Some(true),
                build: None,
            });
        }
    }
    Ok(facts)
}

fn fact_key(entry: &VersionFact) -> String {
    format!(
        "{} {} {} {}",
        entry.workspace,
        entry.purl,
        entry.version,
        entry.build.as_deref().unwrap_or("undefined")
    )
}

/// Every version fact an Ebb table can use.
pub fn collect_version_facts(
    repository: &Repository,
    ignored: &dyn Fn(&str) -> bool,
) -> CoreResult<Vec<VersionFact>> {
    let known = table_purls()?;
    let mut builds = Vec::new();
    for file in repository.read(&|name, _| BUILD_FILE.is_match(name))? {
        builds.extend(build_file_facts(&file)?);
    }
    let mut facts = npm_facts(repository, &known)?;
    facts.extend(python_facts(repository, &known)?);
    facts.extend(bioconductor_facts(repository, &known)?);
    facts.extend(
        builds
            .into_iter()
            .filter(|entry| known.contains(&entry.purl)),
    );
    facts.extend(server_facts(repository)?);
    facts.extend(runtime_facts(&repository.root, ignored)?);
    let mut keyed: IndexMap<String, VersionFact> = IndexMap::new();
    for entry in facts.into_iter().rev() {
        keyed.insert(fact_key(&entry), entry);
    }
    Ok(keyed.into_values().rev().collect())
}

/// The versions a fact stands for: itself, or both ends of a release line.
pub fn versions_of(fact: &VersionFact) -> Vec<String> {
    if fact.line != Some(true) {
        return vec![fact.version.clone()];
    }
    let parts: Vec<&str> = fact.version.split('.').collect();
    let rest = 3usize.saturating_sub(parts.len());
    ["0", "999"]
        .iter()
        .map(|patch| {
            let mut values: Vec<&str> = parts.clone();
            values.extend(std::iter::repeat_n(*patch, rest));
            values.join(".")
        })
        .collect()
}

/// The candidates that apply to `subject`: those stated in its own directory, otherwise in the nearest directory above
/// it, the way version managers and build tools look upwards. A sibling workspace never applies.
pub fn nearest(subject: &VersionFact, candidates: &[VersionFact]) -> Vec<VersionFact> {
    let mut directory = subject.workspace.clone();
    loop {
        let found: Vec<VersionFact> = candidates
            .iter()
            .filter(|candidate| candidate.workspace == directory)
            .cloned()
            .collect();
        if !found.is_empty() || directory == "." {
            return found;
        }
        directory = posix_dirname(&directory);
    }
}

pub fn incompatibility(
    domain: IncompatibilityDomain,
    subject: &VersionFact,
    requires: &VersionFact,
    constraint: &str,
    source: &IncompatibilitySource,
) -> Incompatibility {
    let side = |fact: &VersionFact| crate::types::StatedVersion {
        purl: fact.purl.clone(),
        version: fact.version.clone(),
        location: fact.location.clone(),
    };
    Incompatibility {
        domain,
        subject: side(subject),
        requires: side(requires),
        constraint: constraint.to_owned(),
        source: source.clone(),
    }
}
