//! Port of `src/campaign-board/model.ts`.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Datelike, SecondsFormat, Utc};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::port::fleet_forecast::model::repository_key;
use crate::port::required::CoreResult;

fn string_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn identifier(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}

fn is_complete(status: &str) -> bool {
    status == "merged" || status == "cancelled"
}

fn progress(rows: &[Value]) -> Value {
    serde_json::json!({
        "total": rows.len(),
        "complete": rows.iter().filter(|row| is_complete(string_field(row, "status"))).count(),
        "merged": rows.iter().filter(|row| string_field(row, "status") == "merged").count(),
        "awaitingReview": rows.iter().filter(|row| string_field(row, "status") == "review").count(),
    })
}

fn compare(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

fn owner_progress(repositories: &[Value]) -> Vec<Value> {
    let mut order: Vec<Option<String>> = Vec::new();
    let mut groups: HashMap<Option<String>, Vec<Value>> = HashMap::new();
    for repository in repositories {
        let owners: Vec<String> = repository
            .get("owners")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|owner| owner.as_str().map(str::to_owned))
            .collect();
        let keys: Vec<Option<String>> = if owners.is_empty() {
            vec![None]
        } else {
            let mut seen = HashSet::new();
            owners
                .into_iter()
                .filter(|owner| seen.insert(owner.clone()))
                .map(Some)
                .collect()
        };
        for key in keys {
            if !groups.contains_key(&key) {
                order.push(key.clone());
            }
            groups.entry(key).or_default().push(repository.clone());
        }
    }
    order.sort_by(|left, right| {
        compare(
            left.as_deref().unwrap_or(""),
            right.as_deref().unwrap_or(""),
        )
    });
    order
        .into_iter()
        .map(|key| {
            let rows = groups.get(&key).cloned().unwrap_or_default();
            let mut object = Map::new();
            object.insert(
                "id".into(),
                Value::String(match &key {
                    None => "unassigned".into(),
                    Some(owner) => identifier(owner),
                }),
            );
            object.insert(
                "owner".into(),
                Value::String(key.clone().unwrap_or_else(|| "Unassigned".into())),
            );
            if let Value::Object(progress) = progress(&rows) {
                object.extend(progress);
            }
            Value::Object(object)
        })
        .collect()
}

fn batch_status(start: Option<&str>, end: Option<&str>) -> &'static str {
    if end.is_some() {
        "completed"
    } else if start.is_some() {
        "incomplete"
    } else {
        "queued"
    }
}

fn batch_activity(rows: &[Value]) -> Vec<Value> {
    let mut order: Vec<i64> = Vec::new();
    let mut groups: HashMap<i64, Vec<Value>> = HashMap::new();
    for row in rows {
        let batch = row.get("batch").and_then(Value::as_i64).unwrap_or(0);
        if !groups.contains_key(&batch) {
            order.push(batch);
        }
        groups.entry(batch).or_default().push(row.clone());
    }
    order
        .into_iter()
        .map(|batch| {
            let repositories = groups.get(&batch).cloned().unwrap_or_default();
            let mut start: Option<String> = None;
            let mut latest: Option<String> = None;
            for repository in &repositories {
                let transitions = repository
                    .get("transitions")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let first = transitions
                    .first()
                    .and_then(|entry| entry.get("at"))
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let last = transitions
                    .last()
                    .and_then(|entry| entry.get("at"))
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                if let Some(first) = first
                    && start.as_ref().is_none_or(|current| first < *current)
                {
                    start = Some(first);
                }
                if let Some(last) = last
                    && latest.as_ref().is_none_or(|current| last > *current)
                {
                    latest = Some(last);
                }
            }
            let all_complete = repositories
                .iter()
                .all(|repository| is_complete(string_field(repository, "status")));
            let end = if all_complete { latest.clone() } else { None };
            serde_json::json!({
                "id": format!("batch-{batch}"),
                "label": format!("Batch {batch}"),
                "start": start,
                "end": end,
                "status": batch_status(start.as_deref(), end.as_deref()),
            })
        })
        .collect()
}

fn parse_time(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|value| value.with_timezone(&Utc))
}

