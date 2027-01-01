//! Port of `src/inventory/command.ts`.

use std::io::IsTerminal;

use sha2::{Digest, Sha256};

use crate::port::config::load_config;
use crate::port::offing_error::{PortError, PortResult};

use super::index::{inventory_importers, run_built_in_inventory};
use super::types::{InventoryReport, InventoryResult};

pub const INVENTORY_USAGE: &str = "Usage: offing inventory <file>... [--format auto|<importer-id>] [--json] [--fail-on <severity|none>] [--redact]";
const DIM: &str = "\u{1b}[2m";
const RESET: &str = "\u{1b}[0m";
const SEVERITY_VALUES: [&str; 5] = ["info", "low", "medium", "high", "critical"];

/// The error thrown for an invalid inventory invocation.
pub fn inventory_usage_error_new(message: &str) -> PortError {
    PortError::named("InventoryUsageError", "invalid-argument", message)
}

fn usage_error(message: impl Into<String>) -> PortError {
    inventory_usage_error_new(&message.into())
}

/// ```typescript
/// redactResource(resource: string): string
/// ```
pub fn redact_resource(resource: &str) -> String {
    let digest = Sha256::digest(resource.as_bytes());
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    hex[..12].to_owned()
}

/// ```typescript
/// redactReport(report: InventoryReport): InventoryReport
/// ```
pub fn redact_report(report: &InventoryReport) -> InventoryReport {
    InventoryReport {
        schema_version: report.schema_version.clone(),
        results: report
            .results
            .iter()
            .map(|result| {
                let mut item = result.item.clone();
                item.resource = redact_resource(&item.resource);
                InventoryResult {
                    item,
                    check: result.check.clone(),
                }
            })
            .collect(),
        unrecognized: report.unrecognized.clone(),
    }
}

