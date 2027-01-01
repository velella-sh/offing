//! Port of `src/image-scan/inventory.ts`.

use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::collation::locale_compare;
use crate::port::inventory::os_release::parse_os_release_document;
use crate::port::offing_error::{PortError, PortResult, js_json_parse};
use crate::port::required::js_trim;
use crate::types::{ImageComponentKind, SourceLocation};

const OS_RELEASE: [&str; 2] = ["etc/os-release", "usr/lib/os-release"];
const DPKG_STATUS: &str = "var/lib/dpkg/status";
const APK_INSTALLED: [&str; 2] = ["lib/apk/db/installed", "var/lib/apk/db/installed"];

static PACKAGE_JSON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|/)node_modules/(?:@[^/]+/)?[^/]+/package\.json$").expect("package json")
});
static DIST_INFO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|/)(?:site|dist)-packages/[^/]+\.dist-info/METADATA$").expect("dist info")
});
static VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9.+_:!~-]{0,127}$").expect("version"));
static SAFE_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9][a-z0-9._-]*$").expect("safe id"));
static PYTHON_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^[a-z0-9_.-]+$").expect("python name"));
static PACKAGE_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:@[a-z0-9._-]+/)?[a-z0-9._-]+$").expect("package name"));
static NATIVE_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^[a-z0-9.+_-]+$").expect("native name"));
static PYTHON3: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^python3(?:\.\d+)?$").expect("python3"));
static UPSTREAM_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:\d+:)?(\d+\.\d+\.\d+)(?:$|[-+~.])").expect("upstream"));
static PYTHON_RUNTIME_PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^usr/local/bin/python[0-9.]+$").expect("python runtime path"));
static BLANK_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\r?\n\r?\n").expect("blank line"));
static PYTHON_NORMALIZE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[-_.]+").expect("normalize regex"));

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Observation {
    pub kind: ImageComponentKind,
    pub purl: String,
    pub version: String,
    pub location: SourceLocation,
}

/// ```typescript
/// object(value: unknown): value is Record<string, unknown>
/// ```
pub fn object(value: &Value) -> bool {
    value.is_object()
}

/// ```typescript
/// evidenceFile(path: string): boolean
/// ```
pub fn evidence_file(path: &str) -> bool {
    OS_RELEASE.contains(&path)
        || path == DPKG_STATUS
        || APK_INSTALLED.contains(&path)
        || PACKAGE_JSON.is_match(path)
        || DIST_INFO.is_match(path)
}

/// ```typescript
/// field(text: string, prefix: string): string | undefined
/// ```
pub fn field(text: &str, prefix: &str) -> Option<String> {
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .find(|line| line.starts_with(prefix))
        .map(|line| js_trim(&line[prefix.len()..]).to_owned())
}

fn observation(
    kind: ImageComponentKind,
    purl: &str,
    version: Option<&Value>,
    path: &str,
    line: u64,
) -> Vec<Observation> {
    let Some(version) = version.and_then(Value::as_str) else {
        return Vec::new();
    };
    if !VERSION.is_match(version) {
        return Vec::new();
    }
    vec![Observation {
        kind,
        purl: purl.to_owned(),
        version: version.to_owned(),
        location: SourceLocation {
            path: path.to_owned(),
            line: Some(line as f64),
            column: None,
            json_pointer: None,
        },
    }]
}

/// ```typescript
/// operatingSystem(files: Map<string, string>): Observation[]
/// ```
pub fn operating_system(files: &IndexMap<String, String>) -> Vec<Observation> {
    let Some(path) = OS_RELEASE.iter().find(|name| files.contains_key(**name)) else {
        return Vec::new();
    };
    let text = files.get(*path).map(String::as_str).unwrap_or("");
    let releases = parse_os_release_document(text);
    let Some(release) = releases.first() else {
        return Vec::new();
    };
    let Some(id_value) = release.values.get("ID") else {
        return Vec::new();
    };
    let id = id_value.value.to_lowercase();
    if !SAFE_ID.is_match(&id) {
        return Vec::new();
    }
    let Some(version) = release.values.get("VERSION_ID") else {
        return Vec::new();
    };
    observation(
        ImageComponentKind::Os,
        &format!("pkg:generic/{id}"),
        Some(&Value::String(version.value.clone())),
        path,
        version.line,
    )
}

