//! Port of `src/forecast.ts`.

use serde_json::Value;

use crate::port::detectors::npm::manifest::{
    declaration_line, declared_dependencies, parse_package_manifest,
};
use crate::port::ebb_data::{bundled_rules, load_data_file};
use crate::port::engine::resolve::sort_references;
use crate::port::forecast_core::build_forecast_report;
pub use crate::port::forecast_core::render_forecast_text;
use crate::port::package_files::read_bounded_file;
use crate::port::paths::child_posix_path;
use crate::port::required::{CoreResult, JsError};
use crate::port::workspaces::discover_npm_workspaces;
use crate::types::{ScanResult, UnclassifiedReference};

/// ```typescript
/// replayScanOptions(asOf: string): ScanOptions
/// ```
pub fn replay_scan_options(as_of: &str) -> CoreResult<Value> {
    Ok(serde_json::json!({
        "scannedAt": format!("{as_of}T00:00:00.000Z"),
        "noCache": true,
    }))
}

fn npm_identity(name: &str, range: &str) -> Option<String> {
    let alias = regex::Regex::new(r"^npm:((?:@[^/]+/)?[^@]+)(?:@.*)?$")
        .ok()?
        .captures(range)
        .and_then(|captures| captures.get(1).map(|value| value.as_str().to_owned()));
    let package = alias.unwrap_or_else(|| name.to_owned());
    velella_ebb::purl::purl_identity(&format!("pkg:npm/{package}")).ok()
}

fn no_data_in_manifest(
    contents: &str,
    path: &str,
    known: &std::collections::HashSet<String>,
) -> CoreResult<Vec<UnclassifiedReference>> {
    let Ok(manifest) = parse_package_manifest(contents) else {
        return Ok(Vec::new());
    };
    let declared = declared_dependencies(&manifest)?;
    let mut references = Vec::new();
    if let Some(map) = declared.as_object() {
        for (component, info) in map {
            let Some(range) = info.get("range").and_then(Value::as_str) else {
                continue;
            };
            let Some(identity) = npm_identity(component, range) else {
                continue;
            };
            if known.contains(&identity) {
                continue;
            }
            let section = info.get("section").and_then(Value::as_str).unwrap_or("");
            let line = declaration_line(contents, section, component)?;
            references.push(UnclassifiedReference {
                detector: "npm".into(),
                component: component.clone(),
                reference: identity,
                reason: "no lifecycle rule for the package".into(),
                location: crate::types::SourceLocation {
                    path: path.to_owned(),
                    line: Some(line),
                    column: None,
                    json_pointer: None,
                },
            });
        }
    }
    Ok(references)
}

/// ```typescript
/// noDataComponents(result: ScanResult, rules: readonly RegistryV2Rule[]): Promise<UnclassifiedReference[]>
/// ```
pub fn no_data_components(
    result: &ScanResult,
    rules: &[Value],
) -> CoreResult<Vec<UnclassifiedReference>> {
    let known: std::collections::HashSet<String> = rules
        .iter()
        .filter_map(|rule| rule.get("purl").and_then(Value::as_str).map(str::to_owned))
        .collect();
    let mut references: Vec<UnclassifiedReference> = result
        .unclassified
        .as_ref()
        .map(|summary| summary.references.clone())
        .unwrap_or_default();
    let mut directories = vec![String::new()];
    directories.extend(discover_npm_workspaces(&result.root)?);
    for directory in directories {
        let path = child_posix_path(&directory, "package.json")?;
        let joined = resolve_path(&result.root, &path);
        let contents = read_bounded_file(&joined)?.and_then(|value| {
            value
                .get("contents")
                .and_then(Value::as_str)
                .map(str::to_owned)
        });
        if let Some(contents) = contents {
            references.extend(no_data_in_manifest(&contents, &path, &known)?);
        }
    }
    sort_references(&references)
}

fn resolve_path(root: &str, path: &str) -> String {
    let candidate = std::path::Path::new(path);
    if candidate.is_absolute() {
        path.to_owned()
    } else {
        std::path::Path::new(root)
            .join(candidate)
            .to_string_lossy()
            .into_owned()
    }
}

fn confidence_values() -> [&'static str; 3] {
    ["low", "medium", "high"]
}

/// Builds the forecast with explicit prediction evidence, keeping the deferred
/// `src/predicted/forecast.ts` boundary injected until the Planning package lands.
pub fn build_repository_forecast_with_predictions(
    result: &ScanResult,
    months: f64,
    minimum: Option<&Value>,
    predictions: &[Value],
) -> CoreResult<Value> {
    let rules = repository_forecast_rules(result)?;
    let today: String = result.scanned_at.chars().take(10).collect();
    let no_data = no_data_components(result, &rules)?;
    let disabled = matches!(minimum, Some(Value::Bool(false)));
    let floor = if disabled {
        0usize
    } else {
        let minimum_name = match minimum {
            None | Some(Value::Null) => "low",
            Some(Value::String(text)) => text.as_str(),
            Some(_) => return Err(JsError::type_error("unknown prediction confidence")),
        };
        confidence_values()
            .iter()
            .position(|value| *value == minimum_name)
            .ok_or_else(|| JsError::type_error("unknown prediction confidence"))?
    };
    let visible: Vec<Value> = if disabled {
        Vec::new()
    } else {
        predictions
            .iter()
            .filter(|prediction| {
                let confidence = prediction
                    .get("confidence")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                confidence_values()
                    .iter()
                    .position(|value| *value == confidence)
                    .is_some_and(|rank| rank >= floor)
            })
            .cloned()
            .collect()
    };
    let scan = serde_json::to_value(result).map_err(|error| JsError::error(error.to_string()))?;
    build_forecast_report(
        &scan,
        &rules,
        &today,
        months,
        &no_data,
        (!disabled).then_some(visible.as_slice()),
    )
}

/// ```typescript
/// buildRepositoryForecast(result: ScanResult, months: number, minimum: PredictionConfidence | false = "low"): Promise<RepositoryForecast>
/// ```
pub fn build_repository_forecast(
    result: &ScanResult,
    months: f64,
    minimum: Option<&Value>,
) -> CoreResult<Value> {
    if matches!(minimum, Some(Value::Bool(false))) {
        return build_repository_forecast_with_predictions(result, months, minimum, &[]);
    }
    let _ = result;
    Err(JsError::error(
        "deferred: src/predicted/forecast.ts repositoryPredictions is not wired yet",
    ))
}

/// ```typescript
/// repositoryForecastRules(result: ScanResult): Promise<readonly RegistryV2Rule[]>
/// ```
pub fn repository_forecast_rules(result: &ScanResult) -> CoreResult<Vec<Value>> {
    let rules = bundled_rules()?;
    let mut missing: std::collections::HashSet<String> = result
        .findings
        .iter()
        .filter(|finding| finding.detector == "container")
        .map(|finding| finding.rule_id.clone())
        .collect();
    for rule in &rules {
        if let Some(id) = rule.get("id").and_then(Value::as_str) {
            missing.remove(id);
        }
    }
    if missing.is_empty() {
        return Ok(rules);
    }
    let container = load_data_file("registry/container.json")?;
    let container_rules = container
        .get("rules")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut combined = rules;
    for rule in container_rules {
        let id = rule.get("id").and_then(Value::as_str).unwrap_or("");
        let has_deadlines = rule
            .get("releaseLineDeadlines")
            .is_some_and(|value| !value.is_null() && value != &Value::Bool(false));
        if missing.contains(id) && has_deadlines {
            combined.push(rule);
        }
    }
    Ok(combined)
}
