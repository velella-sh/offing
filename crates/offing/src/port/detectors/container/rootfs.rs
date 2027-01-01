//! Port of `src/detectors/container/rootfs.ts`.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use flate2::read::GzDecoder;
use indexmap::IndexMap;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::port::collation::locale_compare;
use crate::port::detectors::container::package_database::{
    InstalledPackage, PACKAGE_DATABASES, PackageSource, RootfsPackageDatabase,
    read_package_database,
};
use crate::port::detectors::java::jdk_version::parse_jdk_version;
use crate::port::required::js_trim;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedOsRelease {
    pub id: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pretty_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RootfsOsRelease {
    pub entry: String,
    pub path: String,
    pub line: usize,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pretty_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RootfsRuntimeEvidence {
    pub runtime: String,
    pub version: String,
    pub entry: String,
    pub path: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RootfsSnapshot {
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os_release: Option<RootfsOsRelease>,
    pub runtimes: Vec<RootfsRuntimeEvidence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub packages: Option<RootfsPackageDatabase>,
}

const OS_RELEASE_PATHS: [&str; 2] = ["etc/os-release", "usr/lib/os-release"];
static ARCHIVE_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\.(?:tar|tar\.gz|tgz)$").unwrap());
const MAXIMUM_ARCHIVES: usize = 4;
const MAXIMUM_ARCHIVE_BYTES: u64 = 512 * 1024 * 1024;
const MAXIMUM_TEXT_BYTES: usize = 256 * 1024;
const MAXIMUM_DATABASE_BYTES: usize = 32 * 1024 * 1024;
const MAXIMUM_MEMBERS: usize = 200_000;
const BLOCK: usize = 512;

trait RootfsSource {
    fn label(&self) -> &str;
    fn path(&self, entry: &str) -> String;
    fn read(&self, entry: &str) -> Option<String>;
    fn bytes(&self, entry: &str) -> Option<Vec<u8>>;
    fn list(&self, directory: &str) -> Option<Vec<String>>;
}

fn inside_root(root: &Path, target: &Path) -> bool {
    match target.strip_prefix(root) {
        Ok(rest) => rest
            .components()
            .all(|component| !matches!(component, std::path::Component::ParentDir)),
        Err(_) => false,
    }
}

fn read_contained(root: &Path, entry: &str, limit: usize) -> Option<Vec<u8>> {
    let mut target = root.to_path_buf();
    for part in entry.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        target.push(part);
    }
    let real = std::fs::canonicalize(&target).ok()?;
    if !inside_root(root, &real) {
        return None;
    }
    let stats = std::fs::metadata(&real).ok()?;
    if !stats.is_file() || stats.len() > limit as u64 {
        return None;
    }
    std::fs::read(real).ok()
}

struct DirectorySource {
    root: PathBuf,
}

impl RootfsSource for DirectorySource {
    fn label(&self) -> &str {
        ""
    }
    fn path(&self, entry: &str) -> String {
        entry.to_owned()
    }
    fn read(&self, entry: &str) -> Option<String> {
        read_contained(&self.root, entry, MAXIMUM_TEXT_BYTES)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
    }
    fn bytes(&self, entry: &str) -> Option<Vec<u8>> {
        read_contained(&self.root, entry, MAXIMUM_DATABASE_BYTES)
    }
    fn list(&self, directory: &str) -> Option<Vec<String>> {
        let mut target = self.root.clone();
        for part in directory.split('/') {
            if part.is_empty() || part == "." {
                continue;
            }
            target.push(part);
        }
        let real = std::fs::canonicalize(target).ok()?;
        if !inside_root(&self.root, &real) {
            return None;
        }
        let entries = std::fs::read_dir(real).ok()?;
        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort_by(|left, right| locale_compare(left, right));
        Some(names)
    }
}

#[derive(Clone, Debug)]
enum ArchiveKind {
    File,
    Directory,
    Symlink,
    Other,
}

#[derive(Clone, Debug)]
struct ArchiveEntry {
    kind: ArchiveKind,
    data: Option<Vec<u8>>,
    cut: bool,
}

struct ArchiveSource {
    label: String,
    entries: IndexMap<String, ArchiveEntry>,
}

impl RootfsSource for ArchiveSource {
    fn label(&self) -> &str {
        &self.label
    }
    fn path(&self, entry: &str) -> String {
        format!("{}!{entry}", self.label)
    }
    fn read(&self, entry: &str) -> Option<String> {
        let data = self.entries.get(entry)?.data.as_ref()?;
        let slice = &data[..data.len().min(MAXIMUM_TEXT_BYTES)];
        Some(String::from_utf8_lossy(slice).into_owned())
    }
    fn bytes(&self, entry: &str) -> Option<Vec<u8>> {
        let entry = self.entries.get(entry)?;
        if entry.cut {
            return None;
        }
        entry.data.clone()
    }
    fn list(&self, directory: &str) -> Option<Vec<String>> {
        let cleaned = directory.trim_end_matches('/');
        let prefix = if cleaned.is_empty() {
            String::new()
        } else {
            format!("{cleaned}/")
        };
        let mut names = HashSet::new();
        for name in self.entries.keys() {
            let Some(rest) = name.strip_prefix(&prefix) else {
                continue;
            };
            if let Some(first) = rest.split('/').next()
                && !first.is_empty()
            {
                names.insert(first.to_owned());
            }
        }
        let mut list: Vec<String> = names.into_iter().collect();
        list.sort_by(|left, right| locale_compare(left, right));
        Some(list)
    }
}

/// Read a root filesystem from an unpacked directory or from a local tar archive.
pub fn read_rootfs(source: &str) -> Option<RootfsSnapshot> {
    let stats = std::fs::symlink_metadata(source).ok()?;
    if stats.is_dir() {
        let root = std::fs::canonicalize(source).ok()?;
        return snapshot(&DirectorySource { root });
    }
    if !stats.is_file() || stats.len() > MAXIMUM_ARCHIVE_BYTES {
        return None;
    }
    let entries = read_archive(Path::new(source))?;
    let label = Path::new(source)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    snapshot(&ArchiveSource {
        label,
        entries: normalize_archive_entries(entries),
    })
}

/// The root filesystems a scan root carries.
pub fn find_rootfs_snapshots(root: &str) -> Vec<RootfsSnapshot> {
    if let Some(directory) = read_rootfs(root) {
        return vec![directory];
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut archives: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| ARCHIVE_NAME.is_match(name))
        .collect();
    archives.sort_by(|left, right| locale_compare(left, right));
    archives.truncate(MAXIMUM_ARCHIVES);
    let mut snapshots = Vec::new();
    for name in archives {
        if let Some(parsed) = read_rootfs(&Path::new(root).join(name).to_string_lossy()) {
            snapshots.push(parsed);
        }
    }
    snapshots
}

struct PackageSourceAdapter<'a>(&'a dyn RootfsSource);

impl PackageSource for PackageSourceAdapter<'_> {
    fn path(&self, entry: &str) -> String {
        self.0.path(entry)
    }
    fn bytes(&self, entry: &str) -> Option<Vec<u8>> {
        self.0.bytes(entry)
    }
    fn list(&self, directory: &str) -> Option<Vec<String>> {
        self.0.list(directory)
    }
}

