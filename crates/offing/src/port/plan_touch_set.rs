//! Port of `src/plan-touch-set.ts`.

use std::collections::HashSet;

use serde_json::Value;
use velella_ebb::validate::js::locale_compare;

use crate::port::required::{CoreResult, JsError};
use crate::types::Finding;

const NPM_LOCKFILES: &[&str] = &[
    "package-lock.json",
    "npm-shrinkwrap.json",
    "pnpm-lock.yaml",
    "yarn.lock",
    "bun.lock",
    "bun.lockb",
];
const PYTHON_LOCKFILES: &[&str] = &["uv.lock", "poetry.lock", "pdm.lock", "Pipfile.lock"];

fn lockfiles_by_manifest(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "package.json" => NPM_LOCKFILES,
        "pyproject.toml" | "Pipfile" => PYTHON_LOCKFILES,
        "go.mod" => &["go.sum"],
        "Cargo.toml" => &["Cargo.lock"],
        "composer.json" => &["composer.lock"],
        "Gemfile" => &["Gemfile.lock"],
        "pubspec.yaml" => &["pubspec.lock"],
        "mix.exs" => &["mix.lock"],
        "Directory.Packages.props" => &["packages.lock.json"],
        _ => return None,
    })
}

fn manifests_by_lockfile(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "package-lock.json"
        | "npm-shrinkwrap.json"
        | "pnpm-lock.yaml"
        | "yarn.lock"
        | "bun.lock"
        | "bun.lockb" => &["package.json"],
        "uv.lock" => &["pyproject.toml", "Pipfile"],
        "poetry.lock" | "pdm.lock" => &["pyproject.toml"],
        "Pipfile.lock" => &["Pipfile", "pyproject.toml"],
        "go.sum" => &["go.mod"],
        "Cargo.lock" => &["Cargo.toml"],
        "composer.lock" => &["composer.json"],
        "Gemfile.lock" => &["Gemfile"],
        "pubspec.lock" => &["pubspec.yaml"],
        "mix.lock" => &["mix.exs"],
        "packages.lock.json" => &["Directory.Packages.props"],
        _ => return None,
    })
}

fn is_requirements_txt(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with("requirements") && lower.ends_with(".txt")
}

/// ```typescript
/// repoPath(path: string): string
/// ```
pub fn repo_path(path: &str) -> CoreResult<String> {
    Ok(path.replace('\\', "/"))
}

/// ```typescript
/// basename(path: string): string
/// ```
pub fn basename(path: &str) -> CoreResult<String> {
    Ok(match path.rfind('/') {
        Some(index) => path[index + 1..].to_owned(),
        None => path.to_owned(),
    })
}

/// ```typescript
/// directory(path: string): string
/// ```
pub fn directory(path: &str) -> CoreResult<String> {
    Ok(match path.rfind('/') {
        Some(index) => path[..index].to_owned(),
        None => String::new(),
    })
}

/// ```typescript
/// joinPosix(dir: string, name: string): string
/// ```
pub fn join_posix(dir: &str, name: &str) -> CoreResult<String> {
    Ok(if dir.is_empty() {
        name.to_owned()
    } else {
        format!("{dir}/{name}")
    })
}

pub trait TouchFinding {
    fn primary_path(&self) -> CoreResult<String>;
    fn usage_paths(&self) -> CoreResult<Vec<String>>;
}

impl TouchFinding for Finding {
    fn primary_path(&self) -> CoreResult<String> {
        Ok(self.location.path.clone())
    }

    fn usage_paths(&self) -> CoreResult<Vec<String>> {
        Ok(self
            .usages
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|usage| usage.location.path.clone())
            .collect())
    }
}

fn value_path(value: &Value) -> CoreResult<String> {
    if value.is_null() {
        return Err(JsError::type_error(
            "Cannot read properties of null (reading 'path')",
        ));
    }
    value
        .get("path")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| JsError::type_error("Cannot read properties of undefined (reading 'path')"))
}

impl TouchFinding for Value {
    fn primary_path(&self) -> CoreResult<String> {
        let location = self.get("location").ok_or_else(|| {
            JsError::type_error("Cannot read properties of undefined (reading 'location')")
        })?;
        value_path(location)
    }

    fn usage_paths(&self) -> CoreResult<Vec<String>> {
        match self.get("usages") {
            None | Some(Value::Null) => Ok(Vec::new()),
            Some(Value::Array(items)) => items
                .iter()
                .map(|usage| {
                    let location = usage.get("location").ok_or_else(|| {
                        JsError::type_error(
                            "Cannot read properties of undefined (reading 'location')",
                        )
                    })?;
                    value_path(location)
                })
                .collect(),
            Some(_) => Err(JsError::type_error("finding.usages.map is not a function")),
        }
    }
}

