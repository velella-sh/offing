//! Port of `src/upgrade/direct.ts`.

use std::path::Path;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::port::cooldown::{cooldown_days, cooldown_reason, line_release_date};
use crate::port::detectors::container::parse_image::parse_image_reference;
use crate::port::detectors::npm::lockfiles::index::collect_lock_data;
use crate::port::drift::command::{AlignFile, read_align_file};
use crate::port::jsonc::strip_jsonc;
use crate::port::offing_error::{PortError, PortResult, js_json_parse, js_resolve, node_fs_error};
use crate::port::required::js_number;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FileChange {
    pub path: String,
    pub before: String,
    pub after: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpgradePlan {
    pub name: String,
    pub version: String,
    pub changes: Vec<FileChange>,
    pub refusals: Vec<String>,
    pub warnings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct Planned {
    purl: String,
    changes: Vec<FileChange>,
    refusals: Vec<String>,
    warnings: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RegularFile {
    Text(String),
    Reason(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum KeepVariant {
    Tag { tag: String, change: Option<String> },
    Reason(String),
}

pub type CollectFn = Box<dyn Fn(&str) -> PortResult<Vec<Value>>>;
pub type AlignFn = Box<dyn Fn(&Value, &str, &str) -> Option<String>>;
pub type MoveRuntimePinsFn =
    Box<dyn Fn(&str, &[Value], &str, &mut dyn FnMut(&Value, &str)) -> PortResult<Vec<FileChange>>>;
pub type AnalyzeDriftFn = Box<dyn Fn(&str, &str) -> PortResult<Value>>;
pub type RegularFileFn = Box<dyn Fn(&str, &str) -> RegularFile>;
pub type WithOverrideFn = Box<dyn Fn(&str, &[&str], &str, &str) -> String>;
pub type LockfileNameFn = Box<dyn Fn(&str) -> Option<String>>;
pub type RunFn = Box<dyn Fn(&str, &[String], &str) -> Result<String, String>>;
pub type PublishedFn = Box<dyn Fn(&str, &str) -> bool>;
pub type KeepVariantFn = Box<dyn Fn(&str, &str, &str) -> PortResult<KeepVariant>>;
pub type CheckDependencyFn = Box<dyn Fn(&Value) -> PortResult<Value>>;

/// One drift collector injected from the deferred Drift package.
pub struct UpgradeDriftCollector {
    pub runtime: String,
    pub collect: CollectFn,
    pub align: Option<AlignFn>,
}

/// Seams for modules owned by the Drift and Fix packages.
pub struct UpgradeSeams {
    pub drift: Vec<UpgradeDriftCollector>,
    pub is_upgrade_runtime: Box<dyn Fn(&str) -> bool>,
    pub move_runtime_pins: MoveRuntimePinsFn,
    pub analyze_drift: AnalyzeDriftFn,
    pub regular_file: RegularFileFn,
    pub with_override: WithOverrideFn,
    pub lockfile_name: LockfileNameFn,
    pub run: RunFn,
    pub published: PublishedFn,
    pub keep_variant: KeepVariantFn,
    pub check_dependency: CheckDependencyFn,
}

static UPGRADE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:(?:npm|image):)?@?[a-z0-9][a-z0-9._/-]{0,127}$").expect("name")
});
static UPGRADE_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^v?\d[0-9a-z.+-]{0,63}$").expect("version"));
static DOTTED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d+(?:\.\d+){0,2}$").expect("dotted"));
static SIMPLE_RANGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(\^|~|>=)?v?\d+(?:\.\d+){0,2}(?:-[0-9a-z.-]+)?$").expect("simple range")
});
static DOCKERFILE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:Dockerfile|Containerfile)(?:\.[\w.-]+)?$|\.(?:Dockerfile|Containerfile)$")
        .expect("dockerfile")
});
static YAML_WITH_IMAGES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\.github/workflows/[^/]+\.ya?ml$|(?:^|/)(?:docker-)?compose[\w.-]*\.ya?ml$|^\.gitlab-ci\.yml$")
        .expect("yaml with images")
});
static FROM_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(\s*FROM\s+(?:--\S+\s+)*)(\S+)(.*)$").expect("from line"));
static IMAGE_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^(\s*(?:-\s*)?(?:image|container)\s*:\s*["']?)([^\s#"']+)(.*)$"#)
        .expect("image line")
});
static RELEASE_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^v?\d+(?:\.\d+)*(-[A-Za-z0-9_.-]+)?$").expect("release tag"));
static TARGET_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:(npm|image):)?(.*)$").expect("target"));
static SEMVER_VALID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^v?([0-9]+)\.([0-9]+)\.([0-9]+)(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?(?:\+([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?$")
        .expect("semver")
});
static SEMVER_COERCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+)(?:\.(\d+))?(?:\.(\d+))?").expect("coerce"));

const DEPENDENCY_SECTIONS: [&str; 3] = ["dependencies", "devDependencies", "optionalDependencies"];
const ENDED: [&str; 5] = [
    "end-of-life",
    "end-of-support",
    "removed",
    "retired",
    "deprecated",
];

/// ```typescript
/// invalid(message: string): never
/// ```
pub fn invalid(message: &str) -> PortError {
    PortError::offing("invalid-argument", message)
}

fn regular_file_local(root: &str, name: &str) -> RegularFile {
    let path = Path::new(root).join(name);
    match std::fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_file() => match std::fs::read_to_string(&path) {
            Ok(text) => RegularFile::Text(text),
            Err(error) => {
                RegularFile::Reason(node_fs_error(&error, "open", &path.to_string_lossy()).message)
            }
        },
        _ => RegularFile::Reason(format!("{name} is missing or a symlink.")),
    }
}