fn snapshot(source: &dyn RootfsSource) -> Option<RootfsSnapshot> {
    let mut os_release = None;
    let mut found = false;
    for entry in OS_RELEASE_PATHS {
        let Some(contents) = source.read(entry) else {
            continue;
        };
        found = true;
        if let Some(parsed) = parse_os_release(&contents) {
            os_release = Some(RootfsOsRelease {
                entry: entry.to_owned(),
                path: source.path(entry),
                line: parsed.line,
                id: parsed.id,
                version_id: parsed.version_id,
                codename: parsed.codename,
                pretty_name: parsed.pretty_name,
            });
            break;
        }
    }
    if !found {
        return None;
    }
    let packages = read_package_database(&PackageSourceAdapter(source))
        .ok()
        .flatten();
    Some(RootfsSnapshot {
        label: source.label().to_owned(),
        os_release,
        runtimes: runtime_evidence(source),
        packages,
    })
}

static OS_RELEASE_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:export\s+)?([A-Z][A-Z0-9_]*)\s*=\s*(.*?)\s*$").unwrap());

fn os_release_line(raw: &str) -> Option<(String, String)> {
    let captures = OS_RELEASE_LINE.captures(raw)?;
    let key = captures.get(1)?.as_str().to_owned();
    let mut value = captures.get(2)?.as_str().to_owned();
    let quote = value.chars().next();
    if matches!(quote, Some('"') | Some('\'')) {
        let q = quote.unwrap();
        if value.ends_with(q) && value.len() >= 2 {
            value = value[1..value.len() - 1].to_owned();
        }
    }
    Some((key, value))
}

