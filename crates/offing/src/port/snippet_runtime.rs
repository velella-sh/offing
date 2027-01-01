//! Port of `src/snippet-runtime.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use velella_ebb::vers::{Comparator, parse_vers, vers_contains};

use crate::port::detectors::dotnet::index::target_version;
use crate::port::detectors::dotnet::parse_msbuild::parse_msbuild;
use crate::port::detectors::go::parse_go_mod::parse_go_mod;
use crate::port::detectors::java::jdk_version::jdk_rule_version;
use crate::port::detectors::java::parse_gradle::parse_gradle;
use crate::port::required::{CoreResult, JsError};
use crate::types::SourceLanguage;

pub const GO_PURL: &str = "pkg:generic/golang";
pub const JAVA_PURL: &str = "pkg:generic/java";
pub const DOTNET_PURL: &str = "pkg:generic/dotnet";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SnippetProjectFile {
    pub path: String,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TargetDeclaration {
    pub declared: String,
    pub version: String,
    pub line: u64,
}

fn number_value(value: &Value) -> Option<u64> {
    value
        .as_f64()
        .filter(|value| value.is_finite())
        .map(|value| value as u64)
}

/// ```typescript
/// goTarget(content: string): TargetDeclaration[]
/// ```
pub fn go_target(content: &str) -> CoreResult<Vec<TargetDeclaration>> {
    let declarations: Vec<Value> = parse_go_mod(content)?
        .into_iter()
        .filter(|item| item.get("kind").and_then(Value::as_str) == Some("go"))
        .collect();
    if declarations.len() != 1 {
        return Ok(Vec::new());
    }
    let target = &declarations[0];
    let Some(value) = target.get("value").and_then(Value::as_str) else {
        return Ok(Vec::new());
    };
    let line = target.get("line").and_then(number_value).unwrap_or(1);
    Ok(vec![TargetDeclaration {
        declared: value.to_owned(),
        version: value.to_owned(),
        line,
    }])
}

/// ```typescript
/// javaTarget(content: string): TargetDeclaration[]
/// ```
pub fn java_target(content: &str) -> CoreResult<Vec<TargetDeclaration>> {
    let toolchains: Vec<Value> = parse_gradle(content, None)
        .into_iter()
        .filter(|item| {
            let kind = item.get("kind").and_then(Value::as_str);
            let role = item.get("role").and_then(Value::as_str);
            matches!(kind, Some("jdk" | "dynamic")) && role == Some("toolchain")
        })
        .collect();
    if toolchains.len() != 1 {
        return Ok(Vec::new());
    }
    let target = &toolchains[0];
    if target.get("kind").and_then(Value::as_str) != Some("jdk") {
        return Ok(Vec::new());
    }
    let Some(major) = target.get("major").and_then(Value::as_f64) else {
        return Ok(Vec::new());
    };
    let version = jdk_rule_version(major)?;
    let declared = target
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let line = target.get("line").and_then(number_value).unwrap_or(1);
    Ok(vec![TargetDeclaration {
        declared,
        version,
        line,
    }])
}

fn base_name(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    normalized.rsplit('/').next().unwrap_or_default().to_owned()
}

/// ```typescript
/// snippetTargetDeclarations(language: SourceLanguage, file: SnippetProjectFile): TargetDeclaration[]
/// ```
pub fn snippet_target_declarations(
    language: &SourceLanguage,
    file: &SnippetProjectFile,
) -> CoreResult<Vec<TargetDeclaration>> {
    let name = base_name(&file.path);
    if *language == SourceLanguage::Go && name == "go.mod" {
        return go_target(&file.content);
    }
    if *language == SourceLanguage::Java && (name == "build.gradle" || name == "build.gradle.kts") {
        return java_target(&file.content);
    }
    if *language != SourceLanguage::Csharp || !name.to_lowercase().ends_with(".csproj") {
        return Ok(Vec::new());
    }
    let declarations = parse_msbuild(&file.content);
    let mut output = Vec::new();
    for target in declarations.targets {
        let resolved = target_version(&target.value);
        if resolved.get("kind").and_then(Value::as_str) == Some("version")
            && let Some(version) = resolved.get("version").and_then(Value::as_str)
        {
            output.push(TargetDeclaration {
                declared: target.value,
                version: version.to_owned(),
                line: target.line,
            });
        }
    }
    Ok(output)
}

fn runtime_purl(registry: &str) -> Option<&'static str> {
    match registry {
        "go" => Some(GO_PURL),
        "java" => Some(JAVA_PURL),
        "dotnet" => Some(DOTNET_PURL),
        _ => None,
    }
}

/// ```typescript
/// snippetRuntimeSummary(registry: RuntimeRegistry, rule: RegistryV2Rule, path: string, declarations: readonly TargetDeclaration[]): string | undefined
/// ```
pub fn snippet_runtime_summary(
    registry: &str,
    rule: &Value,
    path: &str,
    declarations: &[TargetDeclaration],
) -> CoreResult<Option<String>> {
    if declarations.is_empty() {
        return Ok(None);
    }
    let Some(purl) = runtime_purl(registry) else {
        return Ok(None);
    };
    if rule.get("purl").and_then(Value::as_str) != Some(purl) {
        return Ok(None);
    }
    let range = parse_vers(rule.get("vers").and_then(Value::as_str).unwrap_or_default())
        .map_err(|error| JsError::new("EbbError", error.message).with_code(error.code.as_str()))?;
    let bound = range.constraints.first();
    let removal_version = if rule.get("event").and_then(Value::as_str) == Some("removed")
        && range.constraints.len() == 1
        && bound.is_some_and(|bound| bound.comparator == Comparator::GreaterOrEqual)
    {
        bound.map(|bound| bound.version.as_str())
    } else {
        None
    };
    let mut targets = Vec::new();
    for declaration in declarations {
        let Ok(applies) = vers_contains(&range, &declaration.version) else {
            continue;
        };
        targets.push(format!(
            "{} at {path}:{} ({})",
            declaration.declared,
            declaration.line,
            if applies {
                "rule applies"
            } else {
                "outside rule range"
            }
        ));
    }
    if targets.is_empty() {
        return Ok(None);
    }
    let removal = removal_version
        .map(|version| format!(" Removed from: {version}."))
        .unwrap_or_default();
    Ok(Some(format!(
        "Declared runtime targets: {}.{removal}",
        targets.join(", ")
    )))
}
