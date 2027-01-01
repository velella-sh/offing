//! Port of `src/fleet-forecast/render.ts`.

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::port::fleet_forecast::model::{CHANGE_KINDS, HORIZONS, UNOWNED, repository_key};
use crate::port::forecast_core::single_line;
use crate::port::forecast_ics::render_deadline_calendar;
use crate::port::reporters::shared::escape_markdown;
use crate::port::required::{CoreResult, js_number};

fn string_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn coverage_text(coverage: &Value) -> CoreResult<String> {
    let classified = coverage
        .get("classified")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let no_data = coverage
        .get("noData")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let percentage = match coverage.get("share") {
        Some(Value::Number(number)) => format!("{:.1}%", number.as_f64().unwrap_or(0.0) * 100.0),
        _ => "n/a".into(),
    };
    Ok(format!(
        "{} of {} references have no data ({percentage})",
        js_number(no_data),
        js_number(classified + no_data)
    ))
}

fn location_text(location: &Value) -> CoreResult<String> {
    let path = string_field(location, "path");
    Ok(match location.get("line") {
        Some(Value::Number(_)) => format!(
            "{}:{}",
            single_line(path)?,
            js_number(location.get("line").and_then(Value::as_f64).unwrap_or(0.0))
        ),
        _ => single_line(path)?,
    })
}

pub fn describe_item(item: &Value) -> CoreResult<String> {
    Ok(format!(
        "{}  {}  {}/{}",
        string_field(item, "deadline"),
        single_line(string_field(item, "ruleId"))?,
        single_line(string_field(item, "repository"))?,
        location_text(item.get("location").unwrap_or(&Value::Null))?
    ))
}

pub fn group_text(group: &Value, host: Option<&str>) -> CoreResult<Vec<String>> {
    let name = string_field(group, "name");
    let mut lines = vec![
        String::new(),
        match host {
            Some(host) => format!("{} ({})", single_line(name)?, single_line(host)?),
            None => single_line(name)?,
        },
        format!(
            "  {}",
            coverage_text(group.get("coverage").unwrap_or(&Value::Null))?
        ),
    ];
    if let Some(buckets) = group.get("buckets").and_then(Value::as_array) {
        for (index, bucket) in buckets.iter().enumerate() {
            let months = bucket.get("months").and_then(Value::as_u64).unwrap_or(0) as u32;
            let items = bucket
                .get("items")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let previous = if index == 0 {
                0
            } else {
                HORIZONS.get(index - 1).copied().unwrap_or(0)
            };
            lines.push(format!("  {previous}–{months} months: {}", items.len()));
            for item in &items {
                lines.push(format!("    {}", describe_item(item)?));
            }
        }
    }
    Ok(lines)
}

/// ```typescript
/// renderFleetForecastText(forecast: FleetForecast, by: FleetForecastGrouping): string
/// ```
pub fn render_fleet_forecast_text(forecast: &Value, by: &str) -> CoreResult<String> {
    let groups: Vec<String> = if by == "owner" {
        let mut lines = Vec::new();
        for group in forecast
            .get("byOwner")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            lines.extend(group_text(&group, None)?);
        }
        lines
    } else {
        let mut lines = Vec::new();
        for group in forecast
            .get("byRepository")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            let host = string_field(&group, "host");
            lines.extend(group_text(&group, Some(host))?);
        }
        lines
    };
    let unavailable = forecast
        .get("unavailable")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let repository_count = forecast
        .get("repositoryCount")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let mut lines = vec![
        format!(
            "Offing fleet forecast as of {} (by {by})",
            string_field(forecast, "today")
        ),
        format!(
            "{} repositories in scope, {unavailable} without scan evidence",
            js_number(repository_count)
        ),
        coverage_text(forecast.get("coverage").unwrap_or(&Value::Null))?,
    ];
    lines.extend(groups);
    if let Some(changes) = forecast.get("changes").filter(|value| !value.is_null()) {
        for label in CHANGE_KINDS {
            let items = changes
                .get(label)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            lines.push(String::new());
            lines.push(format!("{label}: {}", items.len()));
            for item in &items {
                lines.push(format!("  {}", describe_item(item)?));
            }
        }
    }
    Ok(lines.join("\n"))
}

