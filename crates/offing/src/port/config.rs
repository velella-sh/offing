//! Port of `src/config.ts`.

use crate::port::config_action::parse_action_key;
use crate::port::kube_release::parse_kube_version;
use crate::port::offing_error::{
    PortError, PortResult, js_join, js_json_parse, js_lossy_text, js_non_finite_text, js_resolve,
    js_text_units, js_trim, js_truthy, node_fs_error,
};
use crate::port::pull_request_limits::parse_pull_request_limits;
use crate::types::{PolicyException, PolicyRule};
use regex::Regex;
use serde_json::{Map, Value};
use std::path::Path;

pub const CONFIG_FILE_NAME: &str = ".offing.json";
pub const CONFIG_SCHEMA_VERSION: &str = "offing.config.v1";

pub const KNOWN_CONFIG_KEYS: [&str; 23] = [
    "$schema",
    "schemaVersion",
    "failOn",
    "fail-on",
    "ignore",
    "ignorePaths",
    "ignore-paths",
    "dataVersion",
    "data-version",
    "baseline",
    "baselines",
    "baselineFiles",
    "baseline-files",
    "policy",
    "extends",
    "autopilot",
    "autoMerge",
    "cooldown",
    "pullRequests",
    "kubeVersion",
    "selfHostedLabels",
    "support",
    "action",
];

const SUPPORT_KEYS: [&str; 5] = ["provider", "plan", "distribution", "release", "entitlement"];
const SEVERITY_VALUES: [&str; 5] = ["info", "low", "medium", "high", "critical"];
const PREDICTION_CONFIDENCE_VALUES: [&str; 3] = ["low", "medium", "high"];

pub fn config_error_new(message: impl Into<String>) -> PortError {
    let message = message.into();
    PortError::named("ConfigError", "invalid-config", js_lossy_text(&message))
}

fn config_error<T>(message: impl Into<String>) -> PortResult<T> {
    Err(config_error_new(message))
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        return false;
    }
    let year: i32 = value[0..4].parse().unwrap_or(-1);
    let month: u32 = value[5..7].parse().unwrap_or(0);
    let day: u32 = value[8..10].parse().unwrap_or(0);
    if !(1..=12).contains(&month) || day == 0 {
        return false;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let months = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    day <= months[(month - 1) as usize]
}

/// Validates raw configuration data, ensuring no unknown keys exist and all fields conform to types.
pub fn validate_config(raw: &Value, file_path: Option<&str>) -> PortResult<Value> {
    let file_path = file_path.unwrap_or(CONFIG_FILE_NAME);
    let Some(record) = raw
        .as_object()
        .filter(|_| js_non_finite_text(raw).is_none())
    else {
        return config_error(format!(
            "Invalid configuration in {file_path}: expected a JSON object."
        ));
    };
    if let Some(unknown) = record
        .keys()
        .find(|key| !KNOWN_CONFIG_KEYS.contains(&key.as_str()))
    {
        return config_error(format!(
            "Unknown key in {file_path}: \"{unknown}\" (allowed keys: fail-on, ignore, data-version, baseline, policy, extends, autopilot, autoMerge, cooldown, pullRequests, kubeVersion, selfHostedLabels, support, action)."
        ));
    }
    if let Some(schema) = record.get("$schema")
        && !schema.is_string()
    {
        return config_error(format!(
            "Invalid $schema in {file_path}: expected a string."
        ));
    }
    if let Some(version) = record.get("schemaVersion")
        && version.as_str() != Some(CONFIG_SCHEMA_VERSION)
    {
        return config_error(format!(
            "Invalid schemaVersion in {file_path}: expected \"{CONFIG_SCHEMA_VERSION}\"."
        ));
    }

    let fail_on = parse_aliases(record, &["failOn", "fail-on"], |value| {
        parse_fail_on(value, file_path)
    })?;
    let data_version = parse_aliases(record, &["dataVersion", "data-version"], |value| {
        parse_data_version(value, file_path)
    })?;
    let ignore = parse_aliases(
        record,
        &["ignore", "ignorePaths", "ignore-paths"],
        |value| parse_path_list(Some(value), file_path, Problems::Ignore),
    )?;
    let baseline = parse_aliases(
        record,
        &["baseline", "baselines", "baselineFiles", "baseline-files"],
        |value| parse_path_list(Some(value), file_path, Problems::Baseline),
    )?;

    let mut output = Map::new();
    if let Some(auto_merge) =
        parse_path_list_optional(record.get("autoMerge"), file_path, Problems::AutoMerge)?
    {
        output.insert(
            "autoMerge".into(),
            Value::Array(auto_merge.into_iter().map(Value::String).collect()),
        );
    }
    if let Some(cooldown) = parse_cooldown(record.get("cooldown"), file_path)? {
        output.insert("cooldown".into(), cooldown);
    }
    if let Some(schema) = record.get("$schema") {
        output.insert("$schema".into(), schema.clone());
    }
    if record.get("schemaVersion").is_some_and(js_truthy) {
        output.insert(
            "schemaVersion".into(),
            Value::String(CONFIG_SCHEMA_VERSION.into()),
        );
    }
    if let Some(fail_on) = fail_on {
        output.insert("failOn".into(), fail_on);
    }
    if let Some(data_version) = data_version {
        output.insert("dataVersion".into(), Value::String(data_version));
    }
    if let Some(ignore) = ignore {
        output.insert(
            "ignore".into(),
            Value::Array(ignore.into_iter().map(Value::String).collect()),
        );
    }
    if let Some(baseline) = baseline {
        output.insert(
            "baseline".into(),
            Value::Array(baseline.into_iter().map(Value::String).collect()),
        );
    }
    append_policy(&mut output, record.get("policy"), file_path)?;
    append_fleet_parent(&mut output, record.get("extends"), file_path)?;
    append_autopilot(&mut output, record.get("autopilot"), file_path)?;
    append_pull_requests(&mut output, record.get("pullRequests"), file_path)?;
    append_kube_setting(&mut output, record.get("kubeVersion"), file_path)?;
    append_self_hosted_labels(&mut output, record.get("selfHostedLabels"), file_path)?;
    append_support(&mut output, record.get("support"), file_path)?;
    append_action(&mut output, record.get("action"), file_path)?;
    Ok(Value::Object(output))
}