/// ```typescript
/// runtimes(config: Record<string, unknown>, files: Map<string, string>): Observation[]
/// ```
pub fn runtimes(config: &Value, files: &IndexMap<String, String>) -> Vec<Observation> {
    let Some(container) = config.get("config").filter(|value| value.is_object()) else {
        return Vec::new();
    };
    let Some(env_values) = container.get("Env").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut env: IndexMap<String, (String, usize)> = IndexMap::new();
    for (index, value) in env_values.iter().enumerate() {
        let Some(value) = value.as_str() else {
            continue;
        };
        if let Some(split) = value.find('=') {
            env.insert(
                value[..split].to_owned(),
                (value[split + 1..].to_owned(), index),
            );
        }
    }
    let runtimes = [
        ("NODE_VERSION", "nodejs", false),
        ("PYTHON_VERSION", "python", true),
        ("GOLANG_VERSION", "go", false),
    ];
    let mut output = Vec::new();
    for (key, purl, python) in runtimes {
        let Some((value, index)) = env.get(key) else {
            continue;
        };
        let present = if python {
            files.keys().any(|file| PYTHON_RUNTIME_PATH.is_match(file))
        } else {
            let binary = match key {
                "NODE_VERSION" => "usr/local/bin/node",
                _ => "usr/local/go/bin/go",
            };
            files.contains_key(binary)
        };
        if !present {
            continue;
        }
        let mut items = observation(
            ImageComponentKind::Runtime,
            &format!("pkg:generic/{purl}"),
            Some(&Value::String(value.clone())),
            "image-config.json",
            1,
        );
        for item in &mut items {
            item.location = SourceLocation {
                path: "image-config.json".into(),
                line: None,
                column: None,
                json_pointer: Some(format!("/config/Env/{index}")),
            };
        }
        output.extend(items);
    }
    output
}

fn package_location(path: &str, json_pointer: &str) -> SourceLocation {
    SourceLocation {
        path: path.to_owned(),
        line: None,
        column: None,
        json_pointer: Some(json_pointer.to_owned()),
    }
}

/// ```typescript
/// npmPackage(path: string, contents: string): Observation[]
/// ```
pub fn npm_package(path: &str, contents: &str) -> Vec<Observation> {
    let Ok(value) = js_json_parse(contents) else {
        return Vec::new();
    };
    if !object(&value) {
        return Vec::new();
    }
    let Some(name) = value.get("name").and_then(Value::as_str) else {
        return Vec::new();
    };
    if !PACKAGE_NAME.is_match(name) {
        return Vec::new();
    }
    let purl_name = match name.strip_prefix('@') {
        Some(rest) => format!("%40{rest}"),
        None => name.to_owned(),
    };
    let mut items = observation(
        ImageComponentKind::Package,
        &format!("pkg:npm/{purl_name}"),
        value.get("version"),
        path,
        1,
    );
    for item in &mut items {
        item.location = package_location(path, "/version");
    }
    items
}

/// ```typescript
/// pythonPackage(path: string, contents: string): Observation[]
/// ```
pub fn python_package(path: &str, contents: &str) -> Vec<Observation> {
    let headers = match BLANK_LINE.find(contents) {
        Some(found) => &contents[..found.start()],
        None => contents,
    };
    let Some(name) = field(headers, "Name:") else {
        return Vec::new();
    };
    if !PYTHON_NAME.is_match(&name) {
        return Vec::new();
    }
    let lines: Vec<&str> = headers
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    let line = lines
        .iter()
        .position(|record| record.starts_with("Version:"))
        .map(|index| index as u64 + 1)
        .unwrap_or(0);
    let version = field(headers, "Version:");
    let normalized = PYTHON_NORMALIZE
        .replace_all(&name.to_lowercase(), "-")
        .into_owned();
    observation(
        ImageComponentKind::Package,
        &format!("pkg:pypi/{normalized}"),
        version.as_ref().map(|v| Value::String(v.clone())).as_ref(),
        path,
        line,
    )
}

