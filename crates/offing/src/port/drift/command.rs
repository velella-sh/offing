//! Port of `src/drift/command.ts`.

use std::collections::HashMap;
use std::io::Write;

use indexmap::IndexMap;
use serde_json::Value;

use crate::port::agent_instructions::render_diff;
use crate::port::inventory::command::redact_resource;
use crate::port::offing_error::{PortError, PortResult, js_resolve};
use crate::port::required::js_number;

pub const DRIFT_USAGE: &str = "Usage: offing drift [path] [--json] [--check] [--runtime <id>] [--align <release>]\n       offing drift [path] --inventory <file> [--inventory <file>]... [--json] [--check] [--redact]";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriftOptions {
    pub path: String,
    pub json: bool,
    pub check: bool,
    pub runtime: Option<String>,
    pub align: Option<String>,
    pub inventory: Vec<String>,
    pub redact: bool,
}

/// ```typescript
/// new(message: string)
/// ```
pub fn drift_usage_error_new(message: &str) -> PortError {
    PortError::named("DriftUsageError", "invalid-argument", message)
}

fn usage_error(message: impl Into<String>) -> PortError {
    drift_usage_error_new(&message.into())
}

fn check_combination(options: &DriftOptions) -> PortResult<()> {
    if options.align.is_some() && options.runtime.is_none() {
        return Err(usage_error("--align requires --runtime."));
    }
    if !options.inventory.is_empty() && options.runtime.is_some() {
        return Err(usage_error(
            "--inventory cannot be combined with --runtime or --align.",
        ));
    }
    if options.redact && options.inventory.is_empty() {
        return Err(usage_error("--redact requires --inventory."));
    }
    Ok(())
}

/// ```typescript
/// parseOptions(args: string[]): DriftOptions
/// ```
pub fn parse_options(args: &[String]) -> PortResult<DriftOptions> {
    let mut options = DriftOptions {
        path: ".".into(),
        ..DriftOptions::default()
    };
    let mut positioned = false;
    let mut index = 0usize;
    while index < args.len() {
        let argument = &args[index];
        if argument == "--json" {
            options.json = true;
        } else if argument == "--check" {
            options.check = true;
        } else if argument == "--redact" {
            options.redact = true;
        } else if argument == "--runtime" || argument == "--align" || argument == "--inventory" {
            let value = args.get(index + 1);
            if value.is_none() || value.is_some_and(|value| value.starts_with('-')) {
                return Err(usage_error(format!("{argument} needs a value.")));
            }
            let value = value.cloned().unwrap_or_default();
            match argument.as_str() {
                "--runtime" => options.runtime = Some(value),
                "--align" => options.align = Some(value),
                _ => options.inventory.push(value),
            }
            index += 1;
        } else if argument.starts_with('-') {
            return Err(usage_error(format!("Unknown option: {argument}")));
        } else if positioned {
            return Err(usage_error(format!("Unexpected argument: {argument}")));
        } else {
            options.path = argument.clone();
            positioned = true;
        }
        index += 1;
    }
    check_combination(&options)?;
    Ok(options)
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn number_text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_f64)
        .map(js_number)
        .unwrap_or_else(|| "undefined".into())
}