/// Parse the `ID`, `VERSION_ID`, `VERSION_CODENAME`, and `PRETTY_NAME` keys.
pub fn parse_os_release(contents: &str) -> Option<ParsedOsRelease> {
    if contents.len() > MAXIMUM_TEXT_BYTES {
        return None;
    }
    let mut values: HashMap<String, (String, usize)> = HashMap::new();
    for (index, raw) in contents.split('\n').enumerate() {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some((key, value)) = os_release_line(raw)
            && !values.contains_key(&key)
        {
            values.insert(key, (value, index + 1));
        }
    }
    let id = values.get("ID")?;
    if id.0.is_empty() {
        return None;
    }
    let version = values.get("VERSION_ID");
    let codename = values.get("VERSION_CODENAME");
    let pretty = values.get("PRETTY_NAME");
    Some(ParsedOsRelease {
        id: id.0.to_lowercase(),
        line: version
            .map(|value| value.1)
            .or_else(|| codename.map(|value| value.1))
            .unwrap_or(id.1),
        version_id: version.map(|value| value.0.clone()),
        codename: codename.map(|value| value.0.clone()),
        pretty_name: pretty.map(|value| value.0.clone()),
    })
}

fn line_of(contents: &str, offset: usize) -> usize {
    contents[..offset.min(contents.len())].matches('\n').count() + 1
}

static NODE_MAJOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^#define\s+NODE_MAJOR_VERSION\s+(\d+)\s*$").unwrap());
static NODE_MINOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^#define\s+NODE_MINOR_VERSION\s+(\d+)\s*$").unwrap());
static NODE_PATCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^#define\s+NODE_PATCH_VERSION\s+(\d+)\s*$").unwrap());

/// Read `NODE_MAJOR_VERSION`, `NODE_MINOR_VERSION`, and `NODE_PATCH_VERSION`.
pub fn parse_node_version_header(contents: &str) -> Option<VersionAndLine> {
    if contents.len() > MAXIMUM_TEXT_BYTES {
        return None;
    }
    let major = NODE_MAJOR.captures(contents)?;
    let major_match = major.get(0)?;
    let major_number: u64 = major.get(1)?.as_str().parse().ok()?;
    let minor = NODE_MINOR
        .captures(contents)
        .and_then(|captures| captures.get(1))
        .and_then(|m| m.as_str().parse::<u64>().ok())
        .unwrap_or(0);
    let patch = NODE_PATCH
        .captures(contents)
        .and_then(|captures| captures.get(1))
        .and_then(|m| m.as_str().parse::<u64>().ok())
        .unwrap_or(0);
    Some(VersionAndLine {
        version: format!("{major_number}.{minor}.{patch}"),
        line: line_of(contents, major_match.start()),
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionAndLine {
    pub version: String,
    pub line: usize,
}

static GO_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^go(\d+\.\d+(?:\.\d+)?)").unwrap());
static JAVA_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?m)^JAVA_VERSION\s*=\s*"?([^"\r\n]+)"?\s*$"#).unwrap());

