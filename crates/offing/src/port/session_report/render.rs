//! Port of `src/session-report/render.ts`.

use super::contracts::SessionReport;

pub const SESSION_FORMATS: [&str; 3] = ["json", "markdown", "svg"];

pub fn escape_markdown(value: &str) -> String {
    let mut output = String::new();
    for character in value.chars() {
        if matches!(
            character,
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '|' | '#'
        ) {
            output.push('\\');
        }
        output.push(character);
    }
    output
}

pub fn escape_xml(value: &str) -> String {
    let mut output = String::new();
    for character in value.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&apos;"),
            other => output.push(other),
        }
    }
    output
}

fn note_for(status: &str) -> &'static str {
    match status {
        "no-events" => "No events were recorded for this session.",
        "open" => "No session end was recorded, so this report may be incomplete.",
        "closed" => "The session end was recorded.",
        _ => "",
    }
}

/// The same labelled numbers in every text format.
pub fn rows(report: &SessionReport) -> Vec<(&'static str, usize)> {
    vec![
        ("Recorded preventions", report.counts.preventions),
        ("Instruction suggestions", report.counts.suggestions),
        ("Confirmed fixes", report.counts.confirmed_fixes),
        ("Remaining findings", report.counts.remaining),
        ("Changes passed", report.checks.passed),
        ("Changes rejected", report.checks.rejected),
        ("Changes with no data", report.checks.no_data),
        ("Changes unsupported", report.checks.unsupported),
        ("Changes with errors", report.checks.error),
        ("Events", report.coverage.events),
        ("Duplicate events", report.coverage.duplicates),
        ("Unattributed changes", report.coverage.unattributed),
        ("Unreadable project records", report.coverage.malformed),
    ]
}

pub fn rule_line(rule: &super::contracts::SessionRule) -> String {
    format!(
        "{}: {}, rejected {}x{}",
        rule.rule_id,
        rule.status,
        rule.rejections,
        if rule.suggested { ", suggested" } else { "" }
    )
}

pub fn markdown(report: &SessionReport) -> String {
    let mut lines = vec![
        format!("# Offing session {}", escape_markdown(&report.session)),
        String::new(),
        format!("Status: {}. {}", report.status, note_for(&report.status)),
        String::new(),
        "| Measure | Count |".to_owned(),
        "| --- | ---: |".to_owned(),
    ];
    lines.extend(
        rows(report)
            .into_iter()
            .map(|(label, count)| format!("| {label} | {count} |")),
    );
    lines.push(String::new());
    if !report.rules.is_empty() {
        lines.push("## Rules".to_owned());
        lines.push(String::new());
        lines.extend(
            report
                .rules
                .iter()
                .map(|rule| format!("- {}", escape_markdown(&rule_line(rule)))),
        );
        lines.push(String::new());
    }
    let data = if report.data_versions.is_empty() {
        "none".to_owned()
    } else {
        report.data_versions.join(", ")
    };
    lines.push(format!("Ebb data: {}", escape_markdown(&data)));
    lines.join("\n")
}

pub fn svg(report: &SessionReport) -> String {
    let mut lines = vec![
        format!("Offing session {}", report.session),
        format!("Status: {}. {}", report.status, note_for(&report.status)),
    ];
    lines.extend(
        rows(report)
            .into_iter()
            .map(|(label, count)| format!("{label}: {count}")),
    );
    lines.extend(report.rules.iter().map(rule_line));
    lines.push(format!(
        "Ebb data: {}",
        if report.data_versions.is_empty() {
            "none".to_owned()
        } else {
            report.data_versions.join(", ")
        }
    ));
    let height = lines.len() * 20 + 20;
    let mut output = vec![
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"{height}\" viewBox=\"0 0 640 {height}\" role=\"img\" aria-label=\"{}\">",
            escape_xml(&lines.join(". "))
        ),
        "<rect width=\"100%\" height=\"100%\" fill=\"#fff\"/>".to_owned(),
    ];
    output.extend(lines.iter().enumerate().map(|(index, line)| {
        format!(
            "<text x=\"16\" y=\"{}\" font-family=\"monospace\" font-size=\"12\" fill=\"#111\">{}</text>",
            index * 20 + 26,
            escape_xml(line)
        )
    }));
    output.push("</svg>".to_owned());
    output.join("")
}

pub fn render_session_report(report: &SessionReport, format: &str) -> String {
    if format == "json" {
        return serde_json::to_string_pretty(report).unwrap_or_else(|_| "{}".to_owned());
    }
    if format == "svg" {
        svg(report)
    } else {
        markdown(report)
    }
}
