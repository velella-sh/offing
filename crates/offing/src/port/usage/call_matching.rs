//! Port of `src/usage/call-matching.ts`.

use std::collections::HashSet;

use crate::port::required::CoreResult;
use crate::port::usage::file_scan::{
    CallHitFilter, FileScan, cached_pattern, every_line, php_hits, push_call_hits, ruby_hits,
};
use crate::port::usage::imports::Binding;
use crate::port::usage::module_matches::module_matches;
use crate::port::usage::patterns::escape_pattern;
use crate::port::usage::php::{PhpCallKind, php_call_forms, php_call_pattern};
use crate::port::usage::ruby::ruby_receivers;
use crate::port::usage::support::{regex, utf16_len};
use crate::port::usage::usage_results::UsageRecorder;
use crate::types::{SourceLanguage, UsageMatcher};

const RUST_SEPARATOR: &str = r"\s*::\s*";
const DOT_SEPARATOR: &str = r"\s*\.\s*";

/// The first `::`-separated segment of a Rust path.
pub fn rust_head(target: &str) -> String {
    target.split("::").next().unwrap_or("").to_owned()
}

/// A qualified name as a pattern that tolerates whitespace around each dot.
pub fn dotted_pattern(value: &str) -> String {
    value
        .split('.')
        .map(escape_pattern)
        .collect::<Vec<_>>()
        .join(DOT_SEPARATOR)
}

/// A Rust path as a pattern that tolerates whitespace around each `::`.
pub fn rust_path_pattern(value: &str) -> String {
    value
        .split("::")
        .map(escape_pattern)
        .collect::<Vec<_>>()
        .join(RUST_SEPARATOR)
}

fn match_swift_calls(
    scan: &FileScan,
    contract_id: &str,
    module: &str,
    targets: &[String],
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    for target in targets {
        let qualified = format!("{module}.{target}");
        let mut forms = vec![qualified.clone()];
        for alias in &scan.swift_aliases {
            if qualified == alias.target {
                forms.push(alias.local.clone());
            } else if let Some(rest) = qualified.strip_prefix(&format!("{}.", alias.target)) {
                forms.push(format!("{}.{rest}", alias.local));
            }
        }
        let mut seen = HashSet::new();
        let mut unique: Vec<String> = forms
            .into_iter()
            .filter(|form| seen.insert(form.clone()))
            .collect();
        unique.sort_by_key(|form| std::cmp::Reverse(utf16_len(form)));
        let alternatives: Vec<String> = unique.iter().map(|form| dotted_pattern(form)).collect();
        let pattern = regex(&format!(
            r"(?<![A-Za-z0-9_$.])(?:{})\s*\(",
            alternatives.join("|")
        ))?;
        push_call_hits(
            scan,
            contract_id,
            &qualified,
            &pattern,
            &every_line(),
            recorder,
        )?;
    }
    Ok(())
}

fn match_rust_qualified_calls(
    scan: &FileScan,
    contract_id: &str,
    module: &str,
    targets: &[String],
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    for target in targets {
        let full = rust_path_pattern(&format!("{module}::{target}"));
        let pattern = regex(&format!(
            r"(?<![A-Za-z0-9_$:]){full}\s*(?:!\s*[\(\{{\[]|\()"
        ))?;
        push_call_hits(
            scan,
            contract_id,
            &format!("{module}.{target}"),
            &pattern,
            &every_line(),
            recorder,
        )?;
    }
    Ok(())
}

fn match_csharp_calls(
    scan: &FileScan,
    contract_id: &str,
    module: &str,
    targets: &[String],
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    let imported = scan
        .imports
        .iter()
        .any(|candidate| candidate.module == module);
    for target in targets {
        let mut forms = vec![dotted_pattern(&format!("{module}.{target}"))];
        if imported {
            forms.push(dotted_pattern(target));
        }
        for source in forms {
            let pattern = regex(&format!(r"(?<![A-Za-z0-9_$.]){source}\s*\("))?;
            push_call_hits(
                scan,
                contract_id,
                &format!("{module}.{target}"),
                &pattern,
                &every_line(),
                recorder,
            )?;
        }
    }
    Ok(())
}