fn parse_aliases<T>(
    record: &Map<String, Value>,
    keys: &[&str],
    parse: impl Fn(&Value) -> PortResult<Option<T>>,
) -> PortResult<Option<T>> {
    let mut result = None;
    for key in keys {
        let value = record.get(*key).filter(|value| !value.is_null());
        if let Some(value) = value {
            let parsed = parse(value)?;
            if result.is_none() && parsed.is_some() {
                result = parsed;
            }
        }
    }
    Ok(result)
}

pub fn parse_action(value: &Value, file_path: &str) -> PortResult<Map<String, Value>> {
    match parse_action_key(Some(value)) {
        Ok(parsed) => Ok(parsed),
        Err(message) => config_error(format!("Invalid action in {file_path}: {message}")),
    }
}

fn append_action(
    output: &mut Map<String, Value>,
    value: Option<&Value>,
    file_path: &str,
) -> PortResult<()> {
    let parsed = match parse_action_key(value) {
        Ok(parsed) => parsed,
        Err(message) => return config_error(format!("Invalid action in {file_path}: {message}")),
    };
    for (key, value) in parsed {
        output.insert(key, value);
    }
    Ok(())
}

pub fn parse_cooldown(value: Option<&Value>, file_path: &str) -> PortResult<Option<Value>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let valid = value.as_f64().is_some_and(|number| {
        number.is_finite() && number.fract() == 0.0 && (0.0..=3650.0).contains(&number)
    });
    if !valid {
        return config_error(format!(
            "Invalid cooldown in {file_path}: expected a whole number of days from 0 to 3650."
        ));
    }
    Ok(Some(value.clone()))
}

fn append_autopilot(
    output: &mut Map<String, Value>,
    value: Option<&Value>,
    file_path: &str,
) -> PortResult<()> {
    let Some(value) = value else {
        return Ok(());
    };
    match crate::port::autopilot::limits::config::parse_autopilot_config(Some(value)) {
        Ok(parsed) => {
            output.insert("autopilot".into(), parsed);
            Ok(())
        }
        Err(error) => config_error(format!("{} File: {file_path}", error.message)),
    }
}

fn append_kube_setting(
    output: &mut Map<String, Value>,
    value: Option<&Value>,
    file_path: &str,
) -> PortResult<()> {
    let Some(value) = value else {
        return Ok(());
    };
    let valid = value
        .as_str()
        .is_some_and(|text| parse_kube_version(text).is_some());
    if !valid {
        return config_error(format!(
            "Invalid kubeVersion in {file_path}: expected a Kubernetes version such as \"1.29\"."
        ));
    }
    output.insert("kubeVersion".into(), value.clone());
    Ok(())
}

