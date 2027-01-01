//! Port of `src/data-text.ts`.

use serde_json::Value;
use velella_ebb::data_status::STALE_AFTER_DAYS;

use crate::port::required::{CoreResult, js_string};

/// Public home of the lifecycle dataset and its releases.
pub const EBB_DATA_URL: &str = "https://github.com/velella-sh/ebb";

fn field<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.get(key)
}

fn string_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Number(number)) => number
            .as_f64()
            .is_some_and(|number| number != 0.0 && !number.is_nan()),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}

fn js_equal(left: Option<&Value>, right: Option<&Value>) -> bool {
    match (left, right) {
        (Some(Value::Number(left)), Some(Value::Number(right))) => left.as_f64() == right.as_f64(),
        (Some(left), Some(right)) => left == right,
        (None, None) => true,
        _ => false,
    }
}

/// The sentence shown wherever stale data would otherwise go unnoticed.
pub fn stale_data_warning(info: &Value) -> CoreResult<String> {
    Ok(format!(
        "The lifecycle data is {} days old (stale after {}). Findings may be missing recent changes; run \"offing data update\".",
        js_string(field(info, "ageDays")),
        STALE_AFTER_DAYS
    ))
}

/// ```typescript
/// renderDataStatusText(status: DataStatus): string
/// ```
pub fn render_data_status_text(status: &Value) -> CoreResult<String> {
    let source = string_field(status, "source");
    let mut lines = vec![
        "Offing lifecycle data".to_owned(),
        format!(
            "Source: {source}{}",
            if source == "bundled" {
                " (shipped with this Offing release)"
            } else {
                ""
            }
        ),
        format!(
            "Version: {} (Ebb) — {EBB_DATA_URL}",
            js_string(field(status, "version"))
        ),
    ];
    if truthy(field(status, "createdAt")) {
        lines.push(format!("Built: {}", js_string(field(status, "createdAt"))));
    } else {
        lines.push("Built: not recorded for bundled data".to_owned());
    }
    lines.push(format!(
        "Evidence reviewed through: {}",
        js_string(field(status, "reviewedThrough"))
    ));
    let age_days = field(status, "ageDays");
    let stale = truthy(field(status, "stale"));
    let basis = if string_field(status, "ageBasis") == "createdAt" {
        "the bundle was built"
    } else {
        "the evidence was last reviewed"
    };
    let stale_suffix = if stale {
        format!(
            " — older than {} days, so it is stale",
            js_string(field(status, "staleAfterDays"))
        )
    } else {
        String::new()
    };
    lines.push(format!(
        "Age: {} day{} since {basis}{stale_suffix}",
        js_string(age_days),
        if age_days.and_then(Value::as_f64) == Some(1.0) {
            ""
        } else {
            "s"
        }
    ));
    if truthy(field(status, "contentDigest")) {
        lines.push(format!(
            "Content digest: {}",
            js_string(field(status, "contentDigest"))
        ));
    }
    if truthy(field(status, "signer")) {
        let signer = field(status, "signer").unwrap_or(&Value::Null);
        lines.push(format!(
            "Signed by: {}",
            js_string(field(signer, "identity"))
        ));
        lines.push(format!("Issuer: {}", js_string(field(signer, "issuer"))));
    } else {
        lines.push(
            "Signature: not applicable (bundled data ships inside the installed package)"
                .to_owned(),
        );
    }
    lines.push(format!(
        "Cache directory: {}",
        js_string(field(status, "cacheDirectory"))
    ));
    if let Some(warnings) = field(status, "warnings").and_then(Value::as_array) {
        for warning in warnings {
            lines.push(String::new());
            lines.push(format!("Warning: {}", js_string(Some(warning))));
        }
    }
    if stale {
        lines.push(String::new());
        lines.push("Update with: offing data update".to_owned());
    }
    Ok(lines.join("\n"))
}

/// ```typescript
/// renderDataUpdateText(result: DataUpdateResult): string
/// ```
pub fn render_data_update_text(result: &Value) -> CoreResult<String> {
    let status = string_field(result, "status");
    let from = field(result, "from").unwrap_or(&Value::Null);
    let to = field(result, "to").unwrap_or(&Value::Null);
    let to_version = js_string(field(to, "version"));
    let mut lines = match status {
        "up-to-date" => vec![format!("Lifecycle data is up to date: {to_version}.")],
        "downloaded" => vec![format!(
            "Downloaded lifecycle data {to_version}. It is not active until you pin it: offing scan --data-version {to_version}, or OFFING_DATA_VERSION={to_version}."
        )],
        _ => vec![format!(
            "Updated lifecycle data: {} ({}) → {to_version} ({}).",
            js_string(field(from, "version")),
            js_string(field(from, "source")),
            js_string(field(to, "source"))
        )],
    };
    let mut changes = Vec::new();
    if let Some(rules) = field(result, "rules").and_then(Value::as_object) {
        for (name, counts) in rules {
            let before = counts.get("before");
            let after = counts.get("after");
            match before {
                Some(Value::Null) | None => {
                    changes.push(format!("{name}: {} rules (new)", js_string(after)));
                }
                Some(before) if js_equal(Some(before), after) => {}
                Some(before) => {
                    changes.push(format!(
                        "{name}: {} → {} rules",
                        js_string(Some(before)),
                        js_string(after)
                    ));
                }
            }
        }
    }
    if status == "updated" {
        lines.push(if changes.is_empty() {
            "Rule counts are unchanged; the evidence was refreshed.".to_owned()
        } else {
            format!("Rules: {}.", changes.join("; "))
        });
    }
    if truthy(field(result, "signer")) {
        let signer = field(result, "signer").unwrap_or(&Value::Null);
        lines.push(format!(
            "Signed by: {}",
            js_string(field(signer, "identity"))
        ));
    }
    lines.push(format!(
        "Stored in: {}",
        js_string(field(result, "cacheDirectory"))
    ));
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn renders_data_results_like_the_cli() {
        assert_eq!(
            stale_data_warning(&json!({"ageDays": 31})).unwrap(),
            "The lifecycle data is 31 days old (stale after 30). Findings may be missing recent changes; run \"offing data update\"."
        );
        let updated = json!({
            "status": "updated",
            "from": {"version": "0.3.3", "source": "bundled"},
            "to": {"version": "2026.10.01", "source": "cache"},
            "rules": {
                "npm": {"before": 10, "after": 12},
                "go": {"before": 5, "after": 5},
                "ruby": {"before": null, "after": 3}
            },
            "cacheDirectory": "/cache"
        });
        assert_eq!(
            render_data_update_text(&updated).unwrap(),
            "Updated lifecycle data: 0.3.3 (bundled) → 2026.10.01 (cache).\nRules: npm: 10 → 12 rules; ruby: 3 rules (new).\nStored in: /cache"
        );
    }
}