/// Read the `goX.Y.Z` line of a Go `VERSION` file.
pub fn parse_go_version(contents: &str) -> Option<VersionAndLine> {
    if contents.len() > MAXIMUM_TEXT_BYTES {
        return None;
    }
    let matched = GO_VERSION.captures(contents)?;
    let whole = matched.get(0)?;
    Some(VersionAndLine {
        version: matched.get(1)?.as_str().to_owned(),
        line: line_of(contents, whole.start()),
    })
}

/// Read `JAVA_VERSION` from a JDK `release` file.
pub fn parse_java_release(contents: &str) -> Option<VersionAndLine> {
    if contents.len() > MAXIMUM_TEXT_BYTES {
        return None;
    }
    let matched = JAVA_VERSION.captures(contents)?;
    let whole = matched.get(0)?;
    let version = js_trim(matched.get(1)?.as_str()).to_owned();
    parse_jdk_version(&version).ok().flatten()?;
    Some(VersionAndLine {
        version,
        line: line_of(contents, whole.start()),
    })
}

fn python_version(name: &str) -> Option<String> {
    static PATTERN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^python(\d+\.\d+)$").unwrap());
    PATTERN
        .captures(name)
        .and_then(|captures| captures.get(1))
        .map(|m| m.as_str().to_owned())
}

fn ruby_version(name: &str) -> Option<String> {
    static DOTTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+\.\d+\.\d+$").unwrap());
    static PREFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^ruby(\d+\.\d+)$").unwrap());
    if DOTTED.is_match(name) {
        return Some(name.to_owned());
    }
    PREFIX
        .captures(name)
        .and_then(|captures| captures.get(1))
        .map(|m| m.as_str().to_owned())
}

fn major_minor(version: &str) -> String {
    version.split('.').take(2).collect::<Vec<_>>().join(".")
}

fn php_version(name: &str) -> Option<String> {
    static DOTTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^php(\d+\.\d+)$").unwrap());
    static COMPACT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^php(\d)(\d+)$").unwrap());
    if let Some(captures) = DOTTED.captures(name) {
        return captures.get(1).map(|m| m.as_str().to_owned());
    }
    let captures = COMPACT.captures(name)?;
    Some(format!(
        "{}.{}",
        captures.get(1)?.as_str(),
        captures.get(2)?.as_str()
    ))
}

fn dotnet_version(name: &str) -> Option<String> {
    static PATTERN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+\.\d+\.\d+)").unwrap());
    PATTERN
        .captures(name)
        .and_then(|captures| captures.get(1))
        .map(|m| m.as_str().to_owned())
}

fn names(source: &dyn RootfsSource, directory: &str) -> Vec<String> {
    source.list(directory).unwrap_or_default()
}

type EvidenceMap = IndexMap<String, RootfsRuntimeEvidence>;

fn add_evidence(
    evidence: &mut EvidenceMap,
    source: &dyn RootfsSource,
    runtime: &str,
    version: &str,
    entry: &str,
    line: usize,
    identity: &str,
) {
    let key = format!("{runtime}\0{identity}");
    evidence
        .entry(key)
        .or_insert_with(|| RootfsRuntimeEvidence {
            runtime: runtime.to_owned(),
            version: version.to_owned(),
            entry: entry.to_owned(),
            path: source.path(entry),
            line,
        });
}

fn collect_node(source: &dyn RootfsSource, evidence: &mut EvidenceMap) {
    for entry in [
        "usr/local/include/node/node_version.h",
        "usr/include/node/node_version.h",
    ] {
        if let Some(parsed) = parse_node_version_header(&source.read(entry).unwrap_or_default()) {
            add_evidence(
                evidence,
                source,
                "nodejs",
                &parsed.version,
                entry,
                parsed.line,
                &parsed.version,
            );
            return;
        }
    }
}