pub fn support_declaration(item: &Value, file_path: &str) -> PortResult<Value> {
    let Some(entry) = item
        .as_object()
        .filter(|_| js_non_finite_text(item).is_none())
    else {
        return config_error(format!(
            "Invalid support in {file_path}: expected an object."
        ));
    };
    let mut fields: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for (key, text) in entry {
        if !SUPPORT_KEYS.contains(&key.as_str()) {
            return config_error(format!(
                "Invalid support in {file_path}: unknown field \"{key}\" (allowed: {}).",
                SUPPORT_KEYS.join(", ")
            ));
        }
        let Some(text) = text.as_str().filter(|text| !js_trim(text).is_empty()) else {
            return config_error(format!(
                "Invalid support in {file_path}: \"{key}\" must be a non-empty string."
            ));
        };
        fields.insert(key.clone(), js_trim(text).to_lowercase());
    }
    let Some(provider) = fields.get("provider") else {
        return config_error(format!(
            "Invalid support in {file_path}: \"provider\" is required, such as \"ubuntu-pro\"."
        ));
    };
    let entitlement = fields.get("entitlement").map(String::as_str).unwrap_or("");
    if !matches!(entitlement, "active" | "inactive" | "unknown") {
        return config_error(format!(
            "Invalid support in {file_path}: \"entitlement\" must be \"active\", \"inactive\" or \"unknown\"."
        ));
    }
    let mut output = Map::new();
    output.insert("provider".into(), Value::String(provider.clone()));
    output.insert("entitlement".into(), Value::String(entitlement.into()));
    for key in ["plan", "distribution", "release"] {
        if let Some(value) = fields.get(key).filter(|value| !value.is_empty()) {
            output.insert(key.into(), Value::String(value.clone()));
        }
    }
    Ok(Value::Object(output))
}

pub fn parse_support(value: Option<&Value>, file_path: &str) -> PortResult<Option<Value>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Some(items) = value.as_array() else {
        return config_error(format!(
            "Invalid support in {file_path}: expected an array of support declarations."
        ));
    };
    let mut output = Vec::with_capacity(items.len());
    for item in items {
        output.push(support_declaration(item, file_path)?);
    }
    Ok(Some(Value::Array(output)))
}

fn append_support(
    output: &mut Map<String, Value>,
    value: Option<&Value>,
    file_path: &str,
) -> PortResult<()> {
    if let Some(support) = parse_support(value, file_path)? {
        output.insert("support".into(), support);
    }
    Ok(())
}

pub fn nonblank(value: &Value) -> bool {
    value.as_str().is_some_and(|text| !js_trim(text).is_empty())
}

pub fn parse_self_hosted_labels(
    value: Option<&Value>,
    file_path: &str,
) -> PortResult<Option<Value>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Some(items) = value.as_array() else {
        return config_error(format!(
            "Invalid selfHostedLabels in {file_path}: expected an array of non-empty runner labels."
        ));
    };
    if !items.iter().all(nonblank) {
        return config_error(format!(
            "Invalid selfHostedLabels in {file_path}: expected an array of non-empty runner labels."
        ));
    }
    let labels = items
        .iter()
        .map(|item| Value::String(js_trim(item.as_str().unwrap_or("")).to_string()))
        .collect();
    Ok(Some(Value::Array(labels)))
}

fn append_self_hosted_labels(
    output: &mut Map<String, Value>,
    value: Option<&Value>,
    file_path: &str,
) -> PortResult<()> {
    if let Some(labels) = parse_self_hosted_labels(value, file_path)? {
        output.insert("selfHostedLabels".into(), labels);
    }
    Ok(())
}

fn append_pull_requests(
    output: &mut Map<String, Value>,
    value: Option<&Value>,
    file_path: &str,
) -> PortResult<()> {
    let Some(value) = value else {
        return Ok(());
    };
    match parse_pull_request_limits(value) {
        Ok(parsed) => {
            output.insert("pullRequests".into(), parsed);
            Ok(())
        }
        Err(error) => config_error(error.message(file_path)),
    }
}

pub fn parse_fleet_parent(value: Option<&Value>, file_path: &str) -> PortResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };
    if !nonblank(value) {
        return config_error(format!(
            "Invalid extends in {file_path}: expected a policy path or pinned remote reference."
        ));
    }
    Ok(Some(js_trim(value.as_str().unwrap_or("")).to_string()))
}

