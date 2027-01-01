//! Port of `src/fleet-forecast/model.ts`.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};

use crate::port::required::{CoreResult, JsError};
use velella_ebb::validate::js::number as js_number_value;

pub const HORIZONS: [u32; 3] = [3, 6, 12];
pub const CHANGE_KINDS: [&str; 3] = ["new", "closer", "fixed"];
pub const UNOWNED: &str = "unowned";

fn string_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn js_cmp(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

fn order(left: &str, right: &str) -> Ordering {
    js_cmp(left, right)
}

pub fn repository_key(host: &str, repository: &str) -> String {
    serde_json::to_string(&Value::Array(vec![
        Value::String(host.to_owned()),
        Value::String(repository.to_owned()),
    ]))
    .unwrap_or_default()
}

fn field_json(value: Option<&Value>) -> Value {
    match value {
        None => Value::Null,
        Some(Value::Number(number)) => {
            if let Some(float) = number.as_f64() {
                js_number_value(float)
            } else {
                Value::Number(number.clone())
            }
        }
        Some(other) => other.clone(),
    }
}

pub fn observation_key(host: &str, repository: &str, observation: &Value) -> String {
    let location = observation.get("location").unwrap_or(&Value::Null);
    serde_json::to_string(&Value::Array(vec![
        Value::String(host.to_owned()),
        Value::String(repository.to_owned()),
        field_json(observation.get("ruleId")),
        field_json(location.get("path")),
        field_json(location.get("line")),
        field_json(location.get("column")),
        field_json(location.get("jsonPointer")),
    ]))
    .unwrap_or_default()
}

fn item_key(item: &Value) -> String {
    observation_key(
        string_field(item, "host"),
        string_field(item, "repository"),
        item,
    )
}

fn count_coverage(classified: usize, no_data: usize) -> Value {
    let total = classified + no_data;
    let share = if total == 0 {
        Value::Null
    } else {
        Value::from(no_data as f64 / total as f64)
    };
    serde_json::json!({
        "classified": js_number_value(classified as f64),
        "noData": js_number_value(no_data as f64),
        "share": share,
    })
}

fn grouped(name: &str, today: &str, evidence: &Value, items: Vec<Value>) -> CoreResult<Value> {
    let findings_len = evidence
        .get("findings")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let no_data_len = evidence
        .get("noData")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let mut buckets = Vec::new();
    for months in HORIZONS {
        let until =
            velella_ebb::forecast::add_months(today, f64::from(months)).map_err(|error| {
                JsError::new("EbbError", error.message).with_code(error.code.as_str())
            })?;
        buckets.push((
            months,
            until,
            Value::Array(items.clone()),
            Vec::<Value>::new(),
        ));
    }
    let mut bucket_items: Vec<Vec<Value>> = vec![Vec::new(); HORIZONS.len()];
    for item in items {
        let deadline = string_field(&item, "deadline");
        if deadline >= today
            && let Some(index) = buckets
                .iter()
                .position(|(_, until, _, _)| deadline <= until.as_str())
        {
            bucket_items[index].push(item);
        }
    }
    let buckets_value: Vec<Value> = HORIZONS
        .iter()
        .enumerate()
        .map(|(index, months)| {
            let until = &buckets[index].1;
            serde_json::json!({
                "months": js_number_value(f64::from(*months)),
                "until": until,
                "items": bucket_items[index],
            })
        })
        .collect();
    Ok(serde_json::json!({
        "name": name,
        "coverage": count_coverage(findings_len, no_data_len),
        "buckets": buckets_value,
    }))
}

fn dated_items(repository: &Value) -> Vec<Value> {
    let host = string_field(repository, "host");
    let repo = string_field(repository, "repository");
    let mut items = Vec::new();
    if let Some(findings) = repository
        .get("evidence")
        .and_then(|evidence| evidence.get("findings"))
        .and_then(Value::as_array)
    {
        for finding in findings {
            let Some(deadline) = finding.get("deadline").and_then(Value::as_str) else {
                continue;
            };
            let mut item = Map::new();
            item.insert("host".into(), Value::String(host.to_owned()));
            item.insert("repository".into(), Value::String(repo.to_owned()));
            item.insert("deadline".into(), Value::String(deadline.to_owned()));
            if let Some(object) = finding.as_object() {
                for (key, value) in object {
                    if key != "deadline" {
                        item.insert(key.clone(), value.clone());
                    }
                }
            }
            items.push(Value::Object(item));
        }
    }
    items.sort_by(|left, right| {
        order(
            string_field(left, "deadline"),
            string_field(right, "deadline"),
        )
        .then_with(|| order(&item_key(left), &item_key(right)))
    });
    items
}

fn sorted_items(mut items: Vec<Value>) -> Vec<Value> {
    items.sort_by(|left, right| {
        order(
            string_field(left, "deadline"),
            string_field(right, "deadline"),
        )
        .then_with(|| order(&item_key(left), &item_key(right)))
    });
    items
}

struct GroupInput {
    findings: Vec<Value>,
    no_data_items: Vec<Value>,
    items: Vec<Value>,
}

fn group_inputs(repositories: &[Value]) -> HashMap<String, GroupInput> {
    let mut owners: HashMap<String, GroupInput> = HashMap::new();
    let mut order_names: Vec<String> = Vec::new();
    let ensure =
        |owner: &str, owners: &mut HashMap<String, GroupInput>, order_names: &mut Vec<String>| {
            if !owners.contains_key(owner) {
                order_names.push(owner.to_owned());
            }
            owners
                .entry(owner.to_owned())
                .or_insert_with(|| GroupInput {
                    findings: Vec::new(),
                    no_data_items: Vec::new(),
                    items: Vec::new(),
                });
        };
    for repository in repositories {
        if let Some(findings) = repository
            .get("evidence")
            .and_then(|evidence| evidence.get("findings"))
            .and_then(Value::as_array)
        {
            for finding in findings {
                if let Some(owner_list) = finding.get("owners").and_then(Value::as_array) {
                    for owner in owner_list.iter().filter_map(Value::as_str) {
                        ensure(owner, &mut owners, &mut order_names);
                        owners
                            .get_mut(owner)
                            .unwrap()
                            .findings
                            .push(finding.clone());
                    }
                }
            }
        }
        if let Some(no_data_list) = repository
            .get("evidence")
            .and_then(|evidence| evidence.get("noData"))
            .and_then(Value::as_array)
        {
            for no_data in no_data_list {
                if let Some(owner_list) = no_data.as_array() {
                    for owner in owner_list.iter().filter_map(Value::as_str) {
                        ensure(owner, &mut owners, &mut order_names);
                        owners
                            .get_mut(owner)
                            .unwrap()
                            .no_data_items
                            .push(no_data.clone());
                    }
                }
            }
        }
        for item in dated_items(repository) {
            if let Some(owner_list) = item.get("owners").and_then(Value::as_array) {
                for owner in owner_list.iter().filter_map(Value::as_str) {
                    ensure(owner, &mut owners, &mut order_names);
                    owners.get_mut(owner).unwrap().items.push(item.clone());
                }
            }
        }
    }
    owners
}

/// ```typescript
/// buildFleetForecast(repositories: readonly ForecastRepository[], today: string): FleetForecast
/// ```
pub fn build_fleet_forecast(repositories: &[Value], today: &str) -> CoreResult<Value> {
    if !velella_ebb::registry::is_iso_date(&Value::String(today.to_owned())) {
        return Err(JsError::type_error(
            "--as-of (or --today) must be a date (YYYY-MM-DD).",
        ));
    }
    let mut sorted: Vec<Value> = repositories.to_vec();
    sorted.sort_by(|left, right| {
        order(
            &repository_key(string_field(left, "host"), string_field(left, "repository")),
            &repository_key(
                string_field(right, "host"),
                string_field(right, "repository"),
            ),
        )
    });
    let mut groups = group_inputs(&sorted);
    let mut names: Vec<String> = groups.keys().cloned().collect();
    names.sort_by(|left, right| order(left, right));
    let mut by_owner = Vec::new();
    for name in &names {
        let input = groups.remove(name).unwrap();
        let evidence = serde_json::json!({
            "findings": input.findings,
            "noData": input.no_data_items,
        });
        by_owner.push(grouped(name, today, &evidence, sorted_items(input.items))?);
    }
    let mut by_repository = Vec::new();
    let mut classified = 0usize;
    let mut no_data = 0usize;
    for repository in &sorted {
        let Some(evidence) = repository.get("evidence").filter(|value| !value.is_null()) else {
            continue;
        };
        let group = grouped(
            string_field(repository, "repository"),
            today,
            evidence,
            dated_items(repository),
        )?;
        if let Some(coverage) = group.get("coverage") {
            classified += coverage
                .get("classified")
                .and_then(Value::as_f64)
                .unwrap_or(0.0) as usize;
            no_data += coverage
                .get("noData")
                .and_then(Value::as_f64)
                .unwrap_or(0.0) as usize;
        }
        let mut object = group.as_object().cloned().unwrap_or_default();
        object.insert(
            "host".into(),
            Value::String(string_field(repository, "host").to_owned()),
        );
        by_repository.push(Value::Object(object));
    }
    let unavailable: Vec<Value> = sorted
        .iter()
        .filter(|repository| {
            repository
                .get("evidence")
                .is_none_or(|value| value.is_null())
        })
        .map(|repository| {
            serde_json::json!({
                "host": string_field(repository, "host"),
                "repository": string_field(repository, "repository"),
            })
        })
        .collect();
    Ok(serde_json::json!({
        "schemaVersion": "offing.fleet-forecast.v1",
        "today": today,
        "repositoryCount": js_number_value(sorted.len() as f64),
        "unavailable": unavailable,
        "coverage": count_coverage(classified, no_data),
        "byOwner": by_owner,
        "byRepository": by_repository,
    }))
}

fn bucket_index(forecast: &Value) -> HashMap<String, (u32, Value)> {
    let mut index = HashMap::new();
    if let Some(groups) = forecast.get("byRepository").and_then(Value::as_array) {
        for group in groups {
            if let Some(buckets) = group.get("buckets").and_then(Value::as_array) {
                for bucket in buckets {
                    let months = bucket.get("months").and_then(Value::as_u64).unwrap_or(0) as u32;
                    if let Some(items) = bucket.get("items").and_then(Value::as_array) {
                        for item in items {
                            index.insert(item_key(item), (months, item.clone()));
                        }
                    }
                }
            }
        }
    }
    index
}

/// ```typescript
/// compareFleetForecast(previous: FleetForecast, current: FleetForecast, observations: readonly ForecastRepository[]): FleetForecastChanges
/// ```
pub fn compare_fleet_forecast(previous: &Value, current: &Value, observations: &[Value]) -> Value {
    let before = bucket_index(previous);
    let after = bucket_index(current);
    let mut present: HashMap<String, HashSet<String>> = HashMap::new();
    for observation in observations {
        if let Some(evidence) = observation.get("evidence").filter(|value| !value.is_null()) {
            let host = string_field(observation, "host");
            let repository = string_field(observation, "repository");
            let key = repository_key(host, repository);
            let mut keys = HashSet::new();
            if let Some(findings) = evidence.get("findings").and_then(Value::as_array) {
                for finding in findings {
                    keys.insert(observation_key(host, repository, finding));
                }
            }
            present.insert(key, keys);
        }
    }
    let mut new_items = Vec::new();
    let mut closer = Vec::new();
    let mut fixed = Vec::new();
    for (key, (months, item)) in &after {
        match before.get(key) {
            None => new_items.push(item.clone()),
            Some((old_months, old)) => {
                if string_field(item, "deadline") < string_field(old, "deadline")
                    || *months < *old_months
                {
                    closer.push(item.clone());
                }
            }
        }
    }
    let current_today = string_field(current, "today");
    for (key, (_, item)) in &before {
        let repository_key_value =
            repository_key(string_field(item, "host"), string_field(item, "repository"));
        let has_key = present
            .get(&repository_key_value)
            .is_some_and(|keys| !keys.contains(key));
        if string_field(item, "deadline") >= current_today && has_key {
            fixed.push(item.clone());
        }
    }
    serde_json::json!({
        "new": sorted_items(new_items),
        "closer": sorted_items(closer),
        "fixed": sorted_items(fixed),
    })
}