fn projection(ends: &[String], remaining: i64, observed_at: &str) -> Value {
    let first = ends.first();
    let last = ends.last();
    let mean_interval_ms = match (first, last) {
        (Some(first), Some(last)) if ends.len() >= 2 => {
            let first_ms = parse_time(first).map(|time| time.timestamp_millis());
            let last_ms = parse_time(last).map(|time| time.timestamp_millis());
            match (first_ms, last_ms) {
                (Some(first_ms), Some(last_ms)) => {
                    Some((last_ms - first_ms) as f64 / (ends.len() - 1) as f64)
                }
                _ => None,
            }
        }
        _ => None,
    };
    let projected_finish = match (remaining > 0, mean_interval_ms, parse_time(observed_at)) {
        (true, Some(interval), Some(observed)) if interval > 0.0 => {
            let estimate_ms =
                observed.timestamp_millis() + (remaining as f64 * interval).ceil() as i64;
            DateTime::<Utc>::from_timestamp_millis(estimate_ms)
                .filter(|time| time.year() <= 9999)
                .map(|time| time.to_rfc3339_opts(SecondsFormat::Millis, true))
        }
        _ => None,
    };
    serde_json::json!({
        "completedBatches": ends.len(),
        "remainingBatches": remaining,
        "meanIntervalMs": mean_interval_ms
            .map(velella_ebb::validate::js::number)
            .unwrap_or(Value::Null),
        "projectedFinish": projected_finish,
    })
}

/// ```typescript
/// campaignBoard(state: CampaignState)
/// ```
pub fn campaign_board(state: &Value) -> CoreResult<Value> {
    let rows = state
        .get("repositories")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let activity = batch_activity(&rows);
    let mut completed: Vec<String> = activity
        .iter()
        .filter_map(|entry| entry.get("end").and_then(Value::as_str).map(str::to_owned))
        .collect();
    completed.sort_by(|left, right| compare(left, right));
    let as_of = string_field(state, "asOf");
    let mut observed_at = format!("{as_of}T00:00:00.000Z");
    for row in &rows {
        if let Some(latest) = row
            .get("transitions")
            .and_then(Value::as_array)
            .and_then(|items| items.last())
            .and_then(|entry| entry.get("at"))
            .and_then(Value::as_str)
            .map(str::to_owned)
            && latest > observed_at
        {
            observed_at = latest;
        }
    }
    let repositories: Vec<Value> = rows
        .iter()
        .map(|row| {
            let host = string_field(row, "host");
            let name = string_field(row, "name");
            let owners: Vec<String> = row
                .get("owners")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|owner| owner.as_str().map(str::to_owned))
                .collect();
            let owners_text = if owners.is_empty() {
                "Unassigned".to_owned()
            } else {
                let mut seen = HashSet::new();
                let mut unique: Vec<String> = owners
                    .into_iter()
                    .filter(|owner| seen.insert(owner.clone()))
                    .collect();
                unique.sort_by(|left, right| compare(left, right));
                unique.join(", ")
            };
            serde_json::json!({
                "id": identifier(&repository_key(host, name)),
                "repository": format!("{host}/{name}"),
                "batch": row.get("batch").cloned().unwrap_or(Value::Null),
                "owners": owners_text,
                "status": row.get("status").cloned().unwrap_or(Value::Null),
                "commit": row.get("commit").cloned().unwrap_or(Value::Null),
                "deadline": row.get("deadline").cloned().unwrap_or(Value::Null),
            })
        })
        .collect();
    let activity_with_start: Vec<Value> = activity
        .iter()
        .filter(|entry| {
            entry
                .get("start")
                .is_some_and(|value| !value.is_null() && value != &Value::String(String::new()))
        })
        .cloned()
        .collect();
    let remaining = activity.len() as i64 - completed.len() as i64;
    let mut summary = Map::new();
    summary.insert("id".into(), state.get("id").cloned().unwrap_or(Value::Null));
    summary.insert("asOf".into(), Value::String(as_of.to_owned()));
    summary.insert("observedAt".into(), Value::String(observed_at.clone()));
    summary.insert(
        "omitted".into(),
        Value::from(
            state
                .get("omissions")
                .and_then(Value::as_array)
                .map_or(0, Vec::len),
        ),
    );
    if let Value::Object(progress) = progress(&rows) {
        summary.extend(progress);
    }
    if let Value::Object(projection) = projection(&completed, remaining, &observed_at) {
        summary.extend(projection);
    }
    Ok(serde_json::json!({
        "repositories": repositories,
        "owners": owner_progress(&rows),
        "activity": activity_with_start,
        "summary": summary,
    }))
}
