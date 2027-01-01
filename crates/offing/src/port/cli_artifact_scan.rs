//! Port of `src/cli-artifact-scan.ts`.

use serde_json::Value;

fn strings(state: &Value, key: &str) -> Vec<String> {
    state
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn option_values(state: &Value, flag: &str) -> Vec<String> {
    if let Some(items) = state
        .get("optionValues")
        .and_then(Value::as_object)
        .and_then(|map| map.get(flag))
    {
        return match items {
            Value::Array(values) => values
                .iter()
                .filter_map(|value| value.as_str().map(str::to_owned))
                .collect(),
            Value::String(value) => vec![value.clone()],
            _ => Vec::new(),
        };
    }
    if let Some(map) = state.get("options").and_then(Value::as_object)
        && let Some(value) = map.get(flag)
    {
        return match value {
            Value::String(value) => vec![value.clone()],
            Value::Array(values) => values
                .iter()
                .filter_map(|value| value.as_str().map(str::to_owned))
                .collect(),
            _ => Vec::new(),
        };
    }
    let args = strings(state, "args");
    let mut found = Vec::new();
    let mut index = 0usize;
    while index < args.len() {
        if args[index] == flag {
            if let Some(value) = args.get(index + 1)
                && !value.starts_with('-')
            {
                found.push(value.clone());
                index += 1;
            }
            if let Some(value) = args.get(index + 1)
                && value == flag
            {
                found.push(String::new());
            }
        } else if let Some(value) = args[index].strip_prefix(&format!("{flag}=")) {
            found.push(value.to_owned());
        }
        index += 1;
    }
    found
}

fn option_value(state: &Value, flag: &str) -> Option<String> {
    option_values(state, flag)
        .into_iter()
        .next()
        .filter(|value| !value.is_empty())
}

/// ```typescript
/// artifactFlag(state: Gated): ArtifactFlag | undefined
/// ```
pub fn artifact_flag(state: &Value) -> Option<String> {
    let args = strings(state, "args");
    if args.iter().any(|argument| argument == "--image") {
        return Some("--image".into());
    }
    if args.iter().any(|argument| argument == "--sbom") {
        return Some("--sbom".into());
    }
    None
}

fn unsupported_options(flag: &str) -> Vec<String> {
    let mut options = vec![
        "--demo",
        "--all",
        "--by-owner",
        "--package",
        "--write-status",
        "--interactive",
        "--why-red",
    ];
    if flag == "--image" {
        options.push("--sbom");
    }
    options.into_iter().map(str::to_owned).collect()
}

/// ```typescript
/// artifactScanProblem(state: Gated, flag: ArtifactFlag): string | undefined
/// ```
pub fn artifact_scan_problem(state: &Value, flag: &str) -> Option<String> {
    let input = option_value(state, flag);
    let command = state
        .get("command")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let count = option_values(state, flag).len();
    let bad_input = input.is_none()
        || input
            .as_deref()
            .is_some_and(|value| value.starts_with("--"))
        || count != 1;
    if command != "scan" || bad_input {
        let expected = if flag == "--image" {
            "<image:ref|archive.tar> with exactly one image"
        } else {
            "<file|-> with exactly one SBOM"
        };
        return Some(format!("Use offing scan {flag} {expected}."));
    }
    let unsupported = unsupported_options(flag);
    let args = strings(state, "args");
    let positional = strings(state, "positional");
    if !positional.is_empty()
        || unsupported
            .iter()
            .any(|option| args.iter().any(|argument| argument == option))
    {
        return Some(format!(
            "{flag} cannot be combined with repository operands, {}.",
            unsupported.join(", ")
        ));
    }
    None
}

/// Callback adapter kept from the scaffold for adapters that enumerate unsupported options.
pub fn artifact_scan_problem_callback_27_55(option: &Value) -> Option<String> {
    option.as_str().map(str::to_owned)
}