/// ```typescript
/// renderFleetForecastCard(forecast: FleetForecast, theme: CardTheme): string
/// ```
pub fn render_fleet_forecast_card(forecast: &Value, theme: &str) -> CoreResult<String> {
    let (bg, fg, muted, accent) = if theme == "dark" {
        ("#111827", "#F9FAFB", "#CBD5E1", "#93C5FD")
    } else {
        ("#F8FAFC", "#172554", "#334155", "#1D4ED8")
    };
    let mut counts: HashMap<u32, HashSet<String>> = HORIZONS
        .iter()
        .map(|months| (*months, HashSet::new()))
        .collect();
    let mut nearest: Option<String> = None;
    for group in forecast
        .get("byRepository")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let host = string_field(&group, "host");
        let name = string_field(&group, "name");
        for bucket in group
            .get("buckets")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            let months = bucket.get("months").and_then(Value::as_u64).unwrap_or(0) as u32;
            let items = bucket
                .get("items")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if !items.is_empty() {
                counts
                    .entry(months)
                    .or_default()
                    .insert(repository_key(host, name));
            }
            for item in &items {
                let deadline = string_field(item, "deadline").to_owned();
                if nearest.as_ref().is_none_or(|current| deadline < *current) {
                    nearest = Some(deadline);
                }
            }
        }
    }
    let teams = forecast
        .get("byOwner")
        .and_then(Value::as_array)
        .map(|groups| {
            groups
                .iter()
                .filter(|group| string_field(group, "name") != UNOWNED)
                .count()
        })
        .unwrap_or(0);
    let repository_count = js_number(
        forecast
            .get("repositoryCount")
            .and_then(Value::as_f64)
            .unwrap_or(0.0),
    );
    let today = string_field(forecast, "today");
    let subtitle = format!("{teams} owners · {repository_count} repositories · as of {today}");
    let nearest_text = format!(
        "Nearest deadline: {}",
        nearest.as_deref().unwrap_or("none in the forecast")
    );
    let mut lines = vec![
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 640 232\" role=\"img\" aria-labelledby=\"title description\">".to_owned(),
        "  <title id=\"title\">Offing fleet forecast</title>".into(),
        format!("  <desc id=\"description\">{subtitle}. {nearest_text}.</desc>"),
        format!("  <rect width=\"640\" height=\"232\" rx=\"18\" fill=\"{bg}\"/>"),
        format!("  <g font-family=\"system-ui,sans-serif\" fill=\"{fg}\">"),
        "    <text x=\"32\" y=\"49\" font-size=\"28\" font-weight=\"700\">Offing fleet forecast</text>".into(),
        format!("    <text x=\"32\" y=\"77\" font-size=\"14\" fill=\"{muted}\">{subtitle}</text>"),
    ];
    for (index, months) in HORIZONS.iter().enumerate() {
        let x = 32 + index * 198;
        let count = counts.get(months).map_or(0, HashSet::len);
        let previous = if index == 0 { 0 } else { HORIZONS[index - 1] };
        lines.push(format!(
            "    <text x=\"{x}\" y=\"132\" font-size=\"36\" font-weight=\"700\" fill=\"{accent}\">{count}</text>"
        ));
        lines.push(format!(
            "    <text x=\"{x}\" y=\"158\" font-size=\"14\" fill=\"{muted}\">repos · {previous}–{months} months</text>"
        ));
    }
    lines.push(format!(
        "    <text x=\"32\" y=\"198\" font-size=\"16\" font-weight=\"600\">{nearest_text}</text>"
    ));
    lines.push("  </g>".into());
    lines.push("</svg>".into());
    Ok(lines.join("\n"))
}

/// ```typescript
/// ownerId(owner: string): string
/// ```
pub fn owner_id(owner: &str) -> String {
    format!("{:x}", Sha256::digest(owner.as_bytes()))
}

/// ```typescript
/// ownerFile(owner: string, suffix: "ics" | "md"): string
/// ```
pub fn owner_file(owner: &str, suffix: &str) -> String {
    let lower = owner.to_lowercase();
    let mut slug = String::new();
    let mut in_separator = false;
    for character in lower.chars() {
        if character.is_ascii_lowercase() || character.is_ascii_digit() {
            slug.push(character);
            in_separator = false;
        } else if !in_separator {
            slug.push('-');
            in_separator = true;
        }
    }
    let slug = slug.trim_matches('-').chars().take(40).collect::<String>();
    let slug = if slug.is_empty() {
        "owner".into()
    } else {
        slug
    };
    let id = owner_id(owner);
    format!("owner-{slug}-{}.{suffix}", &id[..16])
}