fn collect_go(source: &dyn RootfsSource, evidence: &mut EvidenceMap) {
    static GO_LIB: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^go-\d+\.\d+(?:\.\d+)?$").unwrap());
    let mut entries = vec!["usr/local/go/VERSION".to_owned()];
    for name in names(source, "usr/lib") {
        if GO_LIB.is_match(&name) {
            entries.push(format!("usr/lib/{name}/VERSION"));
        }
    }
    for entry in entries {
        if let Some(parsed) = parse_go_version(&source.read(&entry).unwrap_or_default()) {
            add_evidence(
                evidence,
                source,
                "golang",
                &parsed.version,
                &entry,
                parsed.line,
                &parsed.version,
            );
        }
    }
}

fn collect_java(source: &dyn RootfsSource, evidence: &mut EvidenceMap) {
    let mut homes: Vec<String> = vec!["opt/java/openjdk".to_owned()];
    for name in names(source, "usr/lib/jvm") {
        homes.push(format!("usr/lib/jvm/{name}"));
    }
    for name in names(source, "opt/java") {
        homes.push(format!("opt/java/{name}"));
    }
    let mut unique = IndexMap::new();
    for home in homes {
        unique.entry(home).or_insert(());
    }
    let mut homes: Vec<String> = unique.into_keys().collect();
    homes.sort_by(|left, right| locale_compare(left, right));
    for home in homes {
        let entry = format!("{home}/release");
        let Some(parsed) = parse_java_release(&source.read(&entry).unwrap_or_default()) else {
            continue;
        };
        let Some(major) = parse_jdk_version(&parsed.version).ok().flatten() else {
            continue;
        };
        let identity = major
            .get("major")
            .and_then(|value| value.as_f64())
            .map(|value| value.to_string())
            .unwrap_or_default();
        add_evidence(
            evidence,
            source,
            "java",
            &parsed.version,
            &entry,
            parsed.line,
            &identity,
        );
    }
}

fn collect_named(
    source: &dyn RootfsSource,
    evidence: &mut EvidenceMap,
    directories: &[&str],
    runtime: &str,
    version_of: fn(&str) -> Option<String>,
    identity_of: fn(&str) -> String,
) {
    for directory in directories {
        for name in names(source, directory) {
            if let Some(version) = version_of(&name) {
                let entry = format!("{directory}/{name}");
                add_evidence(
                    evidence,
                    source,
                    runtime,
                    &version,
                    &entry,
                    1,
                    &identity_of(&version),
                );
            }
        }
    }
}

fn collect_binaries(source: &dyn RootfsSource, evidence: &mut EvidenceMap) {
    for directory in ["usr/bin", "usr/local/bin"] {
        for name in names(source, directory) {
            let entry = format!("{directory}/{name}");
            if let Some(version) = python_version(&name) {
                add_evidence(evidence, source, "python", &version, &entry, 1, &version);
            }
            if let Some(version) = ruby_version(&name) {
                add_evidence(
                    evidence,
                    source,
                    "ruby",
                    &version,
                    &entry,
                    1,
                    &major_minor(&version),
                );
            }
            if let Some(version) = php_version(&name) {
                add_evidence(evidence, source, "php", &version, &entry, 1, &version);
            }
        }
    }
}

fn own_identity(version: &str) -> String {
    version.to_owned()
}

fn runtime_evidence(source: &dyn RootfsSource) -> Vec<RootfsRuntimeEvidence> {
    let mut evidence: EvidenceMap = IndexMap::new();
    collect_node(source, &mut evidence);
    collect_go(source, &mut evidence);
    collect_java(source, &mut evidence);
    collect_named(
        source,
        &mut evidence,
        &["usr/lib", "usr/local/lib"],
        "python",
        python_version,
        own_identity,
    );
    collect_binaries(source, &mut evidence);
    collect_named(
        source,
        &mut evidence,
        &["usr/lib/ruby", "usr/local/lib/ruby"],
        "ruby",
        ruby_version,
        major_minor,
    );
    collect_named(
        source,
        &mut evidence,
        &[
            "usr/share/dotnet/shared/Microsoft.NETCore.App",
            "usr/lib/dotnet/shared/Microsoft.NETCore.App",
        ],
        "dotnet",
        dotnet_version,
        major_minor,
    );
    let mut list: Vec<RootfsRuntimeEvidence> = evidence.into_values().collect();
    list.sort_by(|left, right| {
        locale_compare(&left.runtime, &right.runtime)
            .then_with(|| locale_compare(&left.path, &right.path))
    });
    list
}