/// ```typescript
/// nativeRuntime(name: string, version: string, path: string, line: number): Observation[]
/// ```
pub fn native_runtime(name: &str, version: &str, path: &str, line: u64) -> Vec<Observation> {
    let purl = if name == "nodejs" {
        "nodejs"
    } else if PYTHON3.is_match(name) {
        "python"
    } else {
        return Vec::new();
    };
    let Some(captures) = UPSTREAM_VERSION.captures(version) else {
        return Vec::new();
    };
    let upstream = captures.get(1).map(|capture| capture.as_str());
    observation(
        ImageComponentKind::Runtime,
        &format!("pkg:generic/{purl}"),
        upstream
            .map(|value| Value::String(value.to_owned()))
            .as_ref(),
        path,
        line,
    )
}

/// ```typescript
/// nativePackages(path: string, contents: string, dpkg: boolean, distro: string | undefined): Observation[]
/// ```
pub fn native_packages(
    path: &str,
    contents: &str,
    dpkg: bool,
    distro: Option<&str>,
) -> Vec<Observation> {
    let mut result = Vec::new();
    let mut line: u64 = 1;
    let stanzas: Vec<&str> = BLANK_LINE.split(contents).collect();
    for stanza in stanzas {
        let name = field(stanza, if dpkg { "Package:" } else { "P:" });
        let version = field(stanza, if dpkg { "Version:" } else { "V:" });
        let installed = !dpkg
            || field(stanza, "Status:").is_some_and(|status| status.ends_with(" ok installed"));
        if installed
            && let Some(version) = version
            && let Some(name) = name
            && NATIVE_NAME.is_match(&name)
        {
            let namespace = distro
                .map(|distro| format!("{distro}/"))
                .unwrap_or_default();
            let purl = format!("pkg:{}/{namespace}{name}", if dpkg { "deb" } else { "apk" });
            result.extend(observation(
                ImageComponentKind::Package,
                &purl,
                Some(&Value::String(version.clone())),
                path,
                line,
            ));
            result.extend(native_runtime(&name, &version, path, line));
        }
        let stanza_lines = stanza.split('\n').count() as u64;
        line += stanza_lines + 1;
    }
    result
}

/// ```typescript
/// inventory(config: Record<string, unknown>, files: Map<string, string>): Observation[]
/// ```
pub fn inventory(config: &Value, files: &IndexMap<String, String>) -> PortResult<Vec<Observation>> {
    let os = operating_system(files);
    let distro = os
        .first()
        .and_then(|item| item.purl.split('/').nth(1))
        .map(str::to_owned);
    let mut result = os;
    result.extend(runtimes(config, files));
    for (path, contents) in files {
        if PACKAGE_JSON.is_match(path) {
            result.extend(npm_package(path, contents));
        } else if DIST_INFO.is_match(path) {
            result.extend(python_package(path, contents));
        } else if path == DPKG_STATUS || APK_INSTALLED.contains(&path.as_str()) {
            result.extend(native_packages(
                path,
                contents,
                path == DPKG_STATUS,
                distro.as_deref(),
            ));
        }
        if result.len() > 50_000 {
            return Err(PortError::plain(
                "Image inventory exceeds 50,000 components.",
            ));
        }
    }
    result.sort_by(|left, right| {
        let by_purl = locale_compare(&left.purl, &right.purl);
        if not_eq(by_purl) {
            return by_purl;
        }
        let by_path = locale_compare(&left.location.path, &right.location.path);
        if not_eq(by_path) {
            return by_path;
        }
        left.location
            .line
            .unwrap_or(0.0)
            .partial_cmp(&right.location.line.unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(result)
}

fn not_eq(ordering: std::cmp::Ordering) -> bool {
    ordering != std::cmp::Ordering::Equal
}