fn append_fleet_parent(
    output: &mut Map<String, Value>,
    value: Option<&Value>,
    file_path: &str,
) -> PortResult<()> {
    if let Some(parent) = parse_fleet_parent(value, file_path)? {
        output.insert("extends".into(), Value::String(parent));
    }
    Ok(())
}

pub fn policy_object(
    value: &Value,
    keys: &[&str],
    location: &str,
) -> PortResult<Map<String, Value>> {
    let Some(object) = value
        .as_object()
        .filter(|_| js_non_finite_text(value).is_none())
    else {
        return config_error(format!("Invalid policy at {location}: expected an object."));
    };
    if let Some(unknown) = object.keys().find(|key| !keys.contains(&key.as_str())) {
        return config_error(format!("Unknown policy key \"{unknown}\" at {location}."));
    }
    Ok(object.clone())
}

pub fn valid_policy_scope(value: &Value) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    let valid_key = |key: &str| match object.get(key) {
        None => true,
        Some(value) => nonblank(value),
    };
    valid_key("path") && valid_key("ecosystem")
}

fn validate_policy_rule_value(value: &Value, location: &str) -> PortResult<Map<String, Value>> {
    let keys = [
        "id",
        "days-left",
        "after-eol",
        "severity",
        "ecosystem",
        "path",
        "minimum-prediction-confidence",
    ];
    let rule = policy_object(value, &keys, location)?;
    let id = rule.get("id").and_then(Value::as_str);
    let id_valid = id.is_some_and(|id| {
        let mut characters = id.chars();
        matches!(characters.next(), Some(character) if character.is_ascii_alphanumeric())
            && characters.all(|character| {
                character.is_ascii_alphanumeric() || character == '_' || character == '-'
            })
    });
    if !id_valid {
        return config_error(format!(
            "Invalid policy rule id at {location}: use letters, digits, underscores or hyphens."
        ));
    }
    if !valid_policy_scope(&Value::Object(rule.clone())) || rule.len() == 1 {
        return config_error(format!(
            "Invalid policy rule at {location}: at least one valid condition is required."
        ));
    }
    if let Some(days) = rule.get("days-left") {
        let valid = days.as_f64().is_some_and(|number| {
            number.is_finite() && number.fract() == 0.0 && (0.0..=3650.0).contains(&number)
        });
        if !valid {
            return config_error(format!(
                "Invalid policy days-left at {location}: use a whole number from 0 to 3650."
            ));
        }
    }
    if let Some(after) = rule.get("after-eol")
        && !after.is_boolean()
    {
        return config_error(format!(
            "Invalid policy after-eol at {location}: expected a boolean."
        ));
    }
    if let Some(severity) = rule.get("severity")
        && !severity
            .as_str()
            .is_some_and(|text| SEVERITY_VALUES.contains(&text))
    {
        return config_error(format!("Invalid policy severity at {location}."));
    }
    if let Some(confidence) = rule.get("minimum-prediction-confidence")
        && !confidence
            .as_str()
            .is_some_and(|text| PREDICTION_CONFIDENCE_VALUES.contains(&text))
    {
        return config_error(format!(
            "Invalid policy minimum-prediction-confidence at {location}: use low, medium, or high."
        ));
    }
    Ok(rule)
}

pub fn parse_policy_rule(value: &Value, location: &str) -> PortResult<PolicyRule> {
    let rule = validate_policy_rule_value(value, location)?;
    serde_json::from_value(Value::Object(rule)).map_err(|error| config_error_new(error.to_string()))
}

fn validate_policy_exception_value(
    value: &Value,
    location: &str,
) -> PortResult<Map<String, Value>> {
    let item = policy_object(
        value,
        &["path", "ecosystem", "reason", "expires", "owner"],
        location,
    )?;
    let object = Value::Object(item.clone());
    let has_scope = item.contains_key("path") || item.contains_key("ecosystem");
    if !valid_policy_scope(&object) || !has_scope {
        return config_error(format!(
            "Invalid policy exception at {location}: a path or ecosystem is required."
        ));
    }
    if let Some(owner) = item.get("owner")
        && !nonblank(owner)
    {
        return config_error(format!("Invalid policy exception owner at {location}."));
    }
    let reason_ok = item.get("reason").is_some_and(nonblank);
    let expires_ok = item
        .get("expires")
        .and_then(Value::as_str)
        .is_some_and(is_iso_date);
    if !reason_ok || !expires_ok {
        return config_error(format!(
            "Invalid policy exception at {location}: a reason and expiry date (YYYY-MM-DD) are required."
        ));
    }
    Ok(item)
}

