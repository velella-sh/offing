//! Port of `src/detectors/container/package-database.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::port::detectors::container::rpmdb::parse_rpm_database;
use crate::port::required::{CoreResult, js_trim};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledPackage {
    pub name: String,
    pub version: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RootfsPackageDatabase {
    pub installed: Vec<InstalledPackage>,
    pub unread: Vec<String>,
}

pub trait PackageSource {
    fn path(&self, entry: &str) -> String;
    fn bytes(&self, entry: &str) -> Option<Vec<u8>>;
    fn list(&self, directory: &str) -> Option<Vec<String>>;
}

pub static PACKAGE_DATABASES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|/)(?:var/lib/dpkg/status(?:\.d/[^/]+)?|lib/apk/db/installed|(?:var/lib|usr/lib/sysimage)/rpm/(?:rpmdb\.sqlite|Packages(?:\.db)?))$")
        .expect("package database regex")
});

const MAXIMUM_PACKAGES: usize = 20_000;

#[derive(Clone, Debug)]
struct Parsed {
    name: String,
    version: String,
    line: Option<usize>,
    arch: Option<String>,
}

static INSTALLED_STATUS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\sinstalled\s*$").unwrap());

fn parse_blocks(text: &str, name_key: &str, version_key: &str, arch_key: &str) -> Vec<Parsed> {
    let mut found = Vec::new();
    let mut name: Option<String> = None;
    let mut version: Option<(String, usize)> = None;
    let mut removed = false;
    let mut arch: Option<String> = None;
    let lines: Vec<&str> = text.split('\n').collect();
    let mut index = 0usize;
    while index <= lines.len() && found.len() < MAXIMUM_PACKAGES {
        let line = lines
            .get(index)
            .copied()
            .unwrap_or("")
            .trim_end_matches('\r');
        if line.is_empty() {
            if let (Some(name), Some((version, line_no))) = (name.take(), version.take())
                && !removed
            {
                found.push(Parsed {
                    name,
                    version,
                    line: Some(line_no),
                    arch: arch.clone(),
                });
            }
            removed = false;
            arch = None;
        } else if let Some(rest) = line.strip_prefix(name_key) {
            let value = js_trim(rest);
            name = (!value.is_empty()).then(|| value.to_owned());
        } else if let Some(rest) = line.strip_prefix(version_key) {
            version = Some((js_trim(rest).to_owned(), index + 1));
        } else if let Some(rest) = line.strip_prefix(arch_key) {
            let value = js_trim(rest);
            arch = (!value.is_empty()).then(|| value.to_owned());
        } else if let Some(rest) = line.strip_prefix("Status:") {
            removed = !INSTALLED_STATUS.is_match(rest);
        }
        index += 1;
    }
    found
}

fn dpkg(data: &[u8]) -> Vec<Parsed> {
    parse_blocks(
        &String::from_utf8_lossy(data),
        "Package:",
        "Version:",
        "Architecture:",
    )
}

fn apk(data: &[u8]) -> Vec<Parsed> {
    parse_blocks(&String::from_utf8_lossy(data), "P:", "V:", "A:")
}

struct FullParsed {
    name: String,
    version: String,
    line: Option<usize>,
    arch: Option<String>,
    stream: Option<String>,
}

impl From<Parsed> for FullParsed {
    fn from(parsed: Parsed) -> Self {
        Self {
            name: parsed.name,
            version: parsed.version,
            line: parsed.line,
            arch: parsed.arch,
            stream: None,
        }
    }
}

fn parse_rpm_full(data: &[u8]) -> Vec<FullParsed> {
    parse_rpm_database(data)
        .into_iter()
        .map(|package| FullParsed {
            name: package.name,
            version: package.version,
            line: None,
            arch: package.arch,
            stream: package.stream,
        })
        .collect()
}

type DatabaseParser = fn(&[u8]) -> Vec<FullParsed>;

pub fn read_package_database(
    source: &dyn PackageSource,
) -> CoreResult<Option<RootfsPackageDatabase>> {
    let mut databases: Vec<(String, DatabaseParser)> = Vec::new();
    databases.push(("var/lib/dpkg/status".into(), |data| {
        dpkg(data).into_iter().map(FullParsed::from).collect()
    }));
    databases.push(("lib/apk/db/installed".into(), |data| {
        apk(data).into_iter().map(FullParsed::from).collect()
    }));
    databases.push(("usr/lib/apk/db/installed".into(), |data| {
        apk(data).into_iter().map(FullParsed::from).collect()
    }));
    databases.push(("var/lib/rpm/rpmdb.sqlite".into(), parse_rpm_full));
    databases.push(("usr/lib/sysimage/rpm/rpmdb.sqlite".into(), parse_rpm_full));
    databases.push(("var/lib/rpm/Packages".into(), |_| Vec::new()));
    databases.push(("var/lib/rpm/Packages.db".into(), |_| Vec::new()));
    for name in source.list("var/lib/dpkg/status.d").unwrap_or_default() {
        if !name.ends_with(".md5sums") {
            databases.push((format!("var/lib/dpkg/status.d/{name}"), |data| {
                dpkg(data).into_iter().map(FullParsed::from).collect()
            }));
        }
    }
    let mut listed: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();
    let mut result = RootfsPackageDatabase {
        installed: Vec::new(),
        unread: Vec::new(),
    };
    let mut seen = HashSet::new();
    for (entry, parse) in databases {
        let Some(slash) = entry.rfind('/') else {
            continue;
        };
        let directory = &entry[..slash];
        let file = &entry[slash + 1..];
        let names = listed
            .entry(directory.to_owned())
            .or_insert_with(|| source.list(directory).unwrap_or_default());
        if !names.iter().any(|name| name == file) {
            continue;
        }
        let data = source.bytes(&entry);
        let parsed = match &data {
            Some(bytes) => parse(bytes),
            None => Vec::new(),
        };
        if parsed.is_empty() && data.as_ref().is_none_or(|bytes| !bytes.is_empty()) {
            result.unread.push(source.path(&entry));
        }
        for item in parsed {
            let key = format!("{}\0{}", item.name, item.version);
            if !seen.insert(key.clone()) {
                continue;
            }
            result.installed.push(InstalledPackage {
                name: item.name,
                version: item.version,
                path: source.path(&entry),
                line: item.line,
                arch: item.arch,
                stream: item.stream,
            });
        }
    }
    if !result.installed.is_empty() || !result.unread.is_empty() {
        Ok(Some(result))
    } else {
        Ok(None)
    }
}