pub fn calendar_deadlines(group: &Value) -> CoreResult<Vec<Value>> {
    let mut by_date: Vec<(String, Vec<Value>)> = Vec::new();
    if let Some(buckets) = group.get("buckets").and_then(Value::as_array) {
        for bucket in buckets {
            if let Some(items) = bucket.get("items").and_then(Value::as_array) {
                for item in items {
                    let deadline = string_field(item, "deadline").to_owned();
                    if let Some((_, list)) = by_date.iter_mut().find(|(date, _)| *date == deadline)
                    {
                        list.push(item.clone());
                    } else {
                        by_date.push((deadline, vec![item.clone()]));
                    }
                }
            }
        }
    }
    let name = string_field(group, "name");
    let id = owner_id(name);
    let mut deadlines = Vec::new();
    for (date, items) in by_date {
        let mut description_lines = vec![format!("Owner: {name}")];
        for item in &items {
            description_lines.push(describe_item(item)?);
        }
        deadlines.push(serde_json::json!({
            "uid": format!("{date}-{id}@offing"),
            "date": date,
            "title": format!("Offing lifecycle deadline ({} findings)", items.len()),
            "description": description_lines.join("\n"),
        }));
    }
    Ok(deadlines)
}

/// ```typescript
/// renderFleetCalendars(forecast: FleetForecast): Map<string, string>
/// ```
pub fn render_fleet_calendars(forecast: &Value) -> CoreResult<Value> {
    let mut output = Map::new();
    let today = string_field(forecast, "today");
    for group in forecast
        .get("byOwner")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let name = string_field(&group, "name");
        let deadlines = calendar_deadlines(&group)?;
        let calendar = render_deadline_calendar(today, &deadlines)?;
        output.insert(owner_file(name, "ics"), Value::String(calendar));
    }
    Ok(Value::Object(output))
}

fn markdown(value: &str) -> CoreResult<String> {
    let escaped = escape_markdown(&Value::String(single_line(value)?))?;
    Ok(escaped.replace('@', "&#64;"))
}

fn digest_text(forecast: &Value, owner: &str) -> CoreResult<String> {
    let group = forecast
        .get("byOwner")
        .and_then(Value::as_array)
        .and_then(|groups| {
            groups
                .iter()
                .find(|group| string_field(group, "name") == owner)
                .cloned()
        });
    let mut lines = vec![
        format!("# Offing fleet forecast — {}", markdown(owner)?),
        String::new(),
        format!("As of {}.", string_field(forecast, "today")),
    ];
    if let Some(group) = group {
        lines.push(String::new());
        lines.push(coverage_text(
            group.get("coverage").unwrap_or(&Value::Null),
        )?);
        if let Some(buckets) = group.get("buckets").and_then(Value::as_array) {
            for bucket in buckets {
                let items = bucket
                    .get("items")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                if items.is_empty() {
                    continue;
                }
                let months = bucket.get("months").and_then(Value::as_u64).unwrap_or(0);
                lines.push(String::new());
                lines.push(format!("## By the {months}-month cutoff"));
                for item in &items {
                    lines.push(format!("- {}", markdown(&describe_item(item)?)?));
                }
            }
        }
    }
    if let Some(changes) = forecast.get("changes").filter(|value| !value.is_null()) {
        for label in CHANGE_KINDS {
            let relevant: Vec<Value> = changes
                .get(label)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|item| {
                    item.get("owners")
                        .and_then(Value::as_array)
                        .is_some_and(|owners| {
                            owners
                                .iter()
                                .filter_map(Value::as_str)
                                .any(|name| name == owner)
                        })
                })
                .collect();
            if relevant.is_empty() {
                continue;
            }
            lines.push(String::new());
            let heading = format!(
                "{}{}",
                label
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().to_string())
                    .unwrap_or_default(),
                &label[1..]
            );
            lines.push(format!("## {heading}"));
            for item in &relevant {
                lines.push(format!("- {}", markdown(&describe_item(item)?)?));
            }
        }
    }
    Ok(format!("{}\n", lines.join("\n")))
}

/// ```typescript
/// renderFleetDigests(forecast: FleetForecast): Map<string, string>
/// ```
pub fn render_fleet_digests(forecast: &Value) -> CoreResult<Value> {
    let mut owners: HashSet<String> = HashSet::new();
    if let Some(groups) = forecast.get("byOwner").and_then(Value::as_array) {
        for group in groups {
            owners.insert(string_field(group, "name").to_owned());
        }
    }
    if let Some(fixed) = forecast
        .get("changes")
        .and_then(|changes| changes.get("fixed"))
        .and_then(Value::as_array)
    {
        for item in fixed {
            if let Some(item_owners) = item.get("owners").and_then(Value::as_array) {
                for owner in item_owners.iter().filter_map(Value::as_str) {
                    owners.insert(owner.to_owned());
                }
            }
        }
    }
    let mut sorted: Vec<String> = owners.into_iter().collect();
    sorted.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    let mut output = Map::new();
    for owner in sorted {
        output.insert(
            owner_file(&owner, "md"),
            Value::String(digest_text(forecast, &owner)?),
        );
    }
    Ok(Value::Object(output))
}
