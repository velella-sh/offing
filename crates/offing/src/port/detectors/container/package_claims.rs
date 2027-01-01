//! Port of `src/detectors/container/package-claims.ts`.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::port::collation::locale_compare;
use crate::port::paid_support::with_paid_support;
use crate::port::required::{CoreResult, js_trim};
use crate::port::verdict::rule_covers;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageFacts {
    pub purl: String,
    pub version: String,
    pub distribution: String,
    pub release: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub architecture: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClaimVerdict {
    Undefined,
    Supported,
    Finding(Value),
}

fn architecture(value: &str) -> &str {
    match value {
        "amd64" => "x86_64",
        "arm64" => "aarch64",
        other => other,
    }
}

fn architecture_differs(claimed: Option<&str>, installed: Option<&str>) -> bool {
    let (Some(claimed), Some(installed)) = (claimed, installed) else {
        return false;
    };
    if claimed.is_empty() || installed.is_empty() || matches!(installed, "all" | "noarch") {
        return false;
    }
    architecture(claimed) != architecture(installed)
}

fn string_field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn applies(claim: &Value, facts: &PackageFacts) -> bool {
    if string_field(claim, "purl") != Some(facts.purl.as_str())
        || claim
            .get("withdrawnOn")
            .is_some_and(|value| !value.is_null())
    {
        return false;
    }
    let scope = claim.get("scope").and_then(Value::as_object);
    let scope_value = |key: &str| {
        scope
            .and_then(|map| map.get(key))
            .filter(|value| !value.is_null())
    };
    if scope
        .and_then(|map| map.get("distribution"))
        .and_then(Value::as_str)
        != Some(facts.distribution.as_str())
        || scope
            .and_then(|map| map.get("release"))
            .and_then(Value::as_str)
            != Some(facts.release.as_str())
    {
        return false;
    }
    if let Some(stream) = scope_value("stream").and_then(Value::as_str)
        && let Some(fact_stream) = facts.stream.as_deref()
        && !fact_stream.is_empty()
        && stream != fact_stream
    {
        return false;
    }
    if let Some(build) = scope_value("build").and_then(Value::as_str)
        && build != facts.version
    {
        return false;
    }
    if architecture_differs(
        scope_value("architecture").and_then(Value::as_str),
        facts.architecture.as_deref(),
    ) {
        return false;
    }
    rule_covers(claim, &facts.version).unwrap_or(false)
}

fn latest(claims: &[Value]) -> Option<String> {
    let mut values: Vec<String> = claims
        .iter()
        .filter_map(|claim| string_field(claim, "effectiveTo").map(str::to_owned))
        .collect();
    values.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    values.pop()
}

fn paid_support(claims: &[Value]) -> Vec<Value> {
    let mut result = Vec::new();
    for claim in claims {
        let layer = string_field(claim, "layer").unwrap_or("");
        let status = string_field(claim, "status").unwrap_or("");
        let scope = claim.get("scope").and_then(Value::as_object);
        let provider = scope
            .and_then(|map| map.get("provider"))
            .and_then(Value::as_str);
        let effective_to = string_field(claim, "effectiveTo");
        if !matches!(layer, "managed-service" | "commercial")
            || status != "supported"
            || provider.is_none_or(|value| value.is_empty())
            || effective_to.is_none()
        {
            continue;
        }
        let mut map = Map::new();
        map.insert(
            "provider".into(),
            Value::String(provider.unwrap_or("").to_owned()),
        );
        if let Some(plan) = scope
            .and_then(|map| map.get("plan"))
            .and_then(Value::as_str)
            .filter(|plan| !plan.is_empty())
        {
            map.insert("plan".into(), Value::String(plan.to_owned()));
        }
        map.insert(
            "distribution".into(),
            Value::String(
                scope
                    .and_then(|map| map.get("distribution"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
            ),
        );
        map.insert(
            "release".into(),
            Value::String(
                scope
                    .and_then(|map| map.get("release"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
            ),
        );
        map.insert(
            "until".into(),
            Value::String(effective_to.unwrap_or("").to_owned()),
        );
        result.push(Value::Object(map));
    }
    result
}

fn sorted_strings(mut values: Vec<String>) -> Vec<String> {
    values.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    values
}

pub(crate) fn package_claim_verdict_with_support(
    claims: &[Value],
    facts: &PackageFacts,
) -> CoreResult<(ClaimVerdict, Option<Value>)> {
    let mut matching: Vec<Value> = claims
        .iter()
        .filter(|claim| applies(claim, facts))
        .cloned()
        .collect();
    matching.sort_by(|left, right| {
        locale_compare(
            string_field(left, "id").unwrap_or(""),
            string_field(right, "id").unwrap_or(""),
        )
    });
    let distribution: Vec<Value> = matching
        .iter()
        .filter(|claim| string_field(claim, "layer") == Some("distribution"))
        .cloned()
        .collect();
    let ended: Vec<Value> = distribution
        .iter()
        .filter(|claim| string_field(claim, "status") != Some("supported"))
        .cloned()
        .collect();
    let deciding = if ended.is_empty() {
        &distribution
    } else {
        &ended
    };
    let Some(first) = deciding.first() else {
        return Ok((ClaimVerdict::Undefined, None));
    };
    let deadline = if !ended.is_empty() {
        let mut from: Vec<String> = ended
            .iter()
            .filter_map(|claim| string_field(claim, "effectiveFrom").map(str::to_owned))
            .collect();
        from = sorted_strings(from);
        from.into_iter().next()
    } else {
        latest(
            &distribution
                .iter()
                .filter(|claim| string_field(claim, "status") == Some("supported"))
                .cloned()
                .collect::<Vec<_>>(),
        )
    };
    if ended.is_empty() && deadline.is_none() {
        return Ok((ClaimVerdict::Supported, None));
    }
    let scope = first.get("scope").and_then(Value::as_object);
    let repository = scope
        .and_then(|map| map.get("repository"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    let stream = scope
        .and_then(|map| map.get("stream"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    let mut where_parts = vec![format!("{} {}", facts.distribution, facts.release)];
    if let Some(repository) = repository {
        where_parts.push(format!("{repository} repository"));
    }
    if facts.distribution == "redhat"
        && let Some(stream) = stream
    {
        where_parts.push(format!("Application Stream {stream}"));
    }
    let where_text = where_parts.join(", ");
    let name = facts
        .purl
        .rsplit_once('/')
        .map(|(_, name)| name)
        .unwrap_or(&facts.purl);
    let state = match &deadline {
        None => "is not supported".to_owned(),
        Some(deadline) => format!(
            "{} support until {deadline}",
            if ended.is_empty() { "has" } else { "lost" }
        ),
    };
    let mut seen_conditions = HashSet::new();
    let mut conditions = Vec::new();
    for claim in deciding {
        if let Some(items) = claim.get("conditions").and_then(Value::as_array) {
            for item in items {
                if let Some(text) = item.as_str()
                    && seen_conditions.insert(text.to_owned())
                {
                    conditions.push(text.to_owned());
                }
            }
        }
    }
    let title = format!(
        "{name} has its own support dates on {} {}",
        facts.distribution, facts.release
    );
    let mut summary_parts = vec![format!("{name} ({where_text}) {state}.")];
    summary_parts.extend(conditions);
    let summary = summary_parts.join(" ");
    let severity = if !ended.is_empty() && deadline.is_none() {
        "high"
    } else {
        "low"
    };
    let mut sources = Vec::new();
    for claim in deciding {
        if let Some(items) = claim.get("sources").and_then(Value::as_array) {
            sources.extend(items.iter().cloned());
        }
    }
    let mut map = Map::new();
    map.insert(
        "ruleId".into(),
        Value::String(string_field(first, "id").unwrap_or("").to_owned()),
    );
    map.insert("title".into(), Value::String(title));
    map.insert("summary".into(), Value::String(summary));
    map.insert("severity".into(), Value::String(severity.to_owned()));
    if let Some(deadline) = &deadline {
        map.insert("deadline".into(), Value::String(deadline.clone()));
    }
    map.insert("sources".into(), Value::Array(sources));
    let finding = Value::Object(map);
    let support = json!({
        "dated": true,
        "options": paid_support(&matching),
    });
    with_paid_support(&finding, &support)?;
    Ok((ClaimVerdict::Finding(finding), Some(support)))
}

/// The verdict for one package: undefined when Ebb makes no claim, supported when
/// supported without an end date, and otherwise the finding without its location.
pub fn package_claim_verdict(claims: &[Value], facts: &PackageFacts) -> CoreResult<ClaimVerdict> {
    Ok(package_claim_verdict_with_support(claims, facts)?.0)
}

#[allow(dead_code)]
fn _trim_helper(value: &str) -> &str {
    js_trim(value)
}