fn row(result: &InventoryResult, with_rules: bool) -> String {
    let item = &result.item;
    let version = item.version.as_deref().unwrap_or("-");
    if !with_rules {
        return format!("  {}  {}  {}", item.resource, version, item.pointer);
    }
    let rules = result
        .check
        .get("findings")
        .and_then(serde_json::Value::as_array)
        .map(|findings| {
            findings
                .iter()
                .filter_map(|finding| finding.get("ruleId").and_then(serde_json::Value::as_str))
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_default();
    let status = result
        .check
        .get("status")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    format!(
        "  {}  {}  {}  {}  {}",
        item.resource, version, status, rules, item.pointer
    )
}

/// ```typescript
/// renderInventoryText(report: InventoryReport, options: { color?: boolean } = {}): string
/// ```
pub fn render_inventory_text(report: &InventoryReport, color: Option<bool>) -> String {
    let color = color.unwrap_or_else(|| {
        std::io::stdout().is_terminal()
            && std::env::var("NO_COLOR")
                .map(|value| value.is_empty())
                .unwrap_or(true)
    });
    let dim = |text: String| {
        if color {
            format!("{DIM}{text}{RESET}")
        } else {
            text
        }
    };
    let affected: Vec<&InventoryResult> = report
        .results
        .iter()
        .filter(|result| {
            result
                .check
                .get("status")
                .and_then(serde_json::Value::as_str)
                == Some("affected")
        })
        .collect();
    let checked: Vec<&InventoryResult> = report
        .results
        .iter()
        .filter(|result| {
            matches!(
                result
                    .check
                    .get("status")
                    .and_then(serde_json::Value::as_str),
                Some("version-dependent" | "not-affected")
            )
        })
        .collect();
    let no_data: Vec<&InventoryResult> = report
        .results
        .iter()
        .filter(|result| {
            result
                .check
                .get("status")
                .and_then(serde_json::Value::as_str)
                == Some("no-data")
        })
        .collect();
    let mut lines: Vec<String> = Vec::new();
    if affected.is_empty() {
        lines.push("No affected items in the files read.".into());
    } else {
        let mut file = String::new();
        for result in affected {
            if result.item.file != file {
                file = result.item.file.clone();
                lines.push(file.clone());
            }
            lines.push(row(result, true));
        }
    }
    if !checked.is_empty() {
        lines.push(String::new());
        lines.push(dim("Checked, not affected".into()));
        for result in checked {
            lines.push(row(result, true));
        }
    }
    if !no_data.is_empty() {
        lines.push(String::new());
        lines.push(dim(
            "No lifecycle data (not a statement that it is safe)".into()
        ));
        for result in no_data {
            lines.push(row(result, false));
        }
    }
    if !report.unrecognized.is_empty() {
        lines.push(String::new());
        lines.push(dim("Unrecognized files".into()));
        for file in &report.unrecognized {
            lines.push(format!("  {file}"));
        }
    }
    format!("{}\n", lines.join("\n"))
}

#[derive(Clone, Debug, PartialEq)]
pub struct InventoryOptions {
    pub files: Vec<String>,
    pub format: String,
    pub json: bool,
    pub redact: bool,
    pub fail_on: Option<String>,
}

/// ```typescript
/// parseArguments(args: string[]): InventoryOptions
/// ```
pub fn parse_arguments(args: &[String]) -> PortResult<InventoryOptions> {
    let mut files = Vec::new();
    let mut format = "auto".to_owned();
    let mut json = false;
    let mut redact = false;
    let mut fail_on = None;
    let mut consumed = 0usize;
    for (index, argument) in args.iter().enumerate() {
        if consumed > 0 {
            consumed -= 1;
            continue;
        }
        if argument == "--json" {
            json = true;
        } else if argument == "--redact" {
            redact = true;
        } else if argument == "--format" || argument == "--fail-on" {
            let value = args.get(index + 1);
            if value.is_none() || value.is_some_and(|value| value.starts_with('-')) {
                return Err(usage_error(INVENTORY_USAGE));
            }
            let value = value.cloned().unwrap_or_default();
            if argument == "--format" {
                format = value;
            } else {
                fail_on = Some(value);
            }
            consumed = 1;
        } else if argument.starts_with('-') {
            return Err(usage_error(INVENTORY_USAGE));
        } else {
            files.push(argument.clone());
        }
    }
    if files.is_empty() {
        return Err(usage_error(INVENTORY_USAGE));
    }
    Ok(InventoryOptions {
        files,
        format,
        json,
        redact,
        fail_on,
    })
}

/// ```typescript
/// gateOf(option: string | undefined, configured: Severity | "none" | undefined): Severity | "none"
/// ```
pub fn gate_of(option: Option<&str>, configured: Option<&str>) -> PortResult<String> {
    let gate = option.or(configured).unwrap_or("high");
    if gate != "none" && !SEVERITY_VALUES.contains(&gate) {
        return Err(usage_error(format!(
            "Unknown severity for --fail-on: {gate} (expected none, {}).",
            SEVERITY_VALUES.join(", ")
        )));
    }
    Ok(gate.to_owned())
}

/// ```typescript
/// reachesGate(results: readonly InventoryResult[], gate: Severity | "none"): boolean
/// ```
pub fn reaches_gate(results: &[InventoryResult], gate: &str) -> bool {
    if gate == "none" {
        return false;
    }
    let Some(threshold) = SEVERITY_VALUES.iter().position(|value| *value == gate) else {
        return false;
    };
    results.iter().any(|result| {
        let status = result
            .check
            .get("status")
            .and_then(serde_json::Value::as_str);
        let severity = result
            .check
            .get("severity")
            .and_then(serde_json::Value::as_str);
        status == Some("affected")
            && severity
                .and_then(|severity| SEVERITY_VALUES.iter().position(|value| *value == severity))
                .is_some_and(|index| index >= threshold)
    })
}

/// ```typescript
/// readableFile(file: string): Promise<boolean>
/// ```
pub fn readable_file(file: &str) -> bool {
    std::fs::metadata(file)
        .map(|metadata| metadata.is_file())
        .unwrap_or(false)
        && std::fs::File::open(file).is_ok()
}

/// ```typescript
/// inventoryCommand(args: string[]): Promise<number>
/// ```
pub fn inventory_command(args: &[String]) -> PortResult<i64> {
    let options = parse_arguments(args)?;
    let configured = match load_config(None) {
        Ok(config) => config.and_then(|config| {
            config
                .get("failOn")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        }),
        Err(error) if error.name == "ConfigError" => return Err(usage_error(error.message)),
        Err(error) => return Err(error),
    };
    let gate = gate_of(options.fail_on.as_deref(), configured.as_deref())?;
    let importers = inventory_importers();
    if options.format != "auto"
        && !importers.iter().any(|importer| {
            crate::port::inventory::types::InventoryImporter::id(importer) == options.format
        })
    {
        let ids: Vec<&str> = importers
            .iter()
            .map(crate::port::inventory::types::InventoryImporter::id)
            .collect();
        return Err(usage_error(format!(
            "Unknown importer for --format: {}. Use auto{}.",
            options.format,
            if ids.is_empty() {
                String::new()
            } else {
                format!(" or one of: {}", ids.join(", "))
            }
        )));
    }
    let mut open = Vec::new();
    let mut unreadable = Vec::new();
    for file in &options.files {
        if readable_file(file) {
            open.push(file.clone());
        } else {
            unreadable.push(file.clone());
        }
    }
    let report = run_built_in_inventory(
        &open,
        if options.format == "auto" {
            None
        } else {
            Some(options.format.as_str())
        },
    )?;
    let shown = if options.redact {
        redact_report(&report)
    } else {
        report.clone()
    };
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&shown).unwrap_or_else(|_| "{}".into())
        );
    } else {
        print!("{}", render_inventory_text(&shown, None));
    }
    for file in &unreadable {
        eprintln!("{file} could not be read.");
    }
    if !unreadable.is_empty() || !report.unrecognized.is_empty() {
        return Ok(2);
    }
    Ok(if reaches_gate(&report.results, &gate) {
        1
    } else {
        0
    })
}