/// ```typescript
/// packetAffectedFiles(finding: Finding): string[]
/// ```
pub fn packet_affected_files<F: TouchFinding + ?Sized>(finding: &F) -> CoreResult<Vec<String>> {
    let mut paths = vec![finding.primary_path()?];
    paths.extend(finding.usage_paths()?);
    Ok(paths)
}

/// ```typescript
/// lockNamesForManifest(name: string): readonly string[] | undefined
/// ```
pub fn lock_names_for_manifest(name: &str) -> CoreResult<Option<Vec<String>>> {
    if let Some(names) = lockfiles_by_manifest(name) {
        return Ok(Some(names.iter().map(|name| (*name).to_owned()).collect()));
    }
    if is_requirements_txt(name) {
        return Ok(Some(
            PYTHON_LOCKFILES
                .iter()
                .map(|name| (*name).to_owned())
                .collect(),
        ));
    }
    Ok(None)
}

fn present_contains(present: &Value, candidate: &str) -> bool {
    match present {
        Value::Array(items) => items.iter().any(|item| item.as_str() == Some(candidate)),
        Value::Object(map) => map
            .get(candidate)
            .is_some_and(|value| !matches!(value, Value::Null | Value::Bool(false))),
        _ => false,
    }
}

fn lockfiles_for_manifest_in(
    manifest_path: &str,
    present: &impl Fn(&str) -> bool,
) -> CoreResult<Vec<String>> {
    let Some(lock_names) = lock_names_for_manifest(&basename(manifest_path)?)? else {
        return Ok(Vec::new());
    };
    let mut dir = directory(manifest_path)?;
    loop {
        let found: Vec<String> = lock_names
            .iter()
            .map(|name| join_posix(&dir, name))
            .collect::<CoreResult<Vec<_>>>()?
            .into_iter()
            .filter(|candidate| present(candidate))
            .collect();
        if !found.is_empty() {
            return Ok(found);
        }
        if dir.is_empty() {
            return Ok(Vec::new());
        }
        dir = directory(&dir)?;
    }
}

/// ```typescript
/// lockfilesForManifest(manifestPath: string, present: ReadonlySet<string>): string[]
/// ```
pub fn lockfiles_for_manifest(manifest_path: &str, present: &Value) -> CoreResult<Vec<String>> {
    lockfiles_for_manifest_in(manifest_path, &|candidate| {
        present_contains(present, candidate)
    })
}

fn manifests_for_lockfile_in(
    lock_path: &str,
    present: &impl Fn(&str) -> bool,
) -> CoreResult<Vec<String>> {
    let Some(manifest_names) = manifests_by_lockfile(&basename(lock_path)?) else {
        return Ok(Vec::new());
    };
    let dir = directory(lock_path)?;
    let mut found = Vec::new();
    for name in manifest_names {
        let candidate = join_posix(&dir, name)?;
        if present(&candidate) {
            found.push(candidate);
        }
    }
    Ok(found)
}

/// ```typescript
/// manifestsForLockfile(lockPath: string, present: ReadonlySet<string>): string[]
/// ```
pub fn manifests_for_lockfile(lock_path: &str, present: &Value) -> CoreResult<Vec<String>> {
    manifests_for_lockfile_in(lock_path, &|candidate| present_contains(present, candidate))
}

