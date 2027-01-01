//! Port of `src/fix/codemods/packages/coordinates.ts`.

use std::collections::HashMap;

use fancy_regex::Regex as FancyRegex;
use regex::Regex;

use crate::port::detectors::special_support::{JS_SPACE_INNER, js_space_pattern};
use crate::port::fix::codemods::packages::ebb_error;
use crate::port::fix::codemods::packages::index::{build_manifest_patch, manifest_source};
use crate::port::fix::codemods::shared::edits::{
    Edit, TrackedPatch, slice_utf16, utf16_len, utf16_offset,
};
use crate::port::fix::codemods::shared::source::{basename, dirname, join_posix, resolve_posix};
use crate::port::required::{CoreResult, JsError};
use crate::port::source_files::source_files;
use crate::types::{Finding, ScanResult};
use velella_ebb::vers::Comparator;

pub fn reviewed_successors() -> HashMap<&'static str, &'static str> {
    HashMap::from([
        (
            "java.maven.mysql.mysql-connector-java.relocated",
            "pkg:maven/com.mysql/mysql-connector-j",
        ),
        (
            "java.maven.org.slf4j.slf4j-log4j12.relocated",
            "pkg:maven/org.slf4j/slf4j-reload4j",
        ),
        (
            "java.maven.org.hibernate.hibernate-core.relocated",
            "pkg:maven/org.hibernate.orm/hibernate-core",
        ),
        (
            "java.maven.org.hibernate.hibernate-entitymanager.relocated",
            "pkg:maven/org.hibernate.orm/hibernate-entitymanager",
        ),
        (
            "java.maven.org.hibernate.hibernate-validator.relocated",
            "pkg:maven/org.hibernate.validator/hibernate-validator",
        ),
        (
            "dotnet.package.stackexchange-redis-strongname.80b09be31d7b.deprecated",
            "pkg:nuget/StackExchange.Redis",
        ),
        (
            "dotnet.package.polly-signed.640ed781fbe7.deprecated",
            "pkg:nuget/Polly",
        ),
        (
            "go.module.github.com.streadway.amqp.deprecated",
            "pkg:golang/github.com/rabbitmq/amqp091-go",
        ),
        ("ruby.gem.paperclip.deprecated", "pkg:gem/kt-paperclip"),
    ])
}

struct GoRelease {
    from: [&'static str; 2],
    version: &'static str,
    sum: &'static str,
    go_mod_sum: &'static str,
}

fn go_release(module: &str) -> Option<GoRelease> {
    (module == "github.com/rabbitmq/amqp091-go").then_some(GoRelease {
        from: ["v1.0.0", "v1.1.0"],
        version: "v1.1.0",
        sum: "h1:qx8cGMJha71/5t31Z+LdPLdPrkj/BvD38cqC3Bi1pNI=",
        go_mod_sum: "h1:ogQDLSOACsLPsIq0NpbtiifNZi2YOz0VTJ0kHRghqbM=",
    })
}

fn registry_name(prefix: &str) -> Option<&'static str> {
    match prefix {
        "java" => Some("java"),
        "dotnet" => Some("dotnet"),
        "go" => Some("go"),
        "ruby" => Some("ruby"),
        _ => None,
    }
}

struct Change {
    path: String,
    before: String,
    edits: Vec<Edit>,
}

struct Swap {
    from: String,
    to: String,
    vers: Option<String>,
}

/// The coordinates a PURL names, the way its manifest writes them.
fn coordinates(purl: &str) -> CoreResult<String> {
    let parsed = velella_ebb::purl::parse_purl(purl).map_err(ebb_error)?;
    let Some(namespace) = parsed.namespace.filter(|value| !value.is_empty()) else {
        return Ok(parsed.name);
    };
    let separator = if parsed.kind == "maven" { ":" } else { "/" };
    Ok(format!("{namespace}{separator}{}", parsed.name))
}