fn lockfile_name_local(root: &str) -> Option<String> {
    let names = [
        "npm-shrinkwrap.json",
        "bun.lock",
        "bun.lockb",
        "package-lock.json",
        "yarn.lock",
        "pnpm-lock.yaml",
    ];
    let found: Vec<&str> = names
        .into_iter()
        .filter(|name| Path::new(root).join(name).symlink_metadata().is_ok())
        .collect();
    if found.len() == 1
        && matches!(
            found[0],
            "package-lock.json" | "yarn.lock" | "pnpm-lock.yaml"
        )
    {
        Some(found[0].to_owned())
    } else {
        None
    }
}

fn set_override(map: &mut Map<String, Value>, section: &[&str], name: &str, version: &str) {
    let Some((head, tail)) = section.split_first() else {
        map.insert(name.to_owned(), Value::String(version.to_owned()));
        return;
    };
    let entry = map
        .entry((*head).to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    if !entry.is_object() {
        *entry = Value::Object(Map::new());
    }
    if let Some(nested) = entry.as_object_mut() {
        set_override(nested, tail, name, version);
    }
}

fn with_override_local(manifest: &str, section: &[&str], name: &str, version: &str) -> String {
    let parsed = strip_jsonc(manifest)
        .ok()
        .and_then(|stripped| js_json_parse(&stripped).ok())
        .unwrap_or_else(|| Value::Object(Map::new()));
    let mut root = parsed.as_object().cloned().unwrap_or_default();
    set_override(&mut root, section, name, version);
    serde_json::to_string_pretty(&Value::Object(root)).unwrap_or_else(|_| manifest.to_owned())
}

fn published_local(repository: &str, tag: &str) -> bool {
    velella_ebb::image_variants::base_image_of(&format!("pkg:docker/{repository}"), tag)
        .get("status")
        .and_then(Value::as_str)
        == Some("known")
}

impl UpgradeSeams {
    /// Local defaults for non-deferred helpers; Drift and Fix seams report deferred errors.
    pub fn minimal() -> Self {
        Self {
            drift: Vec::new(),
            is_upgrade_runtime: Box::new(|runtime| matches!(runtime, "node" | "python" | "go")),
            move_runtime_pins: Box::new(|_, _, _, _| {
                Err(PortError::plain(
                    "deferred: src/fix/runtime-upgrade.ts moveRuntimePins is not wired yet",
                ))
            }),
            analyze_drift: Box::new(|_, _| {
                Err(PortError::plain(
                    "deferred: src/drift/index.ts analyzeDrift is not wired yet",
                ))
            }),
            regular_file: Box::new(regular_file_local),
            with_override: Box::new(with_override_local),
            lockfile_name: Box::new(lockfile_name_local),
            run: Box::new(|_, _, _| {
                Err("deferred: src/fix/transitive.ts runPackageManager is not wired yet".into())
            }),
            published: Box::new(published_local),
            keep_variant: Box::new(|_, _, _| {
                Err(PortError::plain(
                    "deferred: src/fix/dockerfile.ts keepVariant is not wired yet",
                ))
            }),
            check_dependency: Box::new(crate::port::check_dependency::check_dependency),
        }
    }
}

fn move_lts_runtime(
    root: &str,
    collector: &UpgradeDriftCollector,
    release: &str,
    seams: &UpgradeSeams,
) -> PortResult<Planned> {
    if !DOTTED.is_match(release) {
        return Err(invalid(&format!(
            "Give {} a release such as 24, 3.13 or 1.25.",
            collector.runtime
        )));
    }
    let pins = (collector.collect)(root)?;
    let mut refusals = Vec::new();
    let changes = (seams.move_runtime_pins)(root, &pins, release, &mut |pin, reason| {
        refusals.push(format!(
            "{}:{} ({} {}) was not rewritten: {reason}",
            pin.get("path").and_then(Value::as_str).unwrap_or_default(),
            pin.get("line")
                .and_then(Value::as_f64)
                .map(js_number)
                .unwrap_or_default(),
            pin.get("source")
                .and_then(Value::as_str)
                .unwrap_or_default(),
            pin.get("raw").and_then(Value::as_str).unwrap_or_default(),
        ));
    })?;
    Ok(Planned {
        purl: format!("pkg:generic/{}", collector.runtime),
        changes,
        refusals,
        warnings: Vec::new(),
    })
}

fn semver_coerce(value: Option<&str>) -> (u64, u64, u64) {
    let Some(value) = value else { return (0, 0, 0) };
    let Some(captures) = SEMVER_COERCE.captures(value) else {
        return (0, 0, 0);
    };
    let number = |index: usize| -> u64 {
        captures
            .get(index)
            .and_then(|capture| capture.as_str().parse::<u64>().ok())
            .unwrap_or(0)
    };
    (number(1), number(2), number(3))
}

fn semver_gt(left: Option<&str>, right: &str) -> bool {
    semver_coerce(left) > semver_coerce(Some(right))
}

fn align_runtime(
    root: &str,
    collector: &UpgradeDriftCollector,
    release: &str,
    seams: &UpgradeSeams,
) -> PortResult<Planned> {
    let report = (seams.analyze_drift)(root, &collector.runtime)?;
    let runtimes = report
        .get("runtimes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let pins: Vec<Value> = runtimes
        .iter()
        .filter(|runtime| {
            runtime.get("runtime").and_then(Value::as_str) == Some(collector.runtime.as_str())
        })
        .flat_map(|runtime| {
            runtime
                .get("pins")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        })
        .collect();
    let mut files: indexmap::IndexMap<String, AlignFile> = indexmap::IndexMap::new();
    let mut refused_values: Vec<Value> = Vec::new();
    for pin in &pins {
        if pin.get("release").and_then(Value::as_str) == Some(release) {
            continue;
        }
        let Some(align) = collector.align.as_deref() else {
            refused_values.push(pin.clone());
            continue;
        };
        let path = pin
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if !files.contains_key(&path) {
            let Some(file) = read_align_file(root, &path) else {
                refused_values.push(pin.clone());
                continue;
            };
            files.insert(path.clone(), file);
        }
        let line_number = pin.get("line").and_then(Value::as_f64).unwrap_or(0.0);
        let index = line_number - 1.0;
        let line_text = files.get(&path).and_then(|file| {
            (index >= 0.0 && (index as usize) < file.lines.len())
                .then(|| file.lines[index as usize].clone())
        });
        let replacement = line_text
            .as_deref()
            .and_then(|line_text| align(pin, line_text, release));
        match (line_text, replacement) {
            (Some(line_text), Some(replacement)) if replacement != line_text => {
                if let Some(file) = files.get_mut(&path)
                    && index >= 0.0
                    && (index as usize) < file.lines.len()
                {
                    file.lines[index as usize] = replacement;
                }
            }
            _ => refused_values.push(pin.clone()),
        }
    }
    let mut changes = Vec::new();
    for (path, file) in &files {
        let before = match std::fs::read_to_string(js_resolve(&[root, path])) {
            Ok(text) => text,
            Err(_) => continue,
        };
        let mut after = file.lines.join("\n");
        if before.ends_with('\n') {
            after.push('\n');
        }
        if after != before {
            changes.push(FileChange {
                path: path.clone(),
                before,
                after,
            });
        }
    }
    let refusals = refused_values
        .iter()
        .filter(|pin| {
            pin.get("kind").and_then(Value::as_str) == Some("pin")
                || semver_gt(pin.get("release").and_then(Value::as_str), release)
        })
        .map(|pin| {
            format!(
                "{}:{} ({} {}) was not rewritten; change it by hand.",
                pin.get("path").and_then(Value::as_str).unwrap_or_default(),
                pin.get("line")
                    .and_then(Value::as_f64)
                    .map(js_number)
                    .unwrap_or_default(),
                pin.get("source")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
                pin.get("raw").and_then(Value::as_str).unwrap_or_default(),
            )
        })
        .collect();
    Ok(Planned {
        purl: format!("pkg:generic/{}", collector.runtime),
        changes,
        refusals,
        warnings: Vec::new(),
    })
}

fn plan_runtime(
    root: &str,
    runtime: &str,
    version: &str,
    seams: &UpgradeSeams,
) -> PortResult<Option<Planned>> {
    let Some(collector) = seams
        .drift
        .iter()
        .find(|collector| collector.runtime == runtime)
    else {
        return Ok(None);
    };
    let release = version
        .strip_prefix('v')
        .or_else(|| version.strip_prefix('V'))
        .unwrap_or(version);
    let move_runtime =
        if (seams.is_upgrade_runtime)(if runtime == "nodejs" { "node" } else { runtime }) {
            move_lts_runtime(root, collector, release, seams)?
        } else {
            align_runtime(root, collector, release, seams)?
        };
    Ok(Some(move_runtime))
}

fn read_manifest(root: &str, seams: &UpgradeSeams) -> Option<String> {
    match (seams.regular_file)(root, "package.json") {
        RegularFile::Text(text) => Some(text),
        RegularFile::Reason(_) => None,
    }
}

fn parse_manifest(manifest: &str) -> Map<String, Value> {
    let stripped = strip_jsonc(manifest).unwrap_or_else(|_| manifest.to_owned());
    js_json_parse(&stripped)
        .ok()
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default()
}

#[derive(Clone, Debug)]
struct DeclaredRange {
    section: String,
    range: String,
}

fn declared_sections(manifest: &str, name: &str) -> Vec<DeclaredRange> {
    let parsed = parse_manifest(manifest);
    let mut declared = Vec::new();
    for section in DEPENDENCY_SECTIONS {
        let Some(range) = parsed
            .get(section)
            .and_then(Value::as_object)
            .and_then(|object| object.get(name))
            .and_then(Value::as_str)
        else {
            continue;
        };
        declared.push(DeclaredRange {
            section: section.to_owned(),
            range: range.to_owned(),
        });
    }
    declared
}

fn rewrite_ranges(
    manifest: &str,
    name: &str,
    target: &str,
    declared: &[DeclaredRange],
    seams: &UpgradeSeams,
) -> PortResult<(String, String)> {
    let mut after = manifest.to_owned();
    let mut exact = manifest.to_owned();
    for item in declared {
        let compact = item.range.replace(' ', "");
        let Some(captures) = SIMPLE_RANGE.captures(&compact) else {
            return Err(invalid(&format!(
                "package.json declares {name} as \"{}\", which is not a simple version range.",
                item.range
            )));
        };
        let operator = captures
            .get(1)
            .map(|capture| capture.as_str())
            .unwrap_or("");
        after = (seams.with_override)(
            &after,
            &[item.section.as_str()],
            name,
            &format!("{operator}{target}"),
        );
        exact = (seams.with_override)(&exact, &[item.section.as_str()], name, target);
    }
    Ok((after, exact))
}

struct LockRefresh {
    change: Option<FileChange>,
    locked: Vec<String>,
}

fn lock_manager_args(lock_name: &str) -> Option<(&'static str, Vec<String>)> {
    Some(match lock_name {
        "package-lock.json" => (
            "npm",
            [
                "install",
                "--package-lock-only",
                "--ignore-scripts",
                "--no-audit",
                "--no-fund",
            ]
            .iter()
            .map(|arg| (*arg).to_owned())
            .collect(),
        ),
        "yarn.lock" => (
            "yarn",
            [
                "install",
                "--ignore-scripts",
                "--ignore-engines",
                "--non-interactive",
            ]
            .iter()
            .map(|arg| (*arg).to_owned())
            .collect(),
        ),
        "pnpm-lock.yaml" => (
            "pnpm",
            [
                "install",
                "--lockfile-only",
                "--ignore-scripts",
                "--ignore-pnpmfile",
                "--no-frozen-lockfile",
            ]
            .iter()
            .map(|arg| (*arg).to_owned())
            .collect(),
        ),
        _ => return None,
    })
}

fn private_temp_dir(prefix: &str) -> std::io::Result<std::path::PathBuf> {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    loop {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_usize(NEXT.fetch_add(1, Ordering::Relaxed));
        hasher.write_u32(std::process::id());
        let path = std::env::temp_dir().join(format!("{prefix}-{:016x}", hasher.finish()));
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
}

struct TempDir {
    path: std::path::PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let path = private_temp_dir(&format!("offing-{label}")).expect("temp dir");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn refresh_lock(
    root: &str,
    name: &str,
    exact: &str,
    manifest: &str,
    seams: &UpgradeSeams,
) -> PortResult<LockRefresh> {
    let Some(lock_name) = (seams.lockfile_name)(root) else {
        for other in [
            "package-lock.json",
            "yarn.lock",
            "pnpm-lock.yaml",
            "npm-shrinkwrap.json",
            "bun.lock",
            "bun.lockb",
        ] {
            if Path::new(root).join(other).symlink_metadata().is_ok() {
                return Err(invalid(
                    "The repository needs exactly one of package-lock.json, yarn.lock or pnpm-lock.yaml.",
                ));
            }
        }
        return Ok(LockRefresh {
            change: None,
            locked: Vec::new(),
        });
    };
    let lock_text = match (seams.regular_file)(root, &lock_name) {
        RegularFile::Text(text) => text,
        RegularFile::Reason(reason) => return Err(invalid(&reason)),
    };
    let cwd = TempDir::new("upgrade");
    let result = (|| -> Result<LockRefresh, String> {
        std::fs::write(cwd.path.join(&lock_name), &lock_text).map_err(|error| error.to_string())?;
        let Some((command, args)) = lock_manager_args(&lock_name) else {
            return Err(format!("unsupported lockfile {lock_name}"));
        };
        for next in [exact, manifest] {
            let stripped = strip_jsonc(next).unwrap_or_else(|_| next.to_owned());
            let mut value = js_json_parse(&stripped).unwrap_or_else(|_| Value::Object(Map::new()));
            if let Some(object) = value.as_object_mut() {
                object.remove("packageManager");
            }
            let copy = serde_json::to_string_pretty(&value).map_err(|error| error.to_string())?;
            std::fs::write(cwd.path.join("package.json"), format!("{copy}\n"))
                .map_err(|error| error.to_string())?;
            (seams.run)(command, &args, &cwd.path.to_string_lossy())?;
        }
        let after = std::fs::read_to_string(cwd.path.join(&lock_name))
            .map_err(|error| error.to_string())?;
        let data = collect_lock_data(&cwd.path.to_string_lossy()).map_err(|error| error.message)?;
        let locked = data
            .versions
            .get(name)
            .map(|versions| versions.iter().cloned().collect())
            .unwrap_or_default();
        Ok(LockRefresh {
            change: Some(FileChange {
                path: lock_name.clone(),
                before: lock_text.clone(),
                after,
            }),
            locked,
        })
    })();
    let refresh = result.map_err(|detail| {
        let lines: Vec<&str> = detail.lines().collect();
        let tail = lines[lines.len().saturating_sub(3)..].join(" ");
        invalid(&format!(
            "The lockfile could not be refreshed, so nothing was changed: {tail}"
        ))
    })?;
    Ok(refresh)
}

fn semver_valid(version: &str) -> Option<String> {
    let captures = SEMVER_VALID.captures(version)?;
    let number = |index: usize| {
        captures
            .get(index)
            .map(|capture| capture.as_str())
            .unwrap_or("0")
    };
    for index in 1..=3 {
        let part = number(index);
        if part.len() > 1 && part.starts_with('0') {
            return None;
        }
    }
    let mut normalized = format!("{}.{}.{}", number(1), number(2), number(3));
    if let Some(pre) = captures.get(4) {
        for identifier in pre.as_str().split('.') {
            if identifier.len() > 1
                && identifier.starts_with('0')
                && identifier
                    .chars()
                    .all(|character| character.is_ascii_digit())
            {
                return None;
            }
        }
        normalized.push('-');
        normalized.push_str(pre.as_str());
    }
    Some(normalized)
}

fn plan_package(
    root: &str,
    name: &str,
    version: &str,
    seams: &UpgradeSeams,
) -> PortResult<Option<Planned>> {
    let manifest = read_manifest(root, seams);
    let declared = manifest
        .as_deref()
        .map(|manifest| declared_sections(manifest, name))
        .unwrap_or_default();
    let Some(manifest) = manifest else {
        return Ok(None);
    };
    if declared.is_empty() {
        return Ok(None);
    }
    let Some(target) = semver_valid(version) else {
        return Err(invalid(&format!(
            "Give {name} a full version such as 5.0.0."
        )));
    };
    let parsed = parse_manifest(&manifest);
    if parsed.contains_key("workspaces")
        || Path::new(root)
            .join("pnpm-workspace.yaml")
            .symlink_metadata()
            .is_ok()
    {
        return Err(invalid("Package upgrades do not support workspaces yet."));
    }
    let (after, exact) = rewrite_ranges(&manifest, name, &target, &declared, seams)?;
    let purl_name = match name.strip_prefix('@') {
        Some(rest) => format!("%40{rest}"),
        None => name.to_owned(),
    };
    let purl = format!("pkg:npm/{purl_name}");
    if after == manifest {
        return Ok(Some(Planned {
            purl,
            changes: Vec::new(),
            refusals: Vec::new(),
            warnings: Vec::new(),
        }));
    }
    let refresh = refresh_lock(root, name, &exact, &after, seams)?;
    let mut changes = vec![FileChange {
        path: "package.json".into(),
        before: manifest,
        after,
    }];
    if let Some(change) = &refresh.change
        && change.after != change.before
    {
        changes.push(change.clone());
    }
    let refusals = match &refresh.change {
        Some(change) if !refresh.locked.contains(&target) => vec![format!(
            "{} resolves {name} to {}, not {target}; check it by hand.",
            change.path,
            if refresh.locked.is_empty() {
                "nothing".to_owned()
            } else {
                refresh.locked.join(", ")
            }
        )],
        _ => Vec::new(),
    };
    Ok(Some(Planned {
        purl,
        changes,
        refusals,
        warnings: Vec::new(),
    }))
}

fn same_image(value: &str, name: &str) -> bool {
    let Some(reference) = parse_image_reference(value).ok().flatten() else {
        return false;
    };
    let registry = reference
        .get("registry")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let repository = reference
        .get("repository")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let full = format!("{registry}/{repository}");
    full == name || repository == name || repository.strip_prefix("library/") == Some(name)
}

fn variant_tag(
    reference: &Value,
    version: &str,
    variant: &str,
    seams: &UpgradeSeams,
) -> PortResult<KeepVariant> {
    let registry = reference
        .get("registry")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let repository = reference
        .get("repository")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let tag = format!("{version}{variant}");
    if registry != "docker.io"
        || variant.is_empty()
        || !(seams.published)(repository, version)
        || (seams.published)(repository, &tag)
    {
        return Ok(KeepVariant::Tag { tag, change: None });
    }
    (seams.keep_variant)(repository, version, variant)
}

fn retag(
    line: &str,
    pattern: &Regex,
    name: &str,
    version: &str,
    seams: &UpgradeSeams,
) -> PortResult<Option<RetagResult>> {
    let Some(captures) = pattern.captures(line) else {
        return Ok(None);
    };
    let prefix = captures
        .get(1)
        .map(|capture| capture.as_str())
        .unwrap_or("");
    let value = captures
        .get(2)
        .map(|capture| capture.as_str())
        .unwrap_or("");
    let suffix = captures
        .get(3)
        .map(|capture| capture.as_str())
        .unwrap_or("");
    if !same_image(value, name) {
        return Ok(None);
    }
    let Some(reference) = parse_image_reference(value).ok().flatten() else {
        return Ok(None);
    };
    let tag = reference.get("tag").and_then(Value::as_str);
    let variant = tag.and_then(|tag| RELEASE_TAG.captures(tag));
    let has_digest = reference.get("digest").is_some();
    let Some((tag, variant)) = tag.zip(variant) else {
        return Ok(Some(RetagResult::Reason(format!(
            "names {name} without a plain version tag; change it by hand."
        ))));
    };
    if has_digest {
        return Ok(Some(RetagResult::Reason(format!(
            "names {name} without a plain version tag; change it by hand."
        ))));
    }
    let suffix_variant = variant.get(1).map(|capture| capture.as_str()).unwrap_or("");
    let next = if version.contains('-') {
        KeepVariant::Tag {
            tag: version.to_owned(),
            change: None,
        }
    } else {
        variant_tag(&reference, version, suffix_variant, seams)?
    };
    match next {
        KeepVariant::Reason(reason) => Ok(Some(RetagResult::Reason(format!(
            "was not rewritten: {reason}"
        )))),
        KeepVariant::Tag {
            tag: next_tag,
            change,
        } => {
            let head = &value[..value.len().saturating_sub(tag.len())];
            Ok(Some(RetagResult::Tag(RetagTag {
                line: format!("{prefix}{head}{next_tag}{suffix}"),
                change,
            })))
        }
    }
}

enum RetagResult {
    Reason(String),
    Tag(RetagTag),
}

struct RetagTag {
    line: String,
    change: Option<String>,
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn plan_image(
    root: &str,
    name: &str,
    version: &str,
    seams: &UpgradeSeams,
) -> PortResult<Option<Planned>> {
    let output = std::process::Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()
        .map_err(|_| invalid("Image upgrades need a git repository."))?;
    if !output.status.success() {
        return Err(invalid("Image upgrades need a git repository."));
    }
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut paths: Vec<&str> = stdout.split('\0').collect();
    paths.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    let mut changes = Vec::new();
    let mut refusals = Vec::new();
    let mut warnings = Vec::new();
    let mut found = false;
    for path in paths {
        let pattern = if DOCKERFILE.is_match(basename(path)) {
            Some(&*FROM_LINE)
        } else if YAML_WITH_IMAGES.is_match(path) {
            Some(&*IMAGE_LINE)
        } else {
            None
        };
        let Some(pattern) = pattern else {
            continue;
        };
        let full = js_resolve(&[root, path]);
        match std::fs::symlink_metadata(&full) {
            Ok(metadata) if metadata.is_file() => {}
            _ => continue,
        }
        let before = match std::fs::read_to_string(&full) {
            Ok(text) => text,
            Err(_) => continue,
        };
        let mut lines = Vec::new();
        for (index, line) in before.split('\n').enumerate() {
            let clean = line.strip_suffix('\r').unwrap_or(line);
            match retag(clean, pattern, name, version, seams)? {
                None => lines.push(line.to_owned()),
                Some(RetagResult::Reason(reason)) => {
                    found = true;
                    refusals.push(format!("{path}:{} {reason}", index + 1));
                    lines.push(line.to_owned());
                }
                Some(RetagResult::Tag(next)) => {
                    found = true;
                    if let Some(change) = &next.change {
                        warnings.push(format!(
                            "{path}:{} moves the base image from {change}. Build the image before merging.",
                            index + 1
                        ));
                    }
                    let mut text = next.line;
                    if line.ends_with('\r') {
                        text.push('\r');
                    }
                    lines.push(text);
                }
            }
        }
        let after = lines.join("\n");
        if after != before {
            changes.push(FileChange {
                path: path.to_owned(),
                before,
                after,
            });
        }
    }
    if !found {
        return Ok(None);
    }
    let repository = if name.contains('/') {
        name.to_owned()
    } else {
        format!("library/{name}")
    };
    Ok(Some(Planned {
        purl: format!("pkg:docker/{repository}"),
        changes,
        refusals,
        warnings,
    }))
}

fn runtime_alias(name: &str) -> &str {
    match name {
        "node" => "nodejs",
        "golang" => "go",
        other => other,
    }
}

fn plan_target(root: &str, name: &str, version: &str, seams: &UpgradeSeams) -> PortResult<Planned> {
    let captures = TARGET_REGEX.captures(name).expect("target regex");
    let kind = captures
        .get(1)
        .map(|capture| capture.as_str().to_lowercase());
    let bare = captures
        .get(2)
        .map(|capture| capture.as_str())
        .unwrap_or("");
    if kind.is_none() {
        let lowered = bare.to_lowercase();
        let runtime_name = runtime_alias(&lowered);
        if let Some(runtime) = plan_runtime(root, runtime_name, version, seams)? {
            return Ok(runtime);
        }
    }
    let manifest = read_manifest(root, seams);
    let is_package = manifest
        .as_deref()
        .is_some_and(|manifest| !declared_sections(manifest, bare).is_empty());
    let image = if kind.as_deref() == Some("npm") {
        None
    } else {
        plan_image(root, bare, version, seams)?
    };
    if is_package && image.is_some() && kind.is_none() {
        return Err(invalid(&format!(
            "{bare} is both an npm package and an image here. Say npm:{bare} or image:{bare}."
        )));
    }
    let planned = match image {
        Some(image) => Some(image),
        None => plan_package(root, bare, version, seams)?,
    };
    planned.ok_or_else(|| {
        invalid(&format!(
            "Nothing here is a runtime, image or direct npm package named {bare}."
        ))
    })
}

fn lifecycle_warnings(
    purl: &str,
    version: &str,
    today: &str,
    seams: &UpgradeSeams,
) -> PortResult<Vec<String>> {
    let normalized = version
        .strip_prefix('v')
        .or_else(|| version.strip_prefix('V'))
        .unwrap_or(version);
    let mut input = Map::new();
    input.insert("purl".into(), Value::String(purl.to_owned()));
    input.insert("version".into(), Value::String(normalized.to_owned()));
    let check = (seams.check_dependency)(&Value::Object(input))?;
    if check.get("status").and_then(Value::as_str) != Some("affected") {
        return Ok(Vec::new());
    }
    let warnings = check
        .get("findings")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|finding| {
            let event = finding
                .get("event")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let deadline = finding.get("deadline").and_then(Value::as_str);
            ENDED.contains(&event) || deadline.is_some_and(|deadline| deadline <= today)
        })
        .filter_map(|finding| {
            finding
                .get("title")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .collect();
    Ok(warnings)
}

fn target_release_date(
    root: &str,
    name: &str,
    version: &str,
    today: &str,
    seams: &UpgradeSeams,
) -> PortResult<Option<String>> {
    let captures = TARGET_REGEX.captures(name).expect("target regex");
    let kind = captures
        .get(1)
        .map(|capture| capture.as_str().to_lowercase());
    let bare = captures
        .get(2)
        .map(|capture| capture.as_str())
        .unwrap_or("");
    let lowered = bare.to_lowercase();
    let runtime = runtime_alias(&lowered);
    if kind.is_none()
        && seams
            .drift
            .iter()
            .any(|collector| collector.runtime == runtime)
    {
        return line_release_date(runtime, version, today).map_err(|error| PortError {
            name: error.name,
            message: error.message,
            code: error.code,
        });
    }
    let manifest = read_manifest(root, seams);
    if kind.as_deref() == Some("image")
        || manifest
            .as_deref()
            .is_none_or(|manifest| declared_sections(manifest, bare).is_empty())
    {
        return Ok(None);
    }
    let purl_name = match bare.strip_prefix('@') {
        Some(rest) => format!("%40{rest}"),
        None => bare.to_owned(),
    };
    let purl = format!("pkg:npm/{purl_name}");
    let normalized = version
        .strip_prefix('v')
        .or_else(|| version.strip_prefix('V'))
        .unwrap_or(version);
    let release =
        velella_ebb::release_metadata::release_metadata(&purl, normalized, Some(today))
            .map_err(|error| PortError::named("EbbError", error.code.as_str(), error.message))?;
    if release.get("status").and_then(Value::as_str) != Some("known") {
        return Ok(None);
    }
    Ok(release
        .get("releasedAt")
        .and_then(Value::as_str)
        .map(str::to_owned))
}

/// ```typescript
/// planUpgrade(root: string, name: string, version: string, run = runPackageManager, today = ...): Promise<UpgradePlan>
/// ```
pub fn plan_upgrade_with(
    root: &str,
    name: &str,
    version: &str,
    today: &str,
    seams: &UpgradeSeams,
) -> PortResult<UpgradePlan> {
    if !UPGRADE_NAME.is_match(name) || name.contains("..") {
        return Err(invalid("That is not a runtime, image or package name."));
    }
    if !UPGRADE_VERSION.is_match(version) {
        return Err(invalid("That is not a version such as 22, 3.13 or 5.0.0."));
    }
    let days = cooldown_days(root).map_err(|error| PortError {
        name: error.name,
        message: error.message,
        code: error.code,
    })?;
    let released = if days == 0.0 {
        None
    } else {
        target_release_date(root, name, version, today, seams)?
    };
    let held = cooldown_reason(
        &format!("{name} {version}"),
        released.as_deref(),
        today,
        days,
    )
    .map_err(|error| PortError {
        name: error.name,
        message: error.message,
        code: error.code,
    })?;
    if let Some(held) = held {
        return Ok(UpgradePlan {
            name: name.to_owned(),
            version: version.to_owned(),
            changes: Vec::new(),
            refusals: vec![held],
            warnings: Vec::new(),
            note: None,
        });
    }
    let planned = plan_target(root, name, version, seams)?;
    let mut warnings = planned.warnings;
    warnings.extend(lifecycle_warnings(&planned.purl, version, today, seams)?);
    let mut changes = planned.changes;
    changes.sort_by(|left, right| crate::port::collation::locale_compare(&left.path, &right.path));
    let why = format!(
        "{name} {version} was released on {}, so it passes the {}-day cooldown.",
        released.as_deref().unwrap_or("undefined"),
        js_number(days)
    );
    Ok(UpgradePlan {
        name: name.to_owned(),
        version: version.to_owned(),
        changes,
        refusals: planned.refusals,
        warnings,
        note: if days == 0.0 { None } else { Some(why) },
    })
}

/// Compatibility entry point used by tests that only need the planned changes.
pub fn plan_upgrade(
    root: &str,
    name: &str,
    version: &str,
    seams: &UpgradeSeams,
    today: &str,
) -> PortResult<UpgradePlan> {
    plan_upgrade_with(root, name, version, today, seams)
}
