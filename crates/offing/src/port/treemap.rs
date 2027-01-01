//! Port of `src/treemap.ts`.

use std::cmp::Ordering;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::port::required::{CoreResult, JsError, js_number};
use crate::types::{Finding, Severity};

/// The severity-weighted area each finding adds to its file.
pub const TREEMAP_SEVERITY_WEIGHTS: [(&str, f64); 5] = [
    ("critical", 8.0),
    ("high", 4.0),
    ("medium", 2.0),
    ("low", 1.0),
    ("info", 0.5),
];

/// Directories with more files than this keep their largest files and fold the rest into one rectangle.
pub const TREEMAP_DIRECTORY_FILE_LIMIT: usize = 200;

pub const TREEMAP_DEFAULT_WIDTH: f64 = 720.0;
pub const TREEMAP_DEFAULT_HEIGHT: f64 = 360.0;

pub const SEVERITY_VALUES: [Severity; 5] = [
    Severity::Info,
    Severity::Low,
    Severity::Medium,
    Severity::High,
    Severity::Critical,
];

pub fn severity_weight(severity: &Severity) -> f64 {
    match severity {
        Severity::Critical => 8.0,
        Severity::High => 4.0,
        Severity::Medium => 2.0,
        Severity::Low => 1.0,
        Severity::Info => 0.5,
    }
}

pub fn severity_rank(severity: &Severity) -> usize {
    match severity {
        Severity::Info => 0,
        Severity::Low => 1,
        Severity::Medium => 2,
        Severity::High => 3,
        Severity::Critical => 4,
    }
}

pub fn severity_name(severity: &Severity) -> &'static str {
    match severity {
        Severity::Info => "info",
        Severity::Low => "low",
        Severity::Medium => "medium",
        Severity::High => "high",
        Severity::Critical => "critical",
    }
}

fn serialize_js_number<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    velella_ebb::validate::js::number(*value).serialize(serializer)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreemapColor {
    pub fill: &'static str,
    pub text: &'static str,
}

pub fn palette_color(scheme: &str, severity: &Severity) -> Option<(&'static str, &'static str)> {
    let colors = match (scheme, severity) {
        ("light", Severity::Critical | Severity::High) => ("#cf222e", "#ffffff"),
        ("light", Severity::Medium) => ("#bf8700", "#1b1f24"),
        ("light", Severity::Low | Severity::Info) => ("#0969da", "#ffffff"),
        ("dark", Severity::Critical | Severity::High) => ("#ff7b72", "#0d1117"),
        ("dark", Severity::Medium) => ("#d29922", "#0d1117"),
        ("dark", Severity::Low | Severity::Info) => ("#58a6ff", "#0d1117"),
        _ => return None,
    };
    Some(colors)
}

pub fn treemap_constants() -> Value {
    let palette = |scheme: &str| {
        let mut object = serde_json::Map::new();
        for severity in [
            Severity::Critical,
            Severity::High,
            Severity::Medium,
            Severity::Low,
            Severity::Info,
        ] {
            let (fill, text) = palette_color(scheme, &severity).unwrap_or(("#000000", "#ffffff"));
            object.insert(
                severity_name(&severity).to_owned(),
                json!({"fill": fill, "text": text}),
            );
        }
        Value::Object(object)
    };
    json!({
        "weight": {
            "critical": 8,
            "high": 4,
            "medium": 2,
            "low": 1,
            "info": 0.5,
        },
        "limit": TREEMAP_DIRECTORY_FILE_LIMIT,
        "width": velella_ebb::validate::js::number(TREEMAP_DEFAULT_WIDTH),
        "height": velella_ebb::validate::js::number(TREEMAP_DEFAULT_HEIGHT),
        "palette": {
            "light": palette("light"),
            "dark": palette("dark"),
        },
    })
}

pub trait TreemapFindingLike {
    fn treemap_path(&self) -> CoreResult<String>;
    fn treemap_severity(&self) -> CoreResult<Severity>;
}

impl TreemapFindingLike for Value {
    fn treemap_path(&self) -> CoreResult<String> {
        self.get("location")
            .and_then(|location| location.get("path"))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| JsError::type_error("treemap finding needs location.path"))
    }

    fn treemap_severity(&self) -> CoreResult<Severity> {
        match self.get("severity").and_then(Value::as_str) {
            Some("info") => Ok(Severity::Info),
            Some("low") => Ok(Severity::Low),
            Some("medium") => Ok(Severity::Medium),
            Some("high") => Ok(Severity::High),
            Some("critical") => Ok(Severity::Critical),
            _ => Err(JsError::type_error("treemap finding needs a severity")),
        }
    }
}

impl TreemapFindingLike for Finding {
    fn treemap_path(&self) -> CoreResult<String> {
        Ok(self.location.path.clone())
    }