fn match_php_calls(
    scan: &FileScan,
    contract_id: &str,
    module: &str,
    targets: &[String],
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    for target in targets {
        let forms = php_call_forms(target, &scan.php_aliases);
        if forms.is_empty() {
            continue;
        }
        let form_key = forms
            .iter()
            .map(|form| {
                let kind = match form.kind {
                    PhpCallKind::New => "new",
                    PhpCallKind::Static => "static",
                };
                format!(
                    "{kind}\0{}\0{}",
                    form.receiver,
                    form.method.clone().unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let pattern = cached_pattern(&scan.php_receiver_patterns, &form_key, || {
            php_call_pattern(&forms)
        })?;
        push_call_hits(
            scan,
            contract_id,
            &format!("{module}.{target}"),
            &pattern,
            &php_hits(),
            recorder,
        )?;
    }
    Ok(())
}

fn match_ruby_calls(
    scan: &FileScan,
    contract_id: &str,
    module: &str,
    targets: &[String],
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    for target in targets {
        let forms = ruby_receivers(target, &scan.ruby_aliases);
        if forms.is_empty() {
            continue;
        }
        let form_key = forms
            .iter()
            .map(|parts| parts.join("\0"))
            .collect::<Vec<_>>()
            .join("\n");
        let pattern = cached_pattern(&scan.ruby_receiver_patterns, &form_key, || {
            let alternation = forms
                .iter()
                .map(|parts| {
                    parts
                        .iter()
                        .map(|part| escape_pattern(part))
                        .collect::<Vec<_>>()
                        .join(r"\s*(?:\.|::)\s*")
                })
                .collect::<Vec<_>>()
                .join("|");
            regex(&format!(
                r"(?<![A-Za-z0-9_$:])(?:::)?(?:{alternation})\s*\("
            ))
        })?;
        push_call_hits(
            scan,
            contract_id,
            &format!("{module}.{target}"),
            &pattern,
            &ruby_hits(),
            recorder,
        )?;
    }
    Ok(())
}

type QualifiedReader = fn(&FileScan, &str, &str, &[String], &mut UsageRecorder) -> CoreResult<()>;

fn qualified_reader(language: &SourceLanguage) -> Option<QualifiedReader> {
    match language {
        SourceLanguage::Swift => Some(match_swift_calls),
        SourceLanguage::Rust => Some(match_rust_qualified_calls),
        SourceLanguage::Csharp => Some(match_csharp_calls),
        SourceLanguage::Php => Some(match_php_calls),
        SourceLanguage::Ruby => Some(match_ruby_calls),
        _ => None,
    }
}

/// The expression that calls `target` through `binding`.
pub fn callable_expression(
    binding: &Binding,
    target: &str,
    language: &SourceLanguage,
) -> Option<String> {
    let rust = *language == SourceLanguage::Rust;
    let local = escape_pattern(&binding.local);
    if target == "default" {
        return if binding.imported == "default" || binding.imported == "*" {
            Some(local)
        } else {
            None
        };
    }
    if binding.imported == target {
        return Some(local);
    }
    if rust && target.contains("::") && binding.imported == rust_head(target) {
        let rest = target.split("::").skip(1).collect::<Vec<_>>().join("::");
        return Some(format!(
            "{local}{RUST_SEPARATOR}{}",
            rust_path_pattern(&rest)
        ));
    }
    if binding.imported == "*" || binding.imported == "default" {
        let reached = if rust {
            rust_path_pattern(target)
        } else {
            escape_pattern(target)
        };
        let separator = if rust { RUST_SEPARATOR } else { DOT_SEPARATOR };
        return Some(format!("{local}{separator}{reached}"));
    }
    None
}

/// A call pattern for `callable`; a Rust macro is called with a bang.
pub fn call_pattern(callable: &str, language: &SourceLanguage) -> CoreResult<fancy_regex::Regex> {
    let rust = *language == SourceLanguage::Rust;
    let suffix = if rust {
        r"\s*(?:!\s*[\(\{\[]|\()"
    } else {
        r"\s*\("
    };
    let prefix = if rust {
        r"(?<![A-Za-z0-9_$:])"
    } else {
        r"(?<![A-Za-z0-9_$])"
    };
    regex(&format!("{prefix}{callable}{suffix}"))
}

fn match_binding_calls(
    scan: &FileScan,
    contract_id: &str,
    module: &str,
    targets: &[String],
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    if scan.language == SourceLanguage::Swift {
        return Ok(());
    }
    for binding in &scan.bindings {
        if !module_matches(&binding.module, module, &scan.language) {
            continue;
        }
        for target in targets {
            let Some(callable) = callable_expression(binding, target, &scan.language) else {
                continue;
            };
            let symbol = if target == "default" {
                module.to_owned()
            } else {
                format!("{module}.{target}")
            };
            let pattern = call_pattern(&callable, &scan.language)?;
            let filter: CallHitFilter = every_line();
            push_call_hits(scan, contract_id, &symbol, &pattern, &filter, recorder)?;
        }
    }
    Ok(())
}

/// Every call site of a `call` matcher: the language's own qualified form, plus imported names.
pub fn match_call_usage(
    scan: &FileScan,
    contract_id: &str,
    matcher: &UsageMatcher,
    recorder: &mut UsageRecorder,
) -> CoreResult<()> {
    let UsageMatcher::Call {
        module, targets, ..
    } = matcher
    else {
        return Ok(());
    };
    if let Some(reader) = qualified_reader(&scan.language) {
        reader(scan, contract_id, module, targets, recorder)?;
    }
    match_binding_calls(scan, contract_id, module, targets, recorder)
}