pub fn parse_policy_exception(value: &Value, location: &str) -> PortResult<PolicyException> {
    let item = validate_policy_exception_value(value, location)?;
    serde_json::from_value(Value::Object(item)).map_err(|error| config_error_new(error.to_string()))
}

pub fn parse_policy(value: Option<&Value>, file_path: &str) -> PortResult<Option<Value>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let config = policy_object(value, &["rules", "exceptions"], file_path)?;
    let Some(rules) = config.get("rules").and_then(Value::as_array) else {
        return config_error(format!(
            "Invalid policy rules in {file_path}: expected a nonempty array."
        ));
    };
    if rules.is_empty() {
        return config_error(format!(
            "Invalid policy rules in {file_path}: expected a nonempty array."
        ));
    }
    if let Some(exceptions) = config.get("exceptions")
        && !exceptions.is_array()
    {
        return config_error(format!(
            "Invalid policy exceptions in {file_path}: expected an array."
        ));
    }
    let mut parsed_rules = Vec::with_capacity(rules.len());
    for (index, rule) in rules.iter().enumerate() {
        let location = format!("{file_path} policy.rules[{index}]");
        parsed_rules.push(Value::Object(validate_policy_rule_value(rule, &location)?));
    }
    let mut policy = Map::new();
    policy.insert("rules".into(), Value::Array(parsed_rules));
    if let Some(exceptions) = config.get("exceptions").and_then(Value::as_array) {
        let mut parsed = Vec::with_capacity(exceptions.len());
        for (index, exception) in exceptions.iter().enumerate() {
            let location = format!("{file_path} policy.exceptions[{index}]");
            parsed.push(Value::Object(validate_policy_exception_value(
                exception, &location,
            )?));
        }
        policy.insert("exceptions".into(), Value::Array(parsed));
    }
    Ok(Some(Value::Object(policy)))
}

fn append_policy(
    output: &mut Map<String, Value>,
    value: Option<&Value>,
    file_path: &str,
) -> PortResult<()> {
    if let Some(policy) = parse_policy(value, file_path)? {
        output.insert("policy".into(), policy);
    }
    Ok(())
}

pub fn parse_fail_on(raw: &Value, file_path: &str) -> PortResult<Option<Value>> {
    if raw.is_null() {
        return Ok(None);
    }
    let valid = raw
        .as_str()
        .is_some_and(|text| text == "none" || SEVERITY_VALUES.contains(&text));
    if !valid {
        let rendered = js_string_value(raw)?;
        return config_error(format!(
            "Invalid severity for fail-on in {file_path}: \"{rendered}\" (expected none, info, low, medium, high, critical)."
        ));
    }
    Ok(Some(raw.clone()))
}

fn js_string_value(value: &Value) -> PortResult<String> {
    if let Some(label) = js_non_finite_text(value) {
        return Ok(label.to_string());
    }
    match value {
        Value::String(text) => Ok(text.clone()),
        Value::Null => Ok("null".into()),
        Value::Bool(value) => Ok(value.to_string()),
        Value::Number(number) => Ok(number
            .as_f64()
            .map(crate::port::offing_error::js_number_to_string)
            .unwrap_or_else(|| number.to_string())),
        Value::Array(items) => {
            let mut rendered = String::new();
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    rendered.push(',');
                }
                if !item.is_null() {
                    rendered.push_str(&js_string_value(item)?);
                }
            }
            Ok(rendered)
        }
        Value::Object(object) => {
            if object.contains_key("toString") {
                return Err(PortError {
                    name: "TypeError".into(),
                    message: "Cannot convert object to primitive value".into(),
                    code: None,
                });
            }
            Ok("[object Object]".into())
        }
    }
}

pub fn parse_data_version(raw: &Value, file_path: &str) -> PortResult<Option<String>> {
    if raw.is_null() {
        return Ok(None);
    }
    let Some(text) = raw.as_str() else {
        return config_error(format!(
            "Invalid data-version in {file_path}: expected non-empty string."
        ));
    };
    if js_trim(text).is_empty() {
        return config_error(format!(
            "Invalid data-version in {file_path}: expected non-empty string."
        ));
    }
    Ok(Some(js_trim(text).to_string()))
}