/// ```typescript
/// renderText(report: DriftReport): string
/// ```
pub fn render_text(report: &Value) -> String {
    let runtimes = report
        .get("runtimes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if runtimes.is_empty() {
        return "No runtime pins found.".into();
    }
    runtimes
        .iter()
        .map(|runtime| {
            let mut lines = vec![text(runtime, "runtime").to_owned()];
            for pin in runtime
                .get("pins")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
            {
                let kind = if text(&pin, "kind") == "floor" {
                    "floor"
                } else {
                    "pin"
                };
                let value = match pin.get("release").and_then(Value::as_str) {
                    Some(release) => release.to_owned(),
                    None => format!(
                        "unresolved: {}",
                        pin.get("unresolved")
                            .and_then(Value::as_str)
                            .unwrap_or("unknown")
                    ),
                };
                lines.push(format!(
                    "  {}:{}  {}  {}  ({kind}, {value})",
                    text(&pin, "path"),
                    number_text(&pin, "line"),
                    text(&pin, "source"),
                    text(&pin, "raw")
                ));
            }
            let releases = runtime
                .get("releases")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if !releases.is_empty() {
                let joined: Vec<&str> = releases.iter().filter_map(Value::as_str).collect();
                lines.push(format!("  releases: {}", joined.join(", ")));
            }
            if runtime.get("drifted").and_then(Value::as_bool) == Some(true) {
                lines.push("  DRIFT".into());
            }
            for conflict in runtime
                .get("floorConflicts")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
            {
                lines.push(format!(
                    "  floor conflict: {}:{} {} {} needs {}",
                    text(&conflict, "path"),
                    number_text(&conflict, "line"),
                    text(&conflict, "source"),
                    text(&conflict, "raw"),
                    text(&conflict, "release")
                ));
            }
            lines.join("\n")
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A collector that can rewrite one pin line during alignment.
pub type AlignFn = Box<dyn Fn(&Value, &str, &str) -> Option<String>>;

pub struct AlignCollector {
    pub runtime: String,
    pub align: Option<AlignFn>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AlignFile {
    pub source: String,
    pub lines: Vec<String>,
}

/// ```typescript
/// readAlignFile(root: string, path: string): Promise<AlignFile | undefined>
/// ```
pub fn read_align_file(root: &str, path: &str) -> Option<AlignFile> {
    let absolute = js_resolve(&[root, path]);
    let contents = std::fs::read_to_string(absolute).ok()?;
    let source = contents.strip_suffix('\n').unwrap_or(&contents).to_owned();
    let lines = source.split('\n').map(str::to_owned).collect();
    Some(AlignFile { source, lines })
}

fn align_pin(
    root: &str,
    files: &mut IndexMap<String, AlignFile>,
    refused: &mut Vec<Value>,
    pin: &Value,
    collector: Option<&AlignCollector>,
    release: &str,
) {
    if pin.get("release").and_then(Value::as_str) == Some(release) {
        return;
    }
    let Some(align) = collector.and_then(|collector| collector.align.as_deref()) else {
        refused.push(pin.clone());
        return;
    };
    let path = text(pin, "path").to_owned();
    if !files.contains_key(&path) {
        let Some(file) = read_align_file(root, &path) else {
            refused.push(pin.clone());
            return;
        };
        files.insert(path.clone(), file);
    }
    let line_number = pin.get("line").and_then(Value::as_f64).unwrap_or(0.0);
    let index = line_number - 1.0;
    let file = files.get(&path).expect("align file");
    let line_text = if index >= 0.0 && (index as usize) < file.lines.len() {
        Some(file.lines[index as usize].clone())
    } else {
        None
    };
    let replacement = line_text
        .as_deref()
        .and_then(|line_text| align(pin, line_text, release));
    let Some(line_text) = line_text else {
        refused.push(pin.clone());
        return;
    };
    let Some(replacement) = replacement else {
        refused.push(pin.clone());
        return;
    };
    if replacement == line_text {
        refused.push(pin.clone());
        return;
    }
    if let Some(file) = files.get_mut(&path)
        && (index as usize) < file.lines.len()
    {
        file.lines[index as usize] = replacement;
    }
}

/// ```typescript
/// collectAlignments(root: string, report: DriftReport, release: string): Promise<{ files: Map<string, AlignFile>; refused: RuntimePin[] }>
/// ```
pub fn collect_alignments(
    root: &str,
    report: &Value,
    release: &str,
    collectors: &[AlignCollector],
) -> PortResult<(IndexMap<String, AlignFile>, Vec<Value>)> {
    let runtimes = report
        .get("runtimes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut by_runtime: HashMap<String, &AlignCollector> = HashMap::new();
    for collector in collectors {
        if runtimes
            .iter()
            .any(|runtime| text(runtime, "runtime") == collector.runtime)
        {
            by_runtime.insert(collector.runtime.clone(), collector);
        }
    }
    let mut refused = Vec::new();
    let mut files = IndexMap::new();
    for runtime in &runtimes {
        let collector = by_runtime.get(text(runtime, "runtime")).copied();
        for pin in runtime
            .get("pins")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            align_pin(root, &mut files, &mut refused, &pin, collector, release);
        }
    }
    Ok((files, refused))
}

/// ```typescript
/// printAlignedFiles(files: Map<string, AlignFile>): number
/// ```
pub fn print_aligned_files(files: &IndexMap<String, AlignFile>, output: &mut dyn Write) -> usize {
    let mut printed = 0usize;
    for (path, file) in files {
        let after = file.lines.join("\n");
        if after == file.source {
            continue;
        }
        let _ = writeln!(output, "{}", render_diff(path, &file.source, &after));
        printed += 1;
    }
    printed
}

/// ```typescript
/// printRefusals(refused: RuntimePin[]): void
/// ```
pub fn print_refusals(refused: &[Value], output: &mut dyn Write) {
    for pin in refused {
        let _ = writeln!(
            output,
            "Refused {}:{} ({} {}): a floor or a value this collector will not rewrite.",
            text(pin, "path"),
            number_text(pin, "line"),
            text(pin, "source"),
            text(pin, "raw")
        );
    }
}

/// ```typescript
/// renderAlign(root: string, report: DriftReport, release: string): Promise<number>
/// ```
pub fn render_align(
    root: &str,
    report: &Value,
    release: &str,
    collectors: &[AlignCollector],
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> PortResult<i64> {
    let (files, refused) = collect_alignments(root, report, release, collectors)?;
    let printed = print_aligned_files(&files, stdout);
    print_refusals(&refused, stderr);
    if printed == 0 {
        let _ = writeln!(stderr, "No pin could be aligned to {release}.");
    }
    Ok(0)
}

/// ```typescript
/// renderProduction(options: DriftOptions): Promise<number>
/// ```
pub fn render_production(
    options: &DriftOptions,
    report: &mut Value,
    render_production_drift: &dyn Fn(&Value) -> String,
    stdout: &mut dyn Write,
) -> i64 {
    if options.redact
        && let Some(services) = report.get_mut("services").and_then(Value::as_array_mut)
    {
        for entry in services {
            if let Some(service) = entry.get("service").and_then(Value::as_str) {
                let redacted = redact_resource(service);
                if let Some(object) = entry.as_object_mut() {
                    object.insert("service".into(), Value::String(redacted));
                }
            }
        }
    }
    let rendered = if options.json {
        serde_json::to_string_pretty(report).unwrap_or_else(|_| "{}".into())
    } else {
        render_production_drift(report)
    };
    let _ = writeln!(stdout, "{rendered}");
    let unrecognized = report
        .get("unrecognized")
        .and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty());
    if unrecognized {
        return 2;
    }
    let behind_or_ahead = report
        .get("services")
        .and_then(Value::as_array)
        .is_some_and(|services| {
            services.iter().any(|service| {
                matches!(
                    service.get("status").and_then(Value::as_str),
                    Some("behind" | "ahead")
                )
            })
        });
    if options.check && behind_or_ahead {
        1
    } else {
        0
    }
}

/// Seams injected around the deferred Drift and production-drift modules.
pub struct DriftCommandSeams<'a> {
    pub collectors: Vec<AlignCollector>,
    pub analyze: &'a dyn Fn(&str, Option<&str>) -> PortResult<Value>,
    pub production_drift: &'a dyn Fn(&str, &[String]) -> PortResult<Value>,
    pub render_production_drift: &'a dyn Fn(&Value) -> String,
    pub stdout: &'a mut dyn Write,
    pub stderr: &'a mut dyn Write,
}

/// ```typescript
/// driftCommand(args: string[]): Promise<number>
/// ```
pub fn drift_command_with(args: &[String], seams: DriftCommandSeams<'_>) -> PortResult<i64> {
    let options = match parse_options(args) {
        Ok(options) => options,
        Err(error) if error.name == "DriftUsageError" => {
            let _ = writeln!(seams.stderr, "{}\n{DRIFT_USAGE}", error.message);
            return Ok(2);
        }
        Err(error) => return Err(error),
    };
    if !options.inventory.is_empty() {
        let root = js_resolve(&[&options.path]);
        match (seams.production_drift)(&root, &options.inventory) {
            Ok(mut report) => {
                return Ok(render_production(
                    &options,
                    &mut report,
                    seams.render_production_drift,
                    seams.stdout,
                ));
            }
            Err(error)
                if error.name == "OffingError"
                    && error.code.as_deref() == Some("invalid-argument") =>
            {
                let _ = writeln!(seams.stderr, "{}", error.message);
                return Ok(2);
            }
            Err(error) => return Err(error),
        }
    }
    if let Some(runtime) = &options.runtime {
        let known: Vec<&str> = seams
            .collectors
            .iter()
            .map(|collector| collector.runtime.as_str())
            .collect();
        if !known.contains(&runtime.as_str()) {
            let known_text = if known.is_empty() {
                "none".to_owned()
            } else {
                known.join(", ")
            };
            let _ = writeln!(
                seams.stderr,
                "Unknown runtime: {runtime}. Known runtimes: {known_text}.\n{DRIFT_USAGE}"
            );
            return Ok(2);
        }
    }
    let root = js_resolve(&[&options.path]);
    let report = (seams.analyze)(&root, options.runtime.as_deref())?;
    if let Some(release) = &options.align {
        return render_align(
            &root,
            &report,
            release,
            &seams.collectors,
            seams.stdout,
            seams.stderr,
        );
    }
    let rendered = if options.json {
        serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".into())
    } else {
        render_text(&report)
    };
    let _ = writeln!(seams.stdout, "{rendered}");
    if options.check
        && report
            .get("runtimes")
            .and_then(Value::as_array)
            .is_some_and(|runtimes| {
                runtimes.iter().any(|runtime| {
                    runtime.get("drifted").and_then(Value::as_bool) == Some(true)
                        || runtime
                            .get("floorConflicts")
                            .and_then(Value::as_array)
                            .is_some_and(|conflicts| !conflicts.is_empty())
                })
            })
    {
        return Ok(1);
    }
    Ok(0)
}

/// Default entry point until the Drift package wires its collectors and production report.
pub fn drift_command(args: &[String]) -> PortResult<i64> {
    let options = match parse_options(args) {
        Ok(options) => options,
        Err(error) if error.name == "DriftUsageError" => return Ok(2),
        Err(error) => return Err(error),
    };
    if options.inventory.is_empty() {
        Err(PortError::plain(
            "deferred: src/drift/index.ts analyzeDrift is not wired yet",
        ))
    } else {
        Err(PortError::plain(
            "deferred: src/drift/production.ts productionDrift is not wired yet",
        ))
    }
}