fn field(block: &[u8], start: usize, length: usize) -> String {
    let slice = block
        .get(start..start.saturating_add(length).min(block.len()))
        .unwrap_or(&[]);
    let end = slice
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(slice.len());
    String::from_utf8_lossy(&slice[..end]).into_owned()
}

fn octal(block: &[u8], start: usize, length: usize) -> u64 {
    let text = field(block, start, length);
    let text = text.trim();
    if text.is_empty() {
        return 0;
    }
    let mut value = 0u64;
    for ch in text.chars() {
        if let Some(digit) = ch.to_digit(8) {
            value = value.saturating_mul(8).saturating_add(u64::from(digit));
        } else {
            break;
        }
    }
    value
}

fn entry_name(block: &[u8]) -> String {
    let name = field(block, 0, 100);
    let prefix = field(block, 345, 155);
    let combined = if prefix.is_empty() {
        name
    } else {
        format!("{prefix}/{name}")
    };
    let mut text = combined.as_str();
    while let Some(rest) = text.strip_prefix("./") {
        text = rest;
    }
    text.trim_end_matches('/').to_owned()
}

fn normalize_archive_entries(
    entries: IndexMap<String, ArchiveEntry>,
) -> IndexMap<String, ArchiveEntry> {
    if entries.contains_key("etc/os-release") || entries.contains_key("usr/lib/os-release") {
        return entries;
    }
    let mut tops: Vec<String> = Vec::new();
    for (name, entry) in &entries {
        if matches!(entry.kind, ArchiveKind::Directory) {
            continue;
        }
        let Some(slash) = name.find('/') else {
            return entries;
        };
        let top = name[..slash].to_owned();
        if !tops.contains(&top) {
            tops.push(top);
        }
    }
    if tops.len() != 1 {
        return entries;
    }
    let prefix = format!("{}/", tops[0]);
    let mut stripped = IndexMap::new();
    for (name, entry) in entries {
        if let Some(rest) = name.strip_prefix(&prefix) {
            stripped.insert(rest.to_owned(), entry);
        }
    }
    stripped
}

struct PendingEntry {
    name: String,
    kind: ArchiveKind,
    size: u64,
    chunks: Vec<u8>,
    bytes: usize,
    limit: usize,
}

fn kept_bytes(name: &str) -> usize {
    if PACKAGE_DATABASES.is_match(name) {
        MAXIMUM_DATABASE_BYTES
    } else {
        MAXIMUM_TEXT_BYTES
    }
}

fn entry_type(flag: u8) -> ArchiveKind {
    match flag {
        b'5' => ArchiveKind::Directory,
        b'1' | b'2' => ArchiveKind::Symlink,
        b'0' | 0 | b'7' => ArchiveKind::File,
        _ => ArchiveKind::Other,
    }
}

fn is_metadata_flag(flag: u8) -> bool {
    matches!(flag, b'L' | b'x' | b'g' | b'K')
}

struct TarReader {
    entries: IndexMap<String, ArchiveEntry>,
    done: bool,
    buffer: Vec<u8>,
    remaining: u64,
    padding: usize,
    pending: Option<PendingEntry>,
}

impl TarReader {
    fn new() -> Self {
        Self {
            entries: IndexMap::new(),
            done: false,
            buffer: Vec::new(),
            remaining: 0,
            padding: 0,
            pending: None,
        }
    }

    fn push(&mut self, chunk: &[u8]) {
        self.buffer.extend_from_slice(chunk);
        while !self.done && self.step() {}
    }

    fn step(&mut self) -> bool {
        if self.padding > 0 {
            return self.skip_padding();
        }
        if self.remaining > 0 {
            return self.read_body();
        }
        self.read_header()
    }