#[derive(Clone, Copy)]
pub enum Problems {
    Ignore,
    Baseline,
    AutoMerge,
}

impl Problems {
    fn empty_path(self, file_path: &str) -> String {
        match self {
            Problems::Ignore => format!("Invalid ignore path in {file_path}: cannot be empty."),
            Problems::Baseline => format!("Invalid baseline path in {file_path}: cannot be empty."),
            Problems::AutoMerge => {
                format!("Invalid autoMerge in {file_path}: a fixer id cannot be empty.")
            }
        }
    }

    fn bad_item(self, file_path: &str) -> String {
        match self {
            Problems::Ignore => {
                format!("Invalid ignore in {file_path}: expected array of non-empty strings.")
            }
            Problems::Baseline => {
                format!("Invalid baseline in {file_path}: expected array of non-empty file paths.")
            }
            Problems::AutoMerge => {
                format!("Invalid autoMerge in {file_path}: expected array of non-empty fixer ids.")
            }
        }
    }

    fn bad_shape(self, file_path: &str) -> String {
        match self {
            Problems::Ignore => {
                format!("Invalid ignore in {file_path}: expected string or array of strings.")
            }
            Problems::Baseline => {
                format!(
                    "Invalid baseline in {file_path}: expected file path or array of file paths."
                )
            }
            Problems::AutoMerge => {
                format!(
                    "Invalid autoMerge in {file_path}: expected a fixer id or an array of fixer ids."
                )
            }
        }
    }
}

pub fn parse_path_list(
    raw: Option<&Value>,
    file_path: &str,
    problems: Problems,
) -> PortResult<Option<Vec<String>>> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    if let Some(text) = raw.as_str() {
        if js_trim(text).is_empty() {
            return config_error(problems.empty_path(file_path));
        }
        return Ok(Some(vec![js_trim(text).to_string()]));
    }
    let Some(items) = raw.as_array() else {
        return config_error(problems.bad_shape(file_path));
    };
    if items
        .iter()
        .any(|item| item.as_str().is_none_or(|text| js_trim(text).is_empty()))
    {
        return config_error(problems.bad_item(file_path));
    }
    Ok(Some(
        items
            .iter()
            .map(|item| js_trim(item.as_str().unwrap_or("")).to_string())
            .collect(),
    ))
}

fn parse_path_list_optional(
    raw: Option<&Value>,
    file_path: &str,
    problems: Problems,
) -> PortResult<Option<Vec<String>>> {
    parse_path_list(raw, file_path, problems)
}

pub fn parse_auto_merge(value: Option<&Value>, file_path: &str) -> PortResult<Option<Vec<String>>> {
    parse_path_list(value, file_path, Problems::AutoMerge)
}

pub fn find_config_file(start_dir: &str) -> Option<String> {
    let mut current = js_resolve(&[start_dir]);
    loop {
        let candidate = js_join(&[&current, CONFIG_FILE_NAME]);
        if std::fs::metadata(&candidate).is_ok_and(|info| info.is_file()) {
            return Some(candidate);
        }
        let git_dir = js_join(&[&current, ".git"]);
        if let Ok(info) = std::fs::metadata(&git_dir)
            && (info.is_dir() || info.is_file())
        {
            break;
        }
        let parent = std::path::Path::new(&current)
            .parent()
            .map(|path| path.to_string_lossy().into_owned());
        match parent {
            Some(parent) if parent != current => {
                current = if parent.is_empty() {
                    "/".into()
                } else {
                    parent
                }
            }
            _ => break,
        }
    }
    None
}

fn dirname(path: &str) -> String {
    Path::new(path)
        .parent()
        .map(|parent| {
            let text = parent.to_string_lossy().into_owned();
            if text.is_empty() { "/".into() } else { text }
        })
        .unwrap_or_else(|| "/".into())
}