fn swap_for(rule: Option<&serde_json::Value>, to: &str) -> CoreResult<Option<Swap>> {
    let Some(rule) = rule else {
        return Ok(None);
    };
    let replacements = rule
        .get("replacements")
        .and_then(serde_json::Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let Some((successor, others)) = replacements.split_first() else {
        return Ok(None);
    };
    if !others.is_empty()
        || successor.get("kind").and_then(serde_json::Value::as_str) != Some("successor")
        || successor.get("purl").and_then(serde_json::Value::as_str) != Some(to)
    {
        return Ok(None);
    }
    let Some(rule_purl) = rule.get("purl").and_then(serde_json::Value::as_str) else {
        return Ok(None);
    };
    Ok(Some(Swap {
        from: coordinates(rule_purl)?,
        to: coordinates(to)?,
        vers: successor
            .get("vers")
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
    }))
}

fn blank(value: &str) -> String {
    let units = value.encode_utf16().map(|unit| {
        if unit == b'\n' as u16 {
            b'\n' as u16
        } else {
            b' ' as u16
        }
    });
    String::from_utf16_lossy(&units.collect::<Vec<_>>())
}

/// The text of a one-based line and where it starts, both in UTF-16 units.
fn line_at(source: &str, line: f64) -> (String, usize) {
    let count = if line >= 1.0 { line as usize - 1 } else { 0 };
    let start: usize = source
        .split('\n')
        .take(count)
        .map(|value| utf16_len(value) + 1)
        .sum();
    let tail = slice_utf16(source, start, utf16_len(source));
    let first = tail.split('\n').next().unwrap_or("");
    let text = first.strip_suffix('\r').unwrap_or(first).to_owned();
    (text, start)
}

/// Every match of `name` on the finding's line, captured after a prefix that stays.
fn rename_on_line(
    source: &str,
    line: f64,
    pattern: &FancyRegex,
    to: &str,
) -> CoreResult<Vec<Edit>> {
    let (text, start) = line_at(source, line);
    if Regex::new(&format!(r"^{}*(?://|\*|<!--)", js_space_pattern(r"\s")))
        .unwrap()
        .is_match(&text)
    {
        return Ok(Vec::new());
    }
    let mut edits = Vec::new();
    for matched in pattern.captures_iter(&text) {
        let matched = matched.map_err(|error| JsError::error(error.to_string()))?;
        let Some(whole) = matched.get(0) else {
            continue;
        };
        let prefix = matched.get(1).map(|m| m.as_str()).unwrap_or("");
        let from = start + utf16_offset(&text, whole.start()) + utf16_len(prefix);
        let end = start + utf16_offset(&text, whole.end());
        edits.push(Edit::new(from, end, to));
    }
    Ok(edits)
}

fn fancy(pattern: &str) -> CoreResult<FancyRegex> {
    FancyRegex::new(pattern).map_err(|error| JsError::error(error.to_string()))
}

fn tag_pattern(name: &str, value: &str) -> CoreResult<Regex> {
    let space = js_space_pattern(r"\s");
    Regex::new(&format!(
        r"(<{name}>{space}*){}({space}*</{name}>)",
        regex::escape(value)
    ))
    .map_err(|error| JsError::error(error.to_string()))
}

fn tag_match(block: &str, name: &str, value: &str) -> CoreResult<Option<(usize, usize)>> {
    let pattern = tag_pattern(name, value)?;
    let Some(matched) = pattern.captures(block) else {
        return Ok(None);
    };
    let whole = matched
        .get(0)
        .ok_or_else(|| JsError::error("missing match"))?;
    let prefix = matched.get(1).map(|m| m.as_str()).unwrap_or("");
    Ok(Some((
        utf16_offset(block, whole.start()),
        utf16_len(prefix),
    )))
}

fn pom_edits(source: &str, swap: &Swap) -> CoreResult<Result<Vec<Edit>, String>> {
    let mut from_parts = swap.from.split(':');
    let group = from_parts.next().unwrap_or("");
    let artifact = from_parts.next().unwrap_or("");
    let mut to_parts = swap.to.split(':');
    let next_group = to_parts.next().unwrap_or("");
    let next_artifact = to_parts.next().unwrap_or("");
    let visible_regex = Regex::new(r"<!--[\s\S]*?-->|<exclusions>[\s\S]*?</exclusions>")
        .map_err(|error| JsError::error(error.to_string()))?;
    let mut visible = String::new();
    let mut last = 0usize;
    for matched in visible_regex.find_iter(source) {
        visible.push_str(&source[last..matched.start()]);
        visible.push_str(&blank(matched.as_str()));
        last = matched.end();
    }
    visible.push_str(&source[last..]);
    let dependency_regex = Regex::new(r"<dependency>[\s\S]*?</dependency>")
        .map_err(|error| JsError::error(error.to_string()))?;
    let mut edits = Vec::new();
    for dependency in dependency_regex.find_iter(&visible) {
        let block = &visible[dependency.start()..dependency.end()];
        let block_start = utf16_offset(&visible, dependency.start());
        if tag_match(block, "groupId", next_group)?.is_some()
            && tag_match(block, "artifactId", next_artifact)?.is_some()
        {
            return Ok(Err("The successor is already declared.".to_owned()));
        }
        let found = [
            tag_match(block, "groupId", group)?,
            tag_match(block, "artifactId", artifact)?,
        ];
        if found.iter().any(Option::is_none) {
            continue;
        }
        for (index, matched) in found.into_iter().enumerate() {
            let Some((match_start, prefix_len)) = matched else {
                continue;
            };
            let value = if index == 0 { group } else { artifact };
            let replacement = if index == 0 {
                next_group
            } else {
                next_artifact
            };
            let start = block_start + match_start + prefix_len;
            edits.push(Edit::new(start, start + utf16_len(value), replacement));
        }
    }
    if edits.is_empty() {
        Ok(Err(
            "The dependency is not declared with literal Maven coordinates.".to_owned(),
        ))
    } else {
        Ok(Ok(edits))
    }
}

fn gradle_edits(source: &str, line: f64, swap: &Swap) -> CoreResult<Result<Vec<Edit>, String>> {
    let target = fancy(&format!(r#"["']{}[:"']"#, regex::escape(&swap.to)))?;
    if target
        .is_match(source)
        .map_err(|error| JsError::error(error.to_string()))?
    {
        return Ok(Err("The successor is already declared.".to_owned()));
    }
    let lookahead = fancy(&format!(r#"(["']){}(?=[:"'])"#, regex::escape(&swap.from)))?;
    let edits = rename_on_line(source, line, &lookahead, &swap.to)?;
    if edits.is_empty() {
        Ok(Err(
            "The dependency is not declared as a literal coordinate string.".to_owned(),
        ))
    } else {
        Ok(Ok(edits))
    }
}

fn nuget_edits(source: &str, line: f64, swap: &Swap) -> CoreResult<Result<Vec<Edit>, String>> {
    let attribute = |name: &str| {
        fancy(&format!(
            r#"(?i)(\b(?:Include|Update)\s*=\s*["']){}(?=["'])"#,
            regex::escape(name)
        ))
    };
    let to_pattern = attribute(&swap.to)?;
    if to_pattern
        .is_match(source)
        .map_err(|error| JsError::error(error.to_string()))?
    {
        return Ok(Err("The successor is already referenced.".to_owned()));
    }
    let from_pattern = attribute(&swap.from)?;
    let edits = rename_on_line(source, line, &from_pattern, &swap.to)?;
    if edits.is_empty() {
        Ok(Err(
            "The package id is not a literal on the reference's line.".to_owned(),
        ))
    } else {
        Ok(Ok(edits))
    }
}

fn gem_edits(source: &str, line: f64, swap: &Swap) -> CoreResult<Result<Vec<Edit>, String>> {
    let range = match &swap.vers {
        Some(vers) => velella_ebb::vers::parse_vers(vers).map_err(ebb_error)?,
        None => velella_ebb::vers::VersRange {
            scheme: String::new(),
            constraints: Vec::new(),
            all: false,
        },
    };
    let valid = range.constraints.len() == 1
        && range.constraints.first().is_some_and(|constraint| {
            matches!(
                constraint.comparator,
                Comparator::Equal | Comparator::GreaterOrEqual
            )
        });
    if !valid {
        return Ok(Err(
            "The Ebb rule does not name one successor version or floor.".to_owned(),
        ));
    }
    let constraint = &range.constraints[0];
    let requirement = if constraint.comparator == Comparator::Equal {
        constraint.version.clone()
    } else {
        format!(">= {}", constraint.version)
    };
    let (text, start) = line_at(source, line);
    let pattern = fancy(&format!(
        r#"^(\s*gem\s+(["'])){}\2(\s*,\s*)(["'])[^"']*\4(?!\s*,\s*["'])"#,
        regex::escape(&swap.from)
    ))?;
    let matched = pattern
        .captures(&text)
        .map_err(|error| JsError::error(error.to_string()))?;
    let Some(matched) = matched else {
        return Ok(Err(
            "The gem does not have one literal version requirement.".to_owned(),
        ));
    };
    let declared = fancy(&format!(
        r#"(?m)^\s*gem\s+["']{}["']"#,
        regex::escape(&swap.to)
    ))?;
    if declared
        .is_match(source)
        .map_err(|error| JsError::error(error.to_string()))?
    {
        return Ok(Err("The successor is already declared.".to_owned()));
    }
    let whole = matched.get(0).map(|m| m.as_str()).unwrap_or("");
    let prefix = matched.get(1).map(|m| m.as_str()).unwrap_or("");
    let quote = matched.get(2).map(|m| m.as_str()).unwrap_or("");
    let comma = matched.get(3).map(|m| m.as_str()).unwrap_or("");
    let version_quote = matched.get(4).map(|m| m.as_str()).unwrap_or("");
    let replacement = format!(
        "{prefix}{}{quote}{comma}{version_quote}{requirement}{version_quote}",
        swap.to
    );
    Ok(Ok(vec![Edit::new(
        start,
        start + utf16_len(whole),
        replacement,
    )]))
}

fn walk_relative_files(root: &std::path::Path, prefix: &str, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for name in names {
        let relative = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        let path = root.join(&name);
        if path.is_dir() {
            walk_relative_files(&path, &relative, out);
        } else {
            out.push(relative);
        }
    }
}

/// Rewrite the import paths of the module's own files; a nested module keeps its imports.
fn go_imports(root: &str, directory: &str, swap: &Swap) -> CoreResult<Result<Vec<Change>, String>> {
    let absolute = resolve_posix(root, directory);
    let entries = source_files(&absolute, &serde_json::json!({"include": ["go"]}), None)?;
    let nested_markers = "go.mod";
    let mut entries_list: Vec<String> = Vec::new();
    walk_relative_files(std::path::Path::new(&absolute), "", &mut entries_list);
    let nested: Vec<String> = entries_list
        .into_iter()
        .filter(|entry| entry != nested_markers && basename(entry) == "go.mod")
        .map(|entry| dirname(&entry))
        .collect();
    let name = swap
        .from
        .rsplit('/')
        .next()
        .unwrap_or(&swap.from)
        .to_owned();
    let pattern = fancy(&format!(
        r#"(?m)^([ \t]*(?:import[ \t]+)?)(?:([A-Za-z_][A-Za-z0-9_]*|\.)[ \t]+)?"{}"(?=[ \t]*(?://.*)?\r?$)"#,
        regex::escape(&swap.from)
    ))?;
    let mut changes = Vec::new();
    for entry in entries {
        let Some(relative) = entry.get("path").and_then(serde_json::Value::as_str) else {
            continue;
        };
        if nested
            .iter()
            .any(|prefix| relative.starts_with(&format!("{prefix}/")))
        {
            continue;
        }
        let path = join_posix(&[directory, relative]);
        let source = match manifest_source(root, &path) {
            Ok(text) => text,
            Err(_) => return Ok(Err("Cannot verify the module's source imports.".to_owned())),
        };
        let mut edits = Vec::new();
        for matched in pattern.captures_iter(&source) {
            let matched = matched.map_err(|error| JsError::error(error.to_string()))?;
            let Some(whole) = matched.get(0) else {
                continue;
            };
            let prefix = matched.get(1).map(|m| m.as_str()).unwrap_or("");
            let alias = matched.get(2).map(|m| m.as_str()).unwrap_or(&name);
            edits.push(Edit::new(
                utf16_offset(&source, whole.start()),
                utf16_offset(&source, whole.end()),
                format!("{prefix}{alias} \"{}\"", swap.to),
            ));
        }
        let mentions = source.matches(&format!("\"{}", swap.from)).count();
        if mentions != edits.len() {
            return Ok(Err(format!(
                "An import of {} in {path} needs a manual edit.",
                swap.from
            )));
        }
        if !edits.is_empty() {
            changes.push(Change {
                path,
                before: source,
                edits,
            });
        }
    }
    Ok(Ok(changes))
}

fn utf16_cmp(left: &str, right: &str) -> std::cmp::Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

fn go_changes(
    root: &str,
    path: &str,
    source: &str,
    line: f64,
    swap: &Swap,
) -> CoreResult<Result<Vec<Change>, String>> {
    let Some(release) = go_release(&swap.to) else {
        return Ok(Err(
            "No successor release is reviewed for this module.".to_owned()
        ));
    };
    if Regex::new(&format!(
        r"(?m)^{}*(?:replace|exclude)(?-u:\b)",
        js_space_pattern(r"\s")
    ))
    .unwrap()
    .is_match(source)
    {
        return Ok(Err(
            "The module has `replace` or `exclude` directives.".to_owned()
        ));
    }
    if source.contains(&swap.to) {
        return Ok(Err("The successor is already declared.".to_owned()));
    }
    let (text, start) = line_at(source, line);
    let space = js_space_pattern(r"\s");
    let pattern = fancy(&format!(
        r"^({space}*(?:require{space}+)?){}({space}+)(v[^{JS_SPACE_INNER}]+)(.*)$",
        regex::escape(&swap.from)
    ))?;
    let matched = pattern
        .captures(&text)
        .map_err(|error| JsError::error(error.to_string()))?;
    let Some(matched) = matched else {
        return Ok(Err(
            "The module is not a direct requirement on the finding's line.".to_owned(),
        ));
    };
    let prefix = matched.get(1).map(|m| m.as_str()).unwrap_or("");
    let gap = matched.get(2).map(|m| m.as_str()).unwrap_or("");
    let current = matched.get(3).map(|m| m.as_str()).unwrap_or("");
    let rest = matched.get(4).map(|m| m.as_str()).unwrap_or("");
    if rest.contains("indirect") {
        return Ok(Err(
            "The module is not a direct requirement on the finding's line.".to_owned(),
        ));
    }
    if !release.from.contains(&current) {
        return Ok(Err(format!(
            "Only {} are reviewed for this successor.",
            release.from.join(" and ")
        )));
    }
    let directory = dirname(path);
    let directory_path = resolve_posix(root, &directory);
    match std::fs::read_dir(&directory_path) {
        Ok(entries) => {
            if entries
                .flatten()
                .any(|entry| entry.file_name() == std::ffi::OsStr::new("vendor"))
            {
                return Ok(Err("The module vendors its dependencies.".to_owned()));
            }
        }
        Err(error) => {
            return Err(JsError::error(error.to_string()));
        }
    }
    let sums_path = join_posix(&[&directory, "go.sum"]);
    let sums = match manifest_source(root, &sums_path) {
        Ok(text) => text,
        Err(_) => {
            return Ok(Err(
                "The module has no readable go.sum to update.".to_owned()
            ));
        }
    };
    let imports = match go_imports(root, &directory, swap)? {
        Ok(imports) => imports,
        Err(reason) => return Ok(Err(reason)),
    };
    // shortcut: the old module's go.sum lines stay, as another requirement may need them; `go mod tidy` drops them.
    let added = format!(
        "{} {} {}\n{} {}/go.mod {}\n",
        swap.to, release.version, release.sum, swap.to, release.version, release.go_mod_sum
    );
    let line_regex = Regex::new(r#"(?m)^[^\r\n\x{2028}\x{2029}]+$"#).unwrap();
    let mut insert_at = utf16_len(&sums);
    for matched in line_regex.find_iter(&sums) {
        if utf16_cmp(matched.as_str(), &added) == std::cmp::Ordering::Greater {
            insert_at = utf16_offset(&sums, matched.start());
            break;
        }
    }
    let mut changes = vec![
        Change {
            path: path.to_owned(),
            before: source.to_owned(),
            edits: vec![Edit::new(
                start,
                start + utf16_len(&text),
                format!("{prefix}{}{gap}{}{rest}", swap.to, release.version),
            )],
        },
        Change {
            path: sums_path,
            before: sums.clone(),
            edits: vec![Edit::new(insert_at, insert_at, added)],
        },
    ];
    changes.extend(imports);
    Ok(Ok(changes))
}

/// A lockfile that pins the old name, which only the package manager can settle.
fn lock_refusal(root: &str, path: &str) -> CoreResult<Option<String>> {
    let names: &[&str] = if Regex::new(r"(?i)\.(?:cs|fs|vb)proj$")
        .unwrap()
        .is_match(path)
    {
        &["packages.lock.json"]
    } else if Regex::new(r"\.gradle(?:\.kts)?$").unwrap().is_match(path) {
        &["gradle.lockfile"]
    } else if basename(path) == "Gemfile" {
        &["Gemfile.lock"]
    } else {
        &[]
    };
    if names.is_empty() {
        return Ok(None);
    }
    let directory = resolve_posix(root, &dirname(path));
    let entries =
        std::fs::read_dir(&directory).map_err(|error| JsError::error(error.to_string()))?;
    let found = entries.flatten().find_map(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        names.contains(&name.as_str()).then_some(name)
    });
    Ok(found.map(|lock| format!("Cannot settle {lock} offline for the successor package.")))
}

fn changes_for(
    root: &str,
    finding: &Finding,
    swap: &Swap,
) -> CoreResult<Result<Vec<Change>, String>> {
    if finding.dependency_path.is_some() {
        return Ok(Err("The deprecated package is transitive.".to_owned()));
    }
    let path = finding.location.path.clone();
    let line = finding.location.line.unwrap_or(0.0);
    let source = match manifest_source(root, &path) {
        Ok(text) => text,
        Err(reason) => return Ok(Err(reason)),
    };
    if let Some(locked) = lock_refusal(root, &path)? {
        return Ok(Err(locked));
    }
    let name = basename(&path);
    if name == "go.mod" {
        return go_changes(root, &path, &source, line, swap);
    }
    let result = if name == "pom.xml" {
        pom_edits(&source, swap)?
    } else if Regex::new(r"\.gradle(?:\.kts)?$").unwrap().is_match(&name) {
        gradle_edits(&source, line, swap)?
    } else if Regex::new(r"(?i)\.(?:cs|fs|vb)proj$")
        .unwrap()
        .is_match(&name)
    {
        nuget_edits(&source, line, swap)?
    } else if name == "Gemfile" {
        gem_edits(&source, line, swap)?
    } else {
        Err("This manifest cannot be rewritten without its package manager.".to_owned())
    };
    match result {
        Err(reason) => Ok(Err(reason)),
        Ok(edits) => Ok(Ok(vec![Change {
            path,
            before: source,
            edits,
        }])),
    }
}

struct CoordinateGroup {
    before: String,
    edits: Vec<Edit>,
    findings: Vec<Finding>,
    changed: bool,
}

fn load_rules(registry: &str) -> CoreResult<Vec<serde_json::Value>> {
    Ok(
        crate::port::ebb_data::load_data_file(&format!("registry/{registry}.json"))?
            .get("rules")
            .and_then(serde_json::Value::as_array)
            .cloned()
            .unwrap_or_default(),
    )
}

/// Plans coordinate manifest swaps for Maven, Gradle, NuGet, Go and RubyGems.
pub fn plan_coordinate_replacements(
    result: &ScanResult,
    refuse: &mut dyn FnMut(&Finding, &str),
) -> CoreResult<Vec<TrackedPatch>> {
    let mut rules: HashMap<String, Vec<serde_json::Value>> = HashMap::new();
    let mut files: indexmap::IndexMap<String, CoordinateGroup> = indexmap::IndexMap::new();
    for finding in &result.findings {
        let Some(to) = reviewed_successors().get(finding.rule_id.as_str()).copied() else {
            continue;
        };
        let Some(registry) = finding.rule_id.split('.').next().and_then(registry_name) else {
            continue;
        };
        let active = match rules.get(registry) {
            Some(active) => active.clone(),
            None => {
                let loaded = load_rules(registry)?;
                rules.insert(registry.to_owned(), loaded.clone());
                loaded
            }
        };
        let rule = active.iter().find(|rule| {
            rule.get("id").and_then(serde_json::Value::as_str) == Some(finding.rule_id.as_str())
        });
        let Some(swap) = swap_for(rule, to)? else {
            continue;
        };
        let changes = changes_for(&result.root, finding, &swap)?;
        let changes = match changes {
            Ok(changes) => changes,
            Err(reason) => {
                refuse(finding, &reason);
                continue;
            }
        };
        for change in changes {
            let group = files
                .entry(change.path.clone())
                .or_insert_with(|| CoordinateGroup {
                    before: change.before.clone(),
                    edits: Vec::new(),
                    findings: Vec::new(),
                    changed: false,
                });
            if group.before != change.before {
                group.changed = true;
            }
            group.edits.extend(change.edits);
            group.findings.push(finding.clone());
        }
    }
    let mut patches = Vec::new();
    for (path, group) in files {
        patches.extend(build_manifest_patch(
            &path,
            &group.before,
            &group.edits,
            &group.findings,
            group.changed,
            refuse,
        ));
    }
    Ok(patches)
}