    fn skip_padding(&mut self) -> bool {
        let take = self.padding.min(self.buffer.len());
        self.buffer.drain(..take);
        self.padding -= take;
        self.padding == 0
    }

    fn read_body(&mut self) -> bool {
        let take = self.remaining.min(self.buffer.len() as u64) as usize;
        if take == 0 {
            return false;
        }
        if let Some(pending) = self.pending.as_mut()
            && matches!(pending.kind, ArchiveKind::File)
            && pending.bytes < pending.limit
        {
            let piece = take.min(pending.limit - pending.bytes);
            pending.chunks.extend_from_slice(&self.buffer[..piece]);
            pending.bytes += piece;
        }
        self.buffer.drain(..take);
        self.remaining -= take as u64;
        if self.remaining == 0 {
            self.finish();
        }
        true
    }

    fn read_header(&mut self) -> bool {
        if self.buffer.len() < BLOCK {
            return false;
        }
        let header = self.buffer[..BLOCK].to_vec();
        self.buffer.drain(..BLOCK);
        if header.iter().all(|byte| *byte == 0) {
            self.done = true;
            return false;
        }
        let flag = header[156];
        let size = octal(&header, 124, 12);
        let name = if is_metadata_flag(flag) {
            String::new()
        } else {
            entry_name(&header)
        };
        let kind = entry_type(flag);
        let limit = kept_bytes(&name);
        self.pending = Some(PendingEntry {
            name,
            kind,
            size,
            chunks: Vec::new(),
            bytes: 0,
            limit,
        });
        self.remaining = size;
        if self.remaining == 0 {
            self.finish();
        }
        true
    }

    fn finish(&mut self) {
        let Some(pending) = self.pending.take() else {
            return;
        };
        if !pending.name.is_empty() {
            let (data, cut) = if matches!(pending.kind, ArchiveKind::File) {
                let cut = (pending.bytes as u64) < pending.size;
                (Some(pending.chunks), cut)
            } else {
                (None, false)
            };
            self.entries.insert(
                pending.name,
                ArchiveEntry {
                    kind: pending.kind,
                    data,
                    cut,
                },
            );
            if self.entries.len() >= MAXIMUM_MEMBERS {
                self.done = true;
            }
        }
        self.padding = ((BLOCK as u64 - (pending.size % BLOCK as u64)) % BLOCK as u64) as usize;
    }
}

fn read_archive(path: &Path) -> Option<IndexMap<String, ArchiveEntry>> {
    let file = File::open(path).ok()?;
    let compressed = ARCHIVE_NAME.is_match(path.to_string_lossy().as_ref())
        && Regex::new(r"(?i)\.(?:tar\.gz|tgz)$")
            .unwrap()
            .is_match(path.to_string_lossy().as_ref());
    let mut reader: Box<dyn Read> = if compressed {
        Box::new(GzDecoder::new(file))
    } else {
        Box::new(file)
    };
    let mut tar = TarReader::new();
    let mut total: u64 = 0;
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(_) => break,
        };
        total += read as u64;
        if total > MAXIMUM_ARCHIVE_BYTES {
            break;
        }
        tar.push(&buffer[..read]);
        if tar.done {
            break;
        }
    }
    if tar.entries.is_empty() {
        None
    } else {
        Some(tar.entries)
    }
}

#[allow(dead_code)]
fn _package_database_helper(_: &[InstalledPackage]) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_os_release_and_runtime_files() {
        let parsed = parse_os_release("ID=ubuntu\nVERSION_CODENAME=focal\n").unwrap();
        assert_eq!(parsed.id, "ubuntu");
        assert_eq!(parsed.line, 2);
        assert!(parse_os_release("NAME=x\n").is_none());
        assert_eq!(
            parse_node_version_header("#define NODE_MAJOR_VERSION 18\n")
                .unwrap()
                .version,
            "18.0.0"
        );
        assert_eq!(
            parse_java_release("JAVA_VERSION=\"17.0.9\"\n")
                .unwrap()
                .version,
            "17.0.9"
        );
    }
}