pub fn load_config(target_path: Option<&str>) -> PortResult<Option<Value>> {
    let start_dir = match target_path {
        Some(path) if !path.is_empty() => js_resolve(&[path]),
        _ => std::env::current_dir()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_else(|_| "/".into()),
    };
    let metadata = match std::fs::metadata(&start_dir) {
        Ok(metadata) => metadata,
        Err(_) => return Ok(None),
    };
    let config_path = if metadata.is_file() {
        let basename = Path::new(&start_dir)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if basename == CONFIG_FILE_NAME {
            Some(start_dir.clone())
        } else {
            find_config_file(&dirname(&start_dir))
        }
    } else {
        find_config_file(&start_dir)
    };
    let Some(config_path) = config_path else {
        return Ok(None);
    };
    let text = match std::fs::read(&config_path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => {
            let action = if error.kind() == std::io::ErrorKind::IsADirectory {
                "read"
            } else {
                "open"
            };
            return config_error(format!(
                "Cannot read config file at {config_path}: {}",
                node_fs_error(&error, action, &config_path).message
            ));
        }
    };
    let parsed: Value = match js_json_parse(&text) {
        Ok(value) => value,
        Err(error) => {
            return config_error(format!("Invalid JSON in {config_path}: {}", error.message));
        }
    };
    let validated = validate_config(&parsed, Some(&config_path))?;
    let Some(mut object) = validated.as_object().cloned() else {
        return Ok(None);
    };
    if let Some(baseline) = object.get("baseline").and_then(Value::as_array).cloned() {
        let config_dir = dirname(&config_path);
        let resolved = baseline
            .iter()
            .map(|item| Value::String(js_resolve(&[&config_dir, item.as_str().unwrap_or("")])))
            .collect();
        object.insert("baseline".into(), Value::Array(resolved));
    }
    object.insert("configPath".into(), Value::String(config_path));
    Ok(Some(Value::Object(object)))
}

pub fn escape_reg_exp(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    for character in text.chars() {
        if ".+^${}()|[]\\".contains(character) {
            output.push('\\');
        }
        output.push(character);
    }
    output
}

/// The regular expression source the TypeScript implementation builds for an ignore pattern.
fn pattern_to_regexp_raw(pattern: &str) -> String {
    let directory = pattern.ends_with('/');
    let body = if directory {
        &pattern[..pattern.len() - 1]
    } else {
        pattern
    };
    let anchored = body.starts_with('/') || body.contains('/');
    let trimmed = body.strip_prefix('/').unwrap_or(body);
    let segments: Vec<&str> = trimmed.split('/').collect();
    let mut source = String::new();
    for (index, segment) in segments.iter().enumerate() {
        let last = index == segments.len() - 1;
        if *segment == "**" {
            source.push_str(if last { ".*" } else { "(?:.*/)?" });
            continue;
        }
        for character in segment.chars() {
            if character == '*' {
                source.push_str("[^/]*");
            } else if character == '?' {
                source.push_str("[^/]");
            } else {
                if ".+^${}()|[]\\".contains(character) {
                    source.push('\\');
                }
                source.push(character);
            }
        }
        if !last {
            source.push('/');
        }
    }
    let covers = if directory {
        "/.*"
    } else if segments
        .last()
        .is_some_and(|segment| segment.contains('*') || segment.contains('?'))
    {
        ""
    } else {
        "(?:/.*)?"
    };
    format!(
        "^{}{}{}$",
        if anchored { "" } else { "(?:.*/)?" },
        source,
        covers
    )
}

/// The `RegExp.source` the TypeScript implementation produces: JavaScript escapes slashes outside classes.
pub fn pattern_to_regexp_source(pattern: &str) -> String {
    let raw = pattern_to_regexp_raw(pattern);
    let mut output = String::with_capacity(raw.len());
    let mut in_class = false;
    let mut escaped = false;
    for character in raw.chars() {
        if character == '/' && !in_class {
            output.push('\\');
        }
        match character {
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\u{2028}' => output.push_str("\\u2028"),
            '\u{2029}' => output.push_str("\\u2029"),
            other => output.push(other),
        }
        if !escaped {
            if character == '[' && !in_class {
                in_class = true;
            } else if character == ']' && in_class {
                in_class = false;
            }
        }
        escaped = character == '\\' && !escaped;
    }
    output
}

/// A compiled ignore pattern over JavaScript UTF-16 code units.
pub struct IgnorePattern {
    regex: Regex,
}

impl IgnorePattern {
    pub fn is_match(&self, text: &str) -> bool {
        self.regex.is_match(&mapped_units(text))
    }
}

pub fn pattern_to_reg_exp(pattern: &str) -> Result<IgnorePattern, regex::Error> {
    Ok(IgnorePattern {
        regex: Regex::new(&pattern_to_encoded_regexp(pattern))?,
    })
}

const MAPPED_UNIT_BASE: u32 = 0x10000;

fn mapped_unit(unit: u16) -> char {
    char::from_u32(MAPPED_UNIT_BASE + unit as u32).unwrap_or('\u{FFFD}')
}