/// ```typescript
/// touchSet(finding: Finding, context: TouchSetContext): string[]
/// ```
pub fn touch_set<F: TouchFinding + ?Sized>(
    finding: &F,
    context: &Value,
) -> CoreResult<Vec<String>> {
    let Some(files) = context.get("files").and_then(Value::as_array) else {
        return Err(JsError::type_error("context.files is not iterable"));
    };
    let mut present = HashSet::new();
    for file in files {
        let Some(path) = file.as_str() else {
            return Err(JsError::type_error("path.replaceAll is not a function"));
        };
        present.insert(repo_path(path)?);
    }
    let mut paths: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut add = |path: String| {
        if seen.insert(path.clone()) {
            paths.push(path);
        }
    };
    for path in packet_affected_files(finding)? {
        add(repo_path(&path)?);
    }
    let primary = repo_path(&finding.primary_path()?)?;
    let name = basename(&primary)?;
    if lock_names_for_manifest(&name)?.is_some() {
        for lock in lockfiles_for_manifest_in(&primary, &|candidate| present.contains(candidate))? {
            add(lock);
        }
    } else if manifests_by_lockfile(&name).is_some() {
        for manifest in
            manifests_for_lockfile_in(&primary, &|candidate| present.contains(candidate))?
        {
            add(manifest);
        }
    }
    paths.sort_by(|left, right| locale_compare(left, right));
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn finding(location: &str, usages: Vec<Value>) -> Finding {
        serde_json::from_value(json!({
            "id": "id",
            "ruleId": "npm.request",
            "detector": "npm",
            "title": "Deprecated request package",
            "summary": "Deprecated.",
            "severity": "high",
            "confidence": "exact",
            "location": { "path": location, "line": 1 },
            "sources": [{ "title": "Source", "url": "https://example.com" }],
            "usages": usages
        }))
        .unwrap()
    }

    fn usage(path: &str, symbol: &str) -> Value {
        json!({
            "kind": "import",
            "language": "typescript",
            "symbol": symbol,
            "location": { "path": path, "line": 1, "column": 1 },
            "excerpt": "import x from \"x\";"
        })
    }

    #[test]
    fn path_helpers_match_posix_rules() {
        assert_eq!(
            repo_path("src\\legacy\\http.ts").unwrap(),
            "src/legacy/http.ts"
        );
        assert_eq!(
            basename("packages/api/package.json").unwrap(),
            "package.json"
        );
        assert_eq!(basename("package.json").unwrap(), "package.json");
        assert_eq!(
            directory("packages/api/package.json").unwrap(),
            "packages/api"
        );
        assert_eq!(directory("package.json").unwrap(), "");
        assert_eq!(join_posix("", "package.json").unwrap(), "package.json");
        assert_eq!(join_posix("a", "package.json").unwrap(), "a/package.json");
    }

    #[test]
    fn runtime_pin_touches_only_its_pin_file() {
        let pin = finding(".nvmrc", vec![]);
        assert_eq!(
            touch_set(
                &pin,
                &json!({"files": [".nvmrc", "package.json", "package-lock.json", "src/index.ts"]})
            )
            .unwrap(),
            vec![".nvmrc"]
        );
    }

    #[test]
    fn dependency_touches_manifest_and_lockfile_and_workspace_uses_root_lock() {
        let dependency = finding("package.json", vec![]);
        assert_eq!(
            touch_set(
                &dependency,
                &json!({"files": ["package.json", "package-lock.json", "src/index.ts"]})
            )
            .unwrap(),
            vec!["package-lock.json", "package.json"]
        );
        let workspace = finding("packages/api/package.json", vec![]);
        assert_eq!(
            touch_set(
                &workspace,
                &json!({"files": ["package.json", "package-lock.json", "packages/api/package.json", "packages/web/package.json"]})
            )
            .unwrap(),
            vec!["package-lock.json", "packages/api/package.json"]
        );
    }

    #[test]
    fn lockfile_finding_touches_sibling_manifest_and_usages_are_deduped_and_normalised() {
        let locked = finding("package-lock.json", vec![]);
        assert_eq!(
            touch_set(
                &locked,
                &json!({"files": ["package.json", "package-lock.json"]})
            )
            .unwrap(),
            vec!["package-lock.json", "package.json"]
        );
        let with_usages = finding(
            "package.json",
            vec![
                usage("src/client.ts", "request"),
                usage("src/client.ts", "request.get"),
                usage("src\\legacy\\http.ts", "request"),
            ],
        );
        assert_eq!(
            touch_set(
                &with_usages,
                &json!({"files": ["package.json", "yarn.lock", "src/client.ts", "src/legacy/http.ts"]})
            )
            .unwrap(),
            vec!["package.json", "src/client.ts", "src/legacy/http.ts", "yarn.lock"]
        );
    }

    #[test]
    fn manifest_lookup_walks_parents_and_requirements_matches_python_lockfiles() {
        assert_eq!(
            lock_names_for_manifest("requirements-dev.TXT").unwrap(),
            Some(vec![
                "uv.lock".into(),
                "poetry.lock".into(),
                "pdm.lock".into(),
                "Pipfile.lock".into()
            ])
        );
        assert_eq!(lock_names_for_manifest("README.md").unwrap(), None);
        assert_eq!(
            lockfiles_for_manifest(
                "apps/web/pyproject.toml",
                &json!(["uv.lock", "apps/web/pyproject.toml"])
            )
            .unwrap(),
            vec!["uv.lock"]
        );
        assert_eq!(
            manifests_for_lockfile("apps/web/Cargo.lock", &json!(["apps/web/Cargo.toml"])).unwrap(),
            vec!["apps/web/Cargo.toml"]
        );
        assert_eq!(
            lockfiles_for_manifest("package.json", &json!({"package-lock.json": true})).unwrap(),
            vec!["package-lock.json"]
        );
        assert!(touch_set(&finding("package.json", vec![]), &json!({})).is_err());
    }
}