    fn treemap_severity(&self) -> CoreResult<Severity> {
        Ok(self.severity)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreemapFinding {
    pub path: String,
    pub severity: Severity,
}

impl TreemapFindingLike for TreemapFinding {
    fn treemap_path(&self) -> CoreResult<String> {
        Ok(self.path.clone())
    }

    fn treemap_severity(&self) -> CoreResult<Severity> {
        Ok(self.severity)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TreemapOptions {
    pub width: Option<f64>,
    pub height: Option<f64>,
}

impl TreemapOptions {
    pub fn from_value(value: Option<&Value>) -> Self {
        let object = value.and_then(Value::as_object);
        Self {
            width: object
                .and_then(|object| object.get("width"))
                .and_then(Value::as_f64),
            height: object
                .and_then(|object| object.get("height"))
                .and_then(Value::as_f64),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TreemapBox {
    #[serde(serialize_with = "serialize_js_number")]
    pub x: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub y: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub width: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub height: f64,
}

impl TreemapBox {
    pub fn zero() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TreemapSeverityCounts {
    pub critical: u64,
    pub high: u64,
    pub medium: u64,
    pub low: u64,
    pub info: u64,
}

impl TreemapSeverityCounts {
    pub fn get(&self, severity: &Severity) -> u64 {
        match severity {
            Severity::Critical => self.critical,
            Severity::High => self.high,
            Severity::Medium => self.medium,
            Severity::Low => self.low,
            Severity::Info => self.info,
        }
    }

    pub fn add(&mut self, severity: &Severity, value: u64) {
        match severity {
            Severity::Critical => self.critical += value,
            Severity::High => self.high += value,
            Severity::Medium => self.medium += value,
            Severity::Low => self.low += value,
            Severity::Info => self.info += value,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TreemapLeaf {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub label: String,
    pub severity: Severity,
    #[serde(serialize_with = "serialize_js_number")]
    pub weight: f64,
    pub findings: u64,
    pub counts: TreemapSeverityCounts,
    pub hidden: u64,
    #[serde(serialize_with = "serialize_js_number")]
    pub x: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub y: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub width: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TreemapDirectory {
    pub path: String,
    #[serde(serialize_with = "serialize_js_number")]
    pub weight: f64,
    pub findings: u64,
    #[serde(serialize_with = "serialize_js_number")]
    pub x: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub y: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub width: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub height: f64,
    pub leaves: Vec<TreemapLeaf>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TreemapLayout {
    #[serde(serialize_with = "serialize_js_number")]
    pub width: f64,
    #[serde(serialize_with = "serialize_js_number")]
    pub height: f64,
    pub findings: u64,
    pub files: u64,
    pub directories: Vec<TreemapDirectory>,
}

#[derive(Clone, Debug)]
struct FileNode {
    path: String,
    weight: f64,
    findings: u64,
    severity: Severity,
    counts: TreemapSeverityCounts,
}

#[derive(Clone, Debug)]
struct LeafInput {
    path: Option<String>,
    label: String,
    severity: Severity,
    weight: f64,
    findings: u64,
    counts: TreemapSeverityCounts,
    hidden: u64,
}

/// ```typescript
/// compareText(left: string, right: string): number
/// ```
pub fn compare_text(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

/// ```typescript
/// total(values: readonly number[]): number
/// ```
pub fn total(values: &[f64]) -> f64 {
    values.iter().fold(0.0, |sum, value| sum + value)
}

/// ```typescript
/// emptyCounts(): Record<Severity, number>
/// ```
pub fn empty_counts() -> TreemapSeverityCounts {
    TreemapSeverityCounts {
        critical: 0,
        high: 0,
        medium: 0,
        low: 0,
        info: 0,
    }
}

fn js_max(values: &[f64]) -> f64 {
    let mut result = f64::NEG_INFINITY;
    for value in values {
        if value.is_nan() || result.is_nan() {
            return f64::NAN;
        }
        if *value > result {
            result = *value;
        }
    }
    result
}

fn js_min(values: &[f64]) -> f64 {
    let mut result = f64::INFINITY;
    for value in values {
        if value.is_nan() || result.is_nan() {
            return f64::NAN;
        }
        if *value < result {
            result = *value;
        }
    }
    result
}

fn js_max2(left: f64, right: f64) -> f64 {
    if left.is_nan() || right.is_nan() {
        f64::NAN
    } else if left > right {
        left
    } else {
        right
    }
}

fn js_round(value: f64) -> f64 {
    if !value.is_finite() {
        return value;
    }
    (value + 0.5).floor()
}

/// ```typescript
/// worstRatio(areas: readonly number[], side: number): number
/// ```
pub fn worst_ratio(areas: &[f64], side: f64) -> f64 {
    let area = total(areas);
    if area <= 0.0 || side <= 0.0 {
        return f64::INFINITY;
    }
    let largest = js_max(areas);
    let smallest = js_min(areas);
    js_max2(
        (side * side * largest) / (area * area),
        (area * area) / (side * side * smallest),
    )
}

/// ```typescript
/// placeRow(areas: readonly number[], box: TreemapBox, output: TreemapBox[]): TreemapBox
/// ```
pub fn place_row(areas: &[f64], box_: TreemapBox, output: &mut Vec<TreemapBox>) -> TreemapBox {
    let area = total(areas);
    if box_.width <= 0.0 || box_.height <= 0.0 || area <= 0.0 {
        for _ in areas {
            output.push(TreemapBox {
                x: box_.x,
                y: box_.y,
                width: 0.0,
                height: 0.0,
            });
        }
        return box_;
    }
    if box_.width >= box_.height {
        let thickness = area / box_.height;
        let mut y = box_.y;
        for item in areas {
            let height = item / thickness;
            output.push(TreemapBox {
                x: box_.x,
                y,
                width: thickness,
                height,
            });
            y += height;
        }
        return TreemapBox {
            x: box_.x + thickness,
            y: box_.y,
            width: box_.width - thickness,
            height: box_.height,
        };
    }
    let thickness = area / box_.width;
    let mut x = box_.x;
    for item in areas {
        let width = item / thickness;
        output.push(TreemapBox {
            x,
            y: box_.y,
            width,
            height: thickness,
        });
        x += width;
    }
    TreemapBox {
        x: box_.x,
        y: box_.y + thickness,
        width: box_.width,
        height: box_.height - thickness,
    }
}

/// ```typescript
/// squarify(weights: readonly number[], box: TreemapBox): TreemapBox[]
/// ```
pub fn squarify(weights: &[f64], box_: TreemapBox) -> Vec<TreemapBox> {
    let area = total(weights);
    if weights.is_empty() || area <= 0.0 || box_.width <= 0.0 || box_.height <= 0.0 {
        return Vec::new();
    }
    let scale = (box_.width * box_.height) / area;
    let areas: Vec<f64> = weights.iter().map(|weight| weight * scale).collect();
    let mut output = Vec::new();
    let mut remaining = box_;
    let mut row: Vec<f64> = Vec::new();
    for item in areas {
        let side = if remaining.width < remaining.height {
            remaining.width
        } else {
            remaining.height
        };
        let mut candidate = row.clone();
        candidate.push(item);
        if row.is_empty() || worst_ratio(&candidate, side) <= worst_ratio(&row, side) {
            row.push(item);
            continue;
        }
        remaining = place_row(&row, remaining, &mut output);
        row = vec![item];
    }
    if !row.is_empty() {
        place_row(&row, remaining, &mut output);
    }
    output
}

/// ```typescript
/// directoryOf(path: string): string
/// ```
pub fn directory_of(path: &str) -> String {
    let slash = path.rfind('/');
    let backslash = path.rfind('\\');
    let index = match (slash, backslash) {
        (Some(left), Some(right)) => Some(left.max(right)),
        (Some(index), None) | (None, Some(index)) => Some(index),
        (None, None) => None,
    };
    match index {
        Some(index) if index > 0 => path[..index].to_owned(),
        _ => ".".into(),
    }
}

/// ```typescript
/// basename(path: string): string
/// ```
pub fn basename(path: &str) -> String {
    let slash = path.rfind('/');
    let backslash = path.rfind('\\');
    let index = match (slash, backslash) {
        (Some(left), Some(right)) => Some(left.max(right)),
        (Some(index), None) | (None, Some(index)) => Some(index),
        (None, None) => None,
    };
    match index {
        None => path.to_owned(),
        Some(index) => path[index + 1..].to_owned(),
    }
}

/// ```typescript
/// highestSeverity(counts: Record<Severity, number>): Severity
/// ```
pub fn highest_severity(counts: &TreemapSeverityCounts) -> Severity {
    for severity in SEVERITY_VALUES.iter().rev() {
        if counts.get(severity) > 0 {
            return *severity;
        }
    }
    Severity::Info
}

/// ```typescript
/// severityCounts(counts: Record<Severity, number>): string
/// ```
pub fn severity_counts(counts: &TreemapSeverityCounts) -> String {
    let mut parts = Vec::new();
    for severity in SEVERITY_VALUES.iter().rev() {
        let count = counts.get(severity);
        if count > 0 {
            parts.push(format!("{} {count}", severity_name(severity)));
        }
    }
    parts.join(", ")
}

fn compare_weight_then_path(
    left_weight: f64,
    left_path: &str,
    right_weight: f64,
    right_path: &str,
) -> Ordering {
    let difference = right_weight - left_weight;
    if difference != 0.0 && !difference.is_nan() {
        if difference < 0.0 {
            Ordering::Less
        } else {
            Ordering::Greater
        }
    } else {
        compare_text(left_path, right_path)
    }
}

fn leaves_of(files: &[FileNode]) -> Vec<LeafInput> {
    let mut ordered = files.to_vec();
    ordered.sort_by(|left, right| {
        compare_weight_then_path(left.weight, &left.path, right.weight, &right.path)
    });
    let mut leaves: Vec<LeafInput> = ordered
        .iter()
        .take(TREEMAP_DIRECTORY_FILE_LIMIT)
        .map(|file| LeafInput {
            path: Some(file.path.clone()),
            label: basename(&file.path),
            severity: file.severity,
            weight: file.weight,
            findings: file.findings,
            counts: file.counts.clone(),
            hidden: 0,
        })
        .collect();
    let folded = &ordered[TREEMAP_DIRECTORY_FILE_LIMIT.min(ordered.len())..];
    if !folded.is_empty() {
        let mut counts = empty_counts();
        for file in folded {
            for severity in SEVERITY_VALUES {
                counts.add(&severity, file.counts.get(&severity));
            }
        }
        let folded_weight = total(&folded.iter().map(|file| file.weight).collect::<Vec<_>>());
        leaves.push(LeafInput {
            path: None,
            label: format!("{} more files", folded.len()),
            severity: highest_severity(&counts),
            weight: folded_weight,
            findings: folded.iter().map(|file| file.findings).sum(),
            counts,
            hidden: folded.len() as u64,
        });
    }
    leaves.sort_by(|left, right| {
        let left_key = left.path.as_deref().unwrap_or(&left.label);
        let right_key = right.path.as_deref().unwrap_or(&right.label);
        compare_weight_then_path(left.weight, left_key, right.weight, right_key)
    });
    leaves
}

/// ```typescript
/// treemapFileId(path: string): string
/// ```
pub fn treemap_file_id(path: &str) -> String {
    let digest = format!("{:x}", Sha256::digest(path.as_bytes()));
    format!("file-{}", &digest[..12])
}

/// ```typescript
/// dimension(value: number | undefined, minimum: number, fallback: number): number
/// ```
pub fn dimension(value: Option<f64>, minimum: f64, fallback: f64) -> f64 {
    match value {
        Some(value) if value.is_finite() => js_max2(minimum, js_round(value)),
        _ => fallback,
    }
}

/// ```typescript
/// layoutTreemap(findings: readonly TreemapFinding[], options: TreemapOptions = {}): TreemapLayout
/// ```
pub fn layout_treemap<F: TreemapFindingLike>(
    findings: &[F],
    options: Option<&TreemapOptions>,
) -> CoreResult<TreemapLayout> {
    let width = dimension(
        options.and_then(|options| options.width),
        320.0,
        TREEMAP_DEFAULT_WIDTH,
    );
    let height = dimension(
        options.and_then(|options| options.height),
        160.0,
        TREEMAP_DEFAULT_HEIGHT,
    );
    let mut by_path: IndexMap<String, FileNode> = IndexMap::new();
    for finding in findings {
        let path = finding.treemap_path()?;
        let severity = finding.treemap_severity()?;
        let node = by_path.entry(path.clone()).or_insert_with(|| FileNode {
            path,
            weight: 0.0,
            findings: 0,
            severity: Severity::Info,
            counts: empty_counts(),
        });
        node.counts.add(&severity, 1);
        node.findings += 1;
        node.weight += severity_weight(&severity);
    }
    let files = by_path.len() as u64;
    let total_findings = by_path.values().map(|node| node.findings).sum();
    let mut by_directory: IndexMap<String, Vec<FileNode>> = IndexMap::new();
    for mut node in by_path.into_values() {
        node.severity = highest_severity(&node.counts);
        let directory = directory_of(&node.path);
        by_directory.entry(directory).or_default().push(node);
    }
    struct DirectoryNode {
        path: String,
        weight: f64,
        findings: u64,
        files: Vec<FileNode>,
    }
    let mut directories: Vec<DirectoryNode> = by_directory
        .into_iter()
        .map(|(path, files)| {
            let weight = total(&files.iter().map(|file| file.weight).collect::<Vec<_>>());
            let findings = files.iter().map(|file| file.findings).sum();
            DirectoryNode {
                path,
                weight,
                findings,
                files,
            }
        })
        .collect();
    directories.sort_by(|left, right| {
        compare_weight_then_path(left.weight, &left.path, right.weight, &right.path)
    });
    let boxes = squarify(
        &directories
            .iter()
            .map(|directory| directory.weight)
            .collect::<Vec<_>>(),
        TreemapBox {
            x: 0.0,
            y: 0.0,
            width,
            height,
        },
    );
    let directories = directories
        .into_iter()
        .enumerate()
        .map(|(index, directory)| {
            let box_ = boxes.get(index).copied().unwrap_or_else(TreemapBox::zero);
            let leaves = leaves_of(&directory.files);
            TreemapDirectory {
                path: directory.path,
                weight: directory.weight,
                findings: directory.findings,
                x: box_.x,
                y: box_.y,
                width: box_.width,
                height: box_.height,
                leaves: place_leaves(&leaves, box_),
            }
        })
        .collect();
    Ok(TreemapLayout {
        width,
        height,
        findings: total_findings,
        files,
        directories,
    })
}

pub fn layout_treemap_value(
    findings: &[Value],
    options: Option<&Value>,
) -> CoreResult<TreemapLayout> {
    layout_treemap(findings, Some(&TreemapOptions::from_value(options)))
}

const DIRECTORY_PAD: f64 = 2.0;
const DIRECTORY_HEADER: f64 = 14.0;
const LABELLED_DIRECTORY_WIDTH: f64 = 48.0;
const LABELLED_DIRECTORY_HEIGHT: f64 = 30.0;

fn place_leaves(leaves: &[LeafInput], directory: TreemapBox) -> Vec<TreemapLeaf> {
    let labelled = directory.width >= LABELLED_DIRECTORY_WIDTH
        && directory.height >= LABELLED_DIRECTORY_HEIGHT;
    let top = if labelled {
        DIRECTORY_HEADER
    } else {
        DIRECTORY_PAD
    };
    let box_ = TreemapBox {
        x: directory.x + DIRECTORY_PAD,
        y: directory.y + top,
        width: js_max2(0.0, directory.width - DIRECTORY_PAD * 2.0),
        height: js_max2(0.0, directory.height - top - DIRECTORY_PAD),
    };
    let boxes = squarify(
        &leaves.iter().map(|leaf| leaf.weight).collect::<Vec<_>>(),
        box_,
    );
    leaves
        .iter()
        .enumerate()
        .map(|(index, leaf)| {
            let box_ = boxes.get(index).copied().unwrap_or(box_);
            TreemapLeaf {
                path: leaf.path.clone(),
                label: leaf.label.clone(),
                severity: leaf.severity,
                weight: leaf.weight,
                findings: leaf.findings,
                counts: leaf.counts.clone(),
                hidden: leaf.hidden,
                x: box_.x,
                y: box_.y,
                width: box_.width,
                height: box_.height,
            }
        })
        .collect()
}

/// ```typescript
/// escape(value: string): string
/// ```
pub fn escape(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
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

/// ```typescript
/// coordinate(value: number): string
/// ```
pub fn coordinate(value: f64) -> String {
    js_number(js_round(value * 100.0) / 100.0)
}

/// ```typescript
/// fitLabel(text: string, width: number, size = 10): string | undefined
/// ```
pub fn fit_label(text: &str, width: f64, size: f64) -> Option<String> {
    let max = ((width - 8.0) / (size * 0.62)).floor();
    if max < 4.0 {
        return None;
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    if (units.len() as f64) <= max {
        return Some(text.to_owned());
    }
    let keep = (max - 1.0).max(0.0) as usize;
    let mut label = String::from_utf16_lossy(&units[..keep.min(units.len())]);
    label.push('…');
    Some(label)
}

/// ```typescript
/// cellTitle(leaf: TreemapLeaf, directory: string): string
/// ```
pub fn cell_title(leaf: &TreemapLeaf, directory: &str) -> String {
    let noun = if leaf.findings == 1 {
        "finding"
    } else {
        "findings"
    };
    let subject = match &leaf.path {
        Some(path) => path.clone(),
        None => format!("{} more files in {directory}", leaf.hidden),
    };
    format!(
        "{subject}: {} {noun} ({})",
        leaf.findings,
        severity_counts(&leaf.counts)
    )
}

/// ```typescript
/// renderLeaf(leaf: TreemapLeaf, directory: string): string
/// ```
pub fn render_leaf(leaf: &TreemapLeaf, directory: &str) -> String {
    if leaf.width < 1.0 || leaf.height < 1.0 {
        return String::new();
    }
    let title = cell_title(leaf, directory);
    let label = if leaf.width >= 44.0 && leaf.height >= 14.0 {
        fit_label(&leaf.label, leaf.width, 10.0)
    } else {
        None
    };
    let text = match label {
        None => String::new(),
        Some(label) => format!(
            "<text x=\"{}\" y=\"{}\">{}</text>",
            coordinate(leaf.x + 4.0),
            coordinate(leaf.y + 12.0),
            escape(&label)
        ),
    };
    let shape = format!(
        "<rect class=\"tm-fill\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>",
        coordinate(leaf.x),
        coordinate(leaf.y),
        coordinate(leaf.width),
        coordinate(leaf.height)
    );
    let severity = severity_name(&leaf.severity);
    match &leaf.path {
        None => format!(
            "<g class=\"tm-cell {severity} tm-collapsed\" tabindex=\"0\" role=\"img\" aria-label=\"{}\"><title>{}</title>{shape}{text}</g>",
            escape(&title),
            escape(&title)
        ),
        Some(path) => format!(
            "<a class=\"tm-cell {severity} tm-file\" href=\"#{}\" tabindex=\"0\"><title>{}</title>{shape}{text}</a>",
            treemap_file_id(path),
            escape(&title)
        ),
    }
}

/// ```typescript
/// paletteVariables(scheme: "light" | "dark"): string
/// ```
pub fn palette_variables(scheme: &str) -> String {
    SEVERITY_VALUES
        .iter()
        .filter_map(|severity| {
            let (fill, text) = palette_color(scheme, severity)?;
            let name = severity_name(severity);
            Some(format!("--tm-{name}:{fill};--tm-{name}-text:{text}"))
        })
        .collect::<Vec<_>>()
        .join(";")
}

pub fn treemap_style() -> String {
    let mut lines = vec![
        format!(
            ".offing-treemap{{--tm-bg:#FFFFFF;--tm-frame:#d0d7de;--tm-label:#57606a;{}}}",
            palette_variables("light")
        ),
        format!(
            "@media (prefers-color-scheme:dark){{.offing-treemap{{--tm-bg:#0d1117;--tm-frame:#30363d;--tm-label:#8b949e;{}}}}}",
            palette_variables("dark")
        ),
        ".offing-treemap{font-family:Verdana,Geneva,DejaVu Sans,sans-serif}".into(),
        ".offing-treemap text{font-size:10px}".into(),
        ".offing-treemap .tm-fill{stroke:var(--tm-bg);stroke-width:1.5}".into(),
        ".offing-treemap .tm-dir-frame{fill:none;stroke:var(--tm-frame)}".into(),
        ".offing-treemap .tm-dir-label{fill:var(--tm-label);font-size:9px;font-weight:600}".into(),
        ".offing-treemap .tm-cell:focus{outline:none}".into(),
        ".offing-treemap .tm-cell:focus .tm-fill{stroke:var(--tm-label);stroke-width:2}".into(),
    ];
    for severity in SEVERITY_VALUES {
        let name = severity_name(&severity);
        lines.push(format!(
            ".offing-treemap .tm-cell.{name} .tm-fill{{fill:var(--tm-{name})}}.offing-treemap .tm-cell.{name} text{{fill:var(--tm-{name}-text)}}"
        ));
    }
    lines.join("\n")
}

/// ```typescript
/// renderDirectory(directory: TreemapDirectory): string
/// ```
pub fn render_directory(directory: &TreemapDirectory) -> String {
    if directory.width < 1.0 || directory.height < 1.0 {
        return String::new();
    }
    let labelled = directory.width >= LABELLED_DIRECTORY_WIDTH
        && directory.height >= LABELLED_DIRECTORY_HEIGHT;
    let label = if labelled {
        fit_label(&directory.path, directory.width, 9.0)
    } else {
        None
    };
    let mut parts = vec![
        "<g class=\"tm-dir\">".to_owned(),
        format!(
            "<rect class=\"tm-dir-frame\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>",
            coordinate(directory.x),
            coordinate(directory.y),
            coordinate(directory.width),
            coordinate(directory.height)
        ),
    ];
    if let Some(label) = label {
        parts.push(format!(
            "<text class=\"tm-dir-label\" x=\"{}\" y=\"{}\">{}</text>",
            coordinate(directory.x + 4.0),
            coordinate(directory.y + 10.0),
            escape(&label)
        ));
    }
    for leaf in &directory.leaves {
        parts.push(render_leaf(leaf, &directory.path));
    }
    parts.push("</g>".into());
    parts.join("")
}

/// ```typescript
/// renderTreemapSvg(findings: readonly TreemapFinding[], options: TreemapOptions = {}): string
/// ```
pub fn render_treemap_svg<F: TreemapFindingLike>(
    findings: &[F],
    options: Option<&TreemapOptions>,
) -> CoreResult<String> {
    let layout = layout_treemap(findings, options)?;
    if layout.directories.is_empty() {
        return Ok(String::new());
    }
    let description = format!(
        "{} findings across {} files in {} directories. Areas are weighted by severity (critical 8, high 4, medium 2, low 1, info 0.5); color is the highest severity.",
        layout.findings,
        layout.files,
        layout.directories.len()
    );
    let width = js_number(layout.width);
    let height = js_number(layout.height);
    let mut parts = vec![
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\" role=\"img\" aria-labelledby=\"treemap-title treemap-desc\" class=\"offing-treemap\">"
        ),
        "<title id=\"treemap-title\">Findings by file</title>".into(),
        format!("<desc id=\"treemap-desc\">{}</desc>", escape(&description)),
        format!("<style>{}</style>", treemap_style()),
        "<rect class=\"tm-background\" width=\"100%\" height=\"100%\" fill=\"var(--tm-bg)\"/>"
            .into(),
    ];
    for directory in &layout.directories {
        parts.push(render_directory(directory));
    }
    parts.push("</svg>".into());
    Ok(parts.join(""))
}

pub fn render_treemap_svg_value(findings: &[Value], options: Option<&Value>) -> CoreResult<String> {
    render_treemap_svg(findings, Some(&TreemapOptions::from_value(options)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn finding(path: &str, severity: &str) -> Value {
        json!({"location": {"path": path}, "severity": severity})
    }

    #[test]
    fn same_findings_produce_same_layout_and_svg_in_any_order() {
        let findings = vec![
            finding("src/b.ts", "high"),
            finding("src/a.ts", "critical"),
            finding("src/a.ts", "low"),
            finding("package.json", "medium"),
            finding("src/deep/c.ts", "info"),
        ];
        let layout = layout_treemap(&findings, None).unwrap();
        assert_eq!(layout.findings, 5);
        assert_eq!(layout.files, 4);
        assert_eq!(layout.directories[0].path, "src");
        assert_eq!(layout.directories[0].weight, 13.0);
        assert_eq!(layout.directories[0].width, 603.8709677419355);
        assert_eq!(layout.directories[0].leaves[0].width, 415.2952853598015);
        assert_eq!(layout.directories[1].path, ".");
        assert_eq!(layout.directories[1].height, 288.00000000000006);
        assert_eq!(layout.directories[2].path, "src/deep");
        assert_eq!(layout.directories[2].height, 71.99999999999994);
        assert_eq!(layout_treemap(&findings, None).unwrap(), layout);
        let reversed: Vec<Value> = findings.iter().rev().cloned().collect();
        assert_eq!(layout_treemap(&reversed, None).unwrap(), layout);
        let svg = render_treemap_svg(&findings, None).unwrap();
        assert_eq!(render_treemap_svg(&reversed, None).unwrap(), svg);
        assert!(
            svg.starts_with(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"360\""
            )
        );
        assert!(svg.ends_with("</svg>"));
    }

    #[test]
    fn file_and_directory_areas_and_weights_match_the_heatmap_contract() {
        let findings = vec![
            finding("src/critical.ts", "critical"),
            finding("src/critical.ts", "critical"),
            finding("src/high.ts", "high"),
            finding("src/medium.ts", "medium"),
            finding("src/low.ts", "low"),
            finding("src/info.ts", "info"),
            finding("docs/guide.md", "critical"),
            finding("package.json", "medium"),
        ];
        let layout = layout_treemap(&findings, None).unwrap();
        assert_eq!(layout.width, 720.0);
        assert_eq!(layout.height, 360.0);
        assert_eq!(layout.findings, 8);
        assert_eq!(layout.files, 7);
        let directory = layout
            .directories
            .iter()
            .find(|directory| directory.path == "src")
            .unwrap();
        let inner: f64 = directory
            .leaves
            .iter()
            .map(|leaf| leaf.width * leaf.height)
            .sum();
        for leaf in &directory.leaves {
            let ratio = (leaf.width * leaf.height) / inner;
            assert!((ratio - leaf.weight / directory.weight).abs() <= 0.01);
        }
        let critical = directory
            .leaves
            .iter()
            .find(|leaf| leaf.path.as_deref() == Some("src/critical.ts"))
            .unwrap();
        assert_eq!(critical.weight, 16.0);
        assert_eq!(critical.severity, Severity::Critical);
        assert_eq!(critical.label, "critical.ts");
        let info = directory
            .leaves
            .iter()
            .find(|leaf| leaf.path.as_deref() == Some("src/info.ts"))
            .unwrap();
        assert_eq!(info.weight, 0.5);
        assert_eq!(severity_counts(&critical.counts), "critical 2");
        assert_eq!(treemap_constants()["weight"]["critical"], json!(8));
        assert_eq!(treemap_constants()["limit"], json!(200));
    }

    #[test]
    fn folds_small_files_past_the_directory_limit() {
        let files: Vec<Value> = (0..TREEMAP_DIRECTORY_FILE_LIMIT + 5)
            .map(|index| {
                let name = format!("src/file-{index:03}.ts");
                if index < TREEMAP_DIRECTORY_FILE_LIMIT {
                    finding(&name, "high")
                } else {
                    finding(&name, "medium")
                }
            })
            .collect();
        let layout = layout_treemap(&files, None).unwrap();
        let directory = &layout.directories[0];
        assert_eq!(directory.leaves.len(), TREEMAP_DIRECTORY_FILE_LIMIT + 1);
        let collapsed = directory
            .leaves
            .iter()
            .find(|leaf| leaf.path.is_none())
            .unwrap();
        assert_eq!(collapsed.label, "5 more files");
        assert_eq!(collapsed.hidden, 5);
        assert_eq!(collapsed.weight, 10.0);
        assert_eq!(collapsed.findings, 5);
        assert_eq!(collapsed.severity, Severity::Medium);
        assert!(
            directory
                .leaves
                .iter()
                .any(|leaf| leaf.path.as_deref() == Some("src/file-199.ts"))
        );
        assert!(
            !directory
                .leaves
                .iter()
                .any(|leaf| leaf.path.as_deref() == Some("src/file-204.ts"))
        );
        let svg = render_treemap_svg(&files, None).unwrap();
        assert!(svg.contains("<title>5 more files in src: 5 findings (medium 5)</title>"));
    }

    #[test]
    fn renders_escaped_svg_with_links_and_coordinates() {
        assert_eq!(treemap_file_id("package.json"), "file-7ae45ad102ea");
        assert_eq!(treemap_file_id("src/a.ts"), "file-072fc23b941d");
        assert_eq!(treemap_file_id("src/é.ts"), "file-f73116c0f5d0");
        assert_eq!(coordinate(514.285714), "514.29");
        assert_eq!(coordinate(2.0), "2");
        assert_eq!(
            escape("<script>alert(\"x\")</script> & 'q'"),
            "&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt; &amp; &apos;q&apos;"
        );
        assert_eq!(fit_label("package.json", 44.0, 10.0), Some("pack…".into()));
        assert_eq!(
            fit_label("package.json", 200.0, 10.0),
            Some("package.json".into())
        );
        assert_eq!(fit_label("x", 10.0, 10.0), None);
        let findings = vec![
            finding("src/a.ts", "high"),
            finding("package.json", "critical"),
        ];
        let svg = render_treemap_svg(&findings, None).unwrap();
        assert!(svg.contains("<title>src/a.ts: 1 finding (high 1)</title>"));
        assert!(svg.contains("<title>package.json: 1 finding (critical 1)</title>"));
        assert!(svg.contains("href=\"#file-7ae45ad102ea\""));
        assert!(svg.contains("tabindex=\"0\""));
        assert!(svg.contains(".tm-cell.medium .tm-fill{fill:var(--tm-medium)}"));
        let urls: Vec<&str> = svg
            .match_indices("http")
            .map(|(index, _)| &svg[index..index + 26.min(svg.len() - index)])
            .filter(|part| part.starts_with("http://www.w3.org/2000/"))
            .collect();
        assert_eq!(urls.len(), 1);
    }

    #[test]
    fn options_set_canvas_with_readable_minimums_and_empty_has_no_svg() {
        let findings = vec![finding("src/a.ts", "high")];
        let large = layout_treemap(
            &findings,
            Some(&TreemapOptions {
                width: Some(900.0),
                height: Some(500.0),
            }),
        )
        .unwrap();
        assert_eq!(large.width, 900.0);
        assert_eq!(large.height, 500.0);
        let svg = render_treemap_svg(
            &findings,
            Some(&TreemapOptions {
                width: Some(900.0),
                height: Some(500.0),
            }),
        )
        .unwrap();
        assert!(svg.contains("width=\"900\" height=\"500\" viewBox=\"0 0 900 500\""));
        let small = layout_treemap(
            &findings,
            Some(&TreemapOptions {
                width: Some(100.0),
                height: Some(80.0),
            }),
        )
        .unwrap();
        assert_eq!(small.width, 320.0);
        assert_eq!(small.height, 160.0);
        assert_eq!(
            layout_treemap(&[] as &[Value], None)
                .unwrap()
                .directories
                .len(),
            0
        );
        assert_eq!(render_treemap_svg(&[] as &[Value], None).unwrap(), "");
    }

    #[test]
    fn squarify_fills_the_box_and_handles_degenerate_inputs() {
        let boxes = squarify(
            &[8.0, 4.0, 2.0],
            TreemapBox {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 50.0,
            },
        );
        let area: f64 = boxes.iter().map(|box_| box_.width * box_.height).sum();
        assert!((area - 5000.0).abs() < 0.001);
        assert!(squarify(&[], TreemapBox::zero()).is_empty());
        assert!(
            squarify(
                &[0.0],
                TreemapBox {
                    x: 0.0,
                    y: 0.0,
                    width: 10.0,
                    height: 10.0,
                }
            )
            .is_empty()
        );
        assert_eq!(worst_ratio(&[1.0], 0.0), f64::INFINITY);
        assert_eq!(directory_of("package.json"), ".");
        assert_eq!(directory_of("a/b/c.ts"), "a/b");
        assert_eq!(basename("a/b/c.ts"), "c.ts");
    }
}
