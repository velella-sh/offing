//! Port of `src/watch-board.ts`.

use std::cmp::Ordering;

use indexmap::IndexMap;
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::port::collation::locale_compare;
use crate::port::engine::detect::EngineDetector;
use crate::port::i18n::t;
use crate::port::required::{CoreResult, JsError, js_string};
use crate::port::watch::{
    ProjectScanner, RepositoryScanner, SeverityCounts, WatchFailure, WatchOptions,
    WatchProjectSummary, WatchTrend, load_watch_board_state, parse_severity_counts,
    summarize_findings, write_watch_summaries,
};

const ANSI_RESET: &str = "\u{1b}[0m";
const ANSI_DIM: &str = "\u{1b}[2m";
const ANSI_RED: &str = "\u{1b}[31m";
const ANSI_YELLOW: &str = "\u{1b}[33m";
const ANSI_CYAN: &str = "\u{1b}[36m";
const ANSI_BOLD_RED: &str = "\u{1b}[1;31m";

fn serialize_js_number<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    velella_ebb::validate::js::number(*value).serialize(serializer)
}

fn trend_arrow(trend: WatchTrend) -> &'static str {
    match trend {
        WatchTrend::Worse => "▲",
        WatchTrend::Better => "▼",
        WatchTrend::Same => "●",
    }
}