fn mapped_units(text: &str) -> String {
    js_text_units(text).into_iter().map(mapped_unit).collect()
}

fn pattern_to_encoded_regexp(pattern: &str) -> String {
    let line_terminators: String = [10u16, 13, 0x2028, 0x2029]
        .into_iter()
        .map(mapped_unit)
        .collect();
    let slash_unit = u16::from(b'/');
    let slash = mapped_unit(slash_unit);
    let star_unit = u16::from(b'*');
    let question_unit = u16::from(b'?');
    let units = js_text_units(pattern);
    let directory = units.last() == Some(&slash_unit);
    let body: &[u16] = if directory {
        &units[..units.len() - 1]
    } else {
        &units
    };
    let anchored = body.first() == Some(&slash_unit) || body.contains(&slash_unit);
    let trimmed: &[u16] = if body.first() == Some(&slash_unit) {
        &body[1..]
    } else {
        body
    };
    let mut segments: Vec<&[u16]> = Vec::new();
    let mut start = 0usize;
    for (index, unit) in trimmed.iter().enumerate() {
        if *unit == slash_unit {
            segments.push(&trimmed[start..index]);
            start = index + 1;
        }
    }
    segments.push(&trimmed[start..]);
    let not_line = format!("[^{line_terminators}]");
    let not_slash = format!("[^{slash}]");
    let any_path = format!("(?:{not_line}*{slash})?");
    let mut source = String::new();
    if !anchored {
        source.push_str(&any_path);
    }
    for (index, segment) in segments.iter().enumerate() {
        let last = index == segments.len() - 1;
        if segment.len() == 2 && segment[0] == star_unit && segment[1] == star_unit {
            if last {
                source.push_str(&format!("{not_line}*"));
            } else {
                source.push_str(&any_path);
            }
            continue;
        }
        for unit in *segment {
            if *unit == star_unit {
                source.push_str(&format!("{not_slash}*"));
            } else if *unit == question_unit {
                source.push_str(&not_slash);
            } else {
                source.push(mapped_unit(*unit));
            }
        }
        if !last {
            source.push(slash);
        }
    }
    let covers = if directory {
        format!("{slash}{not_line}*")
    } else if segments.last().is_some_and(|segment| {
        segment
            .iter()
            .any(|unit| *unit == star_unit || *unit == question_unit)
    }) {
        String::new()
    } else {
        format!("(?:{slash}{not_line}*)?")
    };
    format!("^{source}{covers}$")
}

pub fn matches_ignore_pattern(patterns: &[String], file_path: &str) -> bool {
    let clean: Vec<&str> = patterns
        .iter()
        .map(String::as_str)
        .filter(|pattern| !js_trim(pattern).is_empty())
        .collect();
    if clean.is_empty() {
        return false;
    }
    let normalized = normalize_ignored_path(file_path);
    clean.iter().any(|pattern| {
        pattern_to_reg_exp(pattern)
            .map(|regex| regex.is_match(&normalized))
            .unwrap_or(false)
    })
}

fn normalize_ignored_path(path: &str) -> String {
    let replaced = path.replace('\\', "/");
    if let Some(rest) = replaced.strip_prefix("./") {
        rest.to_string()
    } else if let Some(rest) = replaced.strip_prefix('/') {
        rest.to_string()
    } else {
        replaced
    }
}

/// Filters out findings and coverage paths that match any ignore pattern.
pub fn apply_ignore(
    result: &crate::types::ScanResult,
    patterns: &[String],
) -> crate::types::ScanResult {
    let clean: Vec<String> = patterns
        .iter()
        .filter(|pattern| !js_trim(pattern).is_empty())
        .cloned()
        .collect();
    if clean.is_empty() {
        return result.clone();
    }
    let is_ignored = |path: &str| matches_ignore_pattern(&clean, path);
    let mut filtered = result.clone();
    filtered
        .findings
        .retain(|finding| !is_ignored(&finding.location.path));
    if let Some(coverage) = filtered.coverage.as_mut() {
        coverage.files_read.retain(|path| !is_ignored(path));
        coverage.unsupported_files.retain(|path| !is_ignored(path));
    }
    if let Some(incompatibilities) = result.incompatibilities.as_ref() {
        let kept = incompatibilities
            .iter()
            .filter(|item| {
                !is_ignored(&item.subject.location.path)
                    && !is_ignored(&item.requires.location.path)
            })
            .cloned()
            .collect();
        filtered.incompatibilities = Some(kept);
    }
    filtered
}