fn severity_color(severity: &crate::types::Severity) -> &'static str {
    match severity {
        crate::types::Severity::Critical => ANSI_BOLD_RED,
        crate::types::Severity::High => ANSI_RED,
        crate::types::Severity::Medium => ANSI_YELLOW,
        crate::types::Severity::Low => ANSI_CYAN,
        crate::types::Severity::Info => ANSI_DIM,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchBoardRow {
    pub rank: u64,
    pub project: String,
    pub name: String,
    #[serde(serialize_with = "serialize_js_number")]
    pub score: f64,
    pub by_severity: SeverityCounts,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_deadline: Option<String>,
    pub trend: WatchTrend,
    pub trend_arrow: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchBoard {
    pub schema_version: String,
    pub projects: u64,
    pub rows: Vec<WatchBoardRow>,
    pub failed: Vec<WatchFailure>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoardEntry {
    pub project: String,
    pub summary: WatchProjectSummary,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BoardOptions {
    pub color: bool,
}

impl BoardOptions {
    pub fn from_value(value: Option<&Value>) -> Self {
        Self {
            color: value
                .and_then(|value| value.get("color"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
        }
    }
}

/// Score delta against the previous summary: higher risk is worse. Missing history is same.
pub fn trend_against(current: f64, previous: Option<f64>) -> WatchTrend {
    let Some(previous) = previous else {
        return WatchTrend::Same;
    };
    if current > previous {
        WatchTrend::Worse
    } else if current < previous {
        WatchTrend::Better
    } else {
        WatchTrend::Same
    }
}

/// Rank by severity-weighted score (highest first), then earliest next deadline, then project path.
pub fn compare_board_summaries(left: &BoardEntry, right: &BoardEntry) -> Ordering {
    let by_score = right.summary.score - left.summary.score;
    if by_score != 0.0 {
        if by_score.is_nan() {
            return Ordering::Equal;
        }
        return if by_score < 0.0 {
            Ordering::Less
        } else {
            Ordering::Greater
        };
    }
    let left_deadline = left.summary.next_deadline.as_deref().unwrap_or("\u{ffff}");
    let right_deadline = right.summary.next_deadline.as_deref().unwrap_or("\u{ffff}");
    let deadline = locale_compare(left_deadline, right_deadline);
    if deadline != Ordering::Equal {
        return deadline;
    }
    locale_compare(&left.project, &right.project)
}

/// One compact bar segment per severity that has findings, capped so a row stays readable.
pub fn severity_bars(by_severity: &SeverityCounts, color: bool) -> String {
    let block = if color { "█" } else { "#" };
    let mut parts = Vec::new();
    for severity in [
        crate::types::Severity::Critical,
        crate::types::Severity::High,
        crate::types::Severity::Medium,
        crate::types::Severity::Low,
        crate::types::Severity::Info,
    ] {
        let count = by_severity.get(&severity);
        if count == 0.0 {
            continue;
        }
        let cells_count = if count.is_nan() {
            0.0
        } else {
            count.clamp(0.0, 8.0).trunc()
        };
        let cells = block.repeat(cells_count as usize);
        if color {
            parts.push(format!(
                "{}{}{}",
                severity_color(&severity),
                cells,
                ANSI_RESET
            ));
        } else {
            parts.push(cells);
        }
    }
    if parts.is_empty() {
        if color {
            format!("{ANSI_DIM}·{ANSI_RESET}")
        } else {
            ".".into()
        }
    } else {
        parts.join(" ")
    }
}

fn node_basename(path: &str) -> String {
    let trimmed = path.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() {
        return String::new();
    }
    match trimmed.rfind(['/', '\\']) {
        Some(index) => trimmed[index + 1..].to_owned(),
        None => trimmed.to_owned(),
    }
}

/// Ranked rows from scanned summaries and the previous board state.
pub fn rank_watch_board(
    scanned: &[BoardEntry],
    previous: &IndexMap<String, WatchProjectSummary>,
) -> Vec<WatchBoardRow> {
    let mut ordered = scanned.to_vec();
    ordered.sort_by(compare_board_summaries);
    ordered
        .into_iter()
        .enumerate()
        .map(|(index, entry)| {
            let trend = trend_against(
                entry.summary.score,
                previous.get(&entry.project).map(|summary| summary.score),
            );
            WatchBoardRow {
                rank: (index + 1) as u64,
                name: node_basename(&entry.project),
                project: entry.project,
                score: entry.summary.score,
                by_severity: entry.summary.by_severity,
                next_deadline: entry.summary.next_deadline,
                trend,
                trend_arrow: trend_arrow(trend).into(),
            }
        })
        .collect()
}

/// Re-scans every watched project, ranks them by lifecycle risk, and stores the new summaries.
pub fn run_watch_board(
    detectors: &[&dyn EngineDetector],
    options: &WatchOptions,
) -> CoreResult<WatchBoard> {
    run_watch_board_with(&RepositoryScanner, detectors, options)
}

pub fn run_watch_board_with(
    scanner: &dyn ProjectScanner,
    detectors: &[&dyn EngineDetector],
    options: &WatchOptions,
) -> CoreResult<WatchBoard> {
    let state = load_watch_board_state(options)?;
    let mut scanned: Vec<BoardEntry> = Vec::new();
    let mut failed: Vec<WatchFailure> = Vec::new();
    let mut next_summaries: IndexMap<String, WatchProjectSummary> = IndexMap::new();
    for project in &state.projects {
        if let Some(prior) = state.summaries.get(project) {
            next_summaries.insert(project.clone(), prior.clone());
        }
    }
    for project in &state.projects {
        match scanner.scan(project, detectors) {
            Ok(findings) => {
                let summary = summarize_findings(&findings);
                scanned.push(BoardEntry {
                    project: project.clone(),
                    summary: summary.clone(),
                });
                next_summaries.insert(project.clone(), summary);
            }
            Err(error) => failed.push(WatchFailure {
                project: project.clone(),
                reason: error.message,
            }),
        }
    }
    write_watch_summaries(&next_summaries, options)?;
    Ok(WatchBoard {
        schema_version: "offing.watch-board.v1".into(),
        projects: state.projects.len() as u64,
        rows: rank_watch_board(&scanned, &state.summaries),
        failed,
    })
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn pad_end(text: &str, width: usize) -> String {
    let length = utf16_len(text);
    if length >= width {
        text.to_owned()
    } else {
        format!("{text}{}", " ".repeat(width - length))
    }
}

fn pad_start(text: &str, width: usize) -> String {
    let length = utf16_len(text);
    if length >= width {
        text.to_owned()
    } else {
        format!("{}{text}", " ".repeat(width - length))
    }
}

/// ```typescript
/// visibleLength(text: string): number
/// ```
pub fn visible_length(text: &str) -> usize {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut length = 0usize;
    let mut index = 0usize;
    while index < units.len() {
        if units[index] == 0x1b && index + 1 < units.len() && units[index + 1] == 0x5b {
            index += 2;
            while index < units.len() && units[index] != 0x6d {
                index += 1;
            }
            index += 1;
            continue;
        }
        length += 1;
        index += 1;
    }
    length
}

/// ```typescript
/// padVisible(text: string, width: number): string
/// ```
pub fn pad_visible(text: &str, width: usize) -> String {
    let visible = visible_length(text);
    if width > visible {
        format!("{text}{}", " ".repeat(width - visible))
    } else {
        text.to_owned()
    }
}

/// ```typescript
/// renderWatchBoardText(board: WatchBoard, options: { color?: boolean } = {}): string
/// ```
pub fn render_watch_board_text<B: Serialize + ?Sized>(
    board: &B,
    options: Option<&BoardOptions>,
) -> CoreResult<String> {
    let value = serde_json::to_value(board).map_err(|error| JsError::error(error.to_string()))?;
    let color = options.is_some_and(|options| options.color);
    let projects = value.get("projects").cloned().unwrap_or(Value::Null);
    if projects.as_f64() == Some(0.0) {
        return Ok(t(
            "No projects are watched. Add one with `offing watch add <path>`.",
            None,
        ));
    }
    let rows = value
        .get("rows")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let failed = value
        .get("failed")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut lines = Vec::new();
    if !rows.is_empty() {
        let row_counts = |row: &Value| {
            row.get("bySeverity")
                .and_then(parse_severity_counts)
                .unwrap_or_else(SeverityCounts::empty)
        };
        let name_width = rows
            .iter()
            .map(|row| utf16_len(&js_string(row.get("name"))))
            .fold(7usize, usize::max);
        let bars_width = rows
            .iter()
            .map(|row| visible_length(&severity_bars(&row_counts(row), false)))
            .fold(8usize, usize::max);
        let deadline_width = rows
            .iter()
            .map(|row| {
                utf16_len(
                    row.get("nextDeadline")
                        .and_then(Value::as_str)
                        .unwrap_or("—"),
                )
            })
            .fold(4usize, usize::max);
        lines.push(format!(
            "{}  {}  {}  {}  Δ",
            pad_end("RANK", 4),
            pad_end("PROJECT", name_width),
            pad_end("FINDINGS", bars_width),
            pad_end("NEXT", deadline_width)
        ));
        for row in &rows {
            let bars = pad_visible(&severity_bars(&row_counts(row), color), bars_width);
            let next = pad_end(
                row.get("nextDeadline")
                    .and_then(Value::as_str)
                    .unwrap_or("—"),
                deadline_width,
            );
            let rank = js_string(row.get("rank"));
            let name = js_string(row.get("name"));
            let arrow = js_string(row.get("trendArrow"));
            lines.push(format!(
                "{}  {}  {}  {}  {}",
                pad_start(&rank, 4),
                pad_end(&name, name_width),
                bars,
                next,
                arrow
            ));
        }
    } else {
        lines.push(t("No projects could be ranked.", None));
    }
    for entry in &failed {
        let values = json!({
            "project": js_string(entry.get("project")),
            "reason": js_string(entry.get("reason")),
        });
        lines.push(t("Could not scan {project}: {reason}", Some(&values)));
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::node_file_system::NodeFileSystem;
    use crate::port::watch::{add_watched, summarize_findings};
    use crate::types::{Confidence, Finding, ScanFileSystem, Severity, SourceLocation};
    use serde_json::json;
    use std::cell::RefCell;

    fn counts(partial: &[(Severity, f64)]) -> SeverityCounts {
        let mut counts = SeverityCounts::empty();
        for (severity, count) in partial {
            counts.add(severity, *count);
        }
        counts
    }

    fn summary(partial: &[(Severity, f64)], deadline: Option<&str>) -> WatchProjectSummary {
        let by_severity = counts(partial);
        let mut score = 0.0;
        for severity in [
            Severity::Info,
            Severity::Low,
            Severity::Medium,
            Severity::High,
            Severity::Critical,
        ] {
            score += by_severity.get(&severity) * crate::port::treemap::severity_weight(&severity);
        }
        WatchProjectSummary {
            score,
            by_severity,
            next_deadline: deadline.map(str::to_owned),
        }
    }

    fn finding(severity: Severity, deadline: Option<&str>) -> Finding {
        Finding {
            id: format!("{severity:?}"),
            rule_id: "rule".into(),
            detector: "fake".into(),
            title: "Title".into(),
            summary: String::new(),
            severity,
            confidence: Confidence::Exact,
            location: SourceLocation {
                path: "package.json".into(),
                line: None,
                column: None,
                json_pointer: None,
            },
            dependency_path: None,
            replacement: None,
            requires: None,
            deadline: deadline.map(str::to_owned),
            support: None,
            sources: Vec::new(),
            advisory_ids: None,
            usages: None,
            impact: None,
            migration: None,
            effort: None,
            packages: None,
            affected_packages: None,
        }
    }

    #[test]
    fn trends_and_comparison_order_rows() {
        assert_eq!(trend_against(10.0, None), WatchTrend::Same);
        assert_eq!(trend_against(10.0, Some(10.0)), WatchTrend::Same);
        assert_eq!(trend_against(12.0, Some(10.0)), WatchTrend::Worse);
        assert_eq!(trend_against(8.0, Some(10.0)), WatchTrend::Better);

        let alpha = BoardEntry {
            project: "/z/alpha".into(),
            summary: summary(&[(Severity::High, 1.0)], Some("2027-06-01")),
        };
        let beta = BoardEntry {
            project: "/a/beta".into(),
            summary: summary(&[(Severity::High, 1.0)], Some("2027-01-01")),
        };
        let gamma = BoardEntry {
            project: "/m/gamma".into(),
            summary: summary(&[(Severity::High, 1.0)], Some("2027-01-01")),
        };
        let delta = BoardEntry {
            project: "/m/delta".into(),
            summary: summary(&[(Severity::Critical, 1.0)], Some("2028-01-01")),
        };
        let undated = BoardEntry {
            project: "/u/undated".into(),
            summary: summary(&[(Severity::High, 1.0)], None),
        };
        assert_eq!(compare_board_summaries(&delta, &alpha), Ordering::Less);
        assert_eq!(compare_board_summaries(&beta, &alpha), Ordering::Less);
        assert_eq!(compare_board_summaries(&beta, &gamma), Ordering::Less);
        assert_eq!(compare_board_summaries(&gamma, &undated), Ordering::Less);
        let rows = rank_watch_board(&[alpha, beta, gamma, delta, undated], &IndexMap::new());
        assert_eq!(
            rows.iter()
                .map(|row| row.project.as_str())
                .collect::<Vec<_>>(),
            ["/m/delta", "/a/beta", "/m/gamma", "/z/alpha", "/u/undated"]
        );
        assert_eq!(rows[0].rank, 1);
        assert_eq!(rows[0].trend, WatchTrend::Same);
        assert_eq!(rows[0].trend_arrow, "●");
    }

    #[test]
    fn bars_plain_and_colored() {
        let empty = SeverityCounts::empty();
        assert_eq!(severity_bars(&empty, false), ".");
        assert_eq!(
            severity_bars(&empty, true),
            format!("{ANSI_DIM}·{ANSI_RESET}")
        );
        let capped = counts(&[
            (Severity::Info, 2.0),
            (Severity::High, 1.0),
            (Severity::Critical, 12.0),
        ]);
        assert_eq!(severity_bars(&capped, false), "######## # ##");
        let colored = counts(&[(Severity::Critical, 2.0), (Severity::Low, 1.0)]);
        assert_eq!(
            severity_bars(&colored, true),
            format!("{ANSI_BOLD_RED}██{ANSI_RESET} {ANSI_CYAN}█{ANSI_RESET}")
        );
        assert_eq!(visible_length(&format!("{ANSI_DIM}x{ANSI_RESET}")), 1);
        assert_eq!(pad_visible("ab", 4), "ab  ");
        assert_eq!(pad_visible("abcd", 2), "abcd");
    }

    #[test]
    fn renders_board_rows_with_columns_and_trends() {
        let board = WatchBoard {
            schema_version: "offing.watch-board.v1".into(),
            projects: 1,
            rows: vec![WatchBoardRow {
                rank: 1,
                project: "/tmp/demo".into(),
                name: "demo".into(),
                score: 14.0,
                by_severity: counts(&[(Severity::High, 2.0), (Severity::Medium, 3.0)]),
                next_deadline: Some("2020-02-11".into()),
                trend: WatchTrend::Same,
                trend_arrow: "●".into(),
            }],
            failed: Vec::new(),
        };
        let plain = render_watch_board_text(&board, None).unwrap();
        assert_eq!(
            plain,
            "RANK  PROJECT  FINDINGS  NEXT        Δ\n   1  demo     ## ###    2020-02-11  ●"
        );
        let colored = render_watch_board_text(&board, Some(&BoardOptions { color: true })).unwrap();
        assert!(colored.contains(ANSI_RED));
        assert_eq!(
            render_watch_board_text(
                &json!({
                    "schemaVersion": "offing.watch-board.v1",
                    "projects": 0,
                    "rows": [],
                    "failed": []
                }),
                None
            )
            .unwrap(),
            "No projects are watched. Add one with `offing watch add <path>`."
        );
    }

    #[test]
    fn board_run_writes_summaries_and_uses_previous_trends() {
        let home = NodeFileSystem
            .make_temporary_directory("offing-watch-board-test-")
            .unwrap();
        let env = json!({
            "HOME": home,
            "USERPROFILE": home,
            "XDG_CONFIG_HOME": std::path::Path::new(&home).join(".config").to_string_lossy(),
        });
        let options = WatchOptions::default().with_env(env);
        let safer = std::path::Path::new(&home)
            .join("safer")
            .to_string_lossy()
            .into_owned();
        let riskier = std::path::Path::new(&home)
            .join("riskier")
            .to_string_lossy()
            .into_owned();
        add_watched(&safer, &options).unwrap();
        add_watched(&riskier, &options).unwrap();
        let first_findings = RefCell::new(vec![
            (safer.clone(), vec![finding(Severity::Critical, None)]),
            (riskier.clone(), vec![finding(Severity::Medium, None)]),
        ]);
        let scanner = |project: &str, _detectors: &[&dyn EngineDetector]| {
            Ok(first_findings
                .borrow()
                .iter()
                .find(|(path, _)| path == project)
                .map(|(_, findings)| findings.clone())
                .unwrap_or_default())
        };
        let first = run_watch_board_with(&scanner, &[], &options).unwrap();
        assert_eq!(
            first
                .rows
                .iter()
                .map(|row| row.name.as_str())
                .collect::<Vec<_>>(),
            ["safer", "riskier"]
        );
        first_findings.replace(vec![
            (safer.clone(), vec![finding(Severity::Low, None)]),
            (
                riskier.clone(),
                vec![
                    finding(Severity::Critical, None),
                    finding(Severity::High, None),
                ],
            ),
        ]);
        let second = run_watch_board_with(&scanner, &[], &options).unwrap();
        assert_eq!(second.rows[0].name, "riskier");
        assert_eq!(second.rows[0].trend_arrow, "▲");
        assert_eq!(second.rows[1].name, "safer");
        assert_eq!(second.rows[1].trend_arrow, "▼");
        let _ = summarize_findings(&[]);
        let _ = std::fs::remove_dir_all(&home);
    }
}
