//! Port of `src/agent-hooks/registry.ts`.
//!
//! The TypeScript registry discovers `hosts/<id>.ts` modules at runtime. Rust keeps one static registry in file
//! name order (decision 0154), and exposes the same validation over injectable module entries for tests.

use crate::port::agent_hooks::hosts::{
    claude_code as claude_host, cline as cline_host, codex as codex_host, copilot as copilot_host,
    cursor as cursor_host, devin as devin_host, gemini as gemini_host,
};
use crate::port::agent_hooks::types::{HostHook, SetupOptions};
use crate::port::agent_hooks::{claude_code, cline, codex, copilot, cursor, devin, gemini};
use crate::port::offing_error::{PortError, PortResult};
use serde_json::Value;

/// One module entry as the registry loader sees it after reading a hosts directory.
#[derive(Clone, Debug)]
pub struct HostModuleEntry {
    pub file_name: String,
    pub host_hook: Option<HostHook>,
}

/// Mirrors the module-shape check in the TypeScript loader.
pub fn is_host_module(value: &Value) -> bool {
    value
        .as_object()
        .and_then(|module| module.get("hostHook"))
        .is_some_and(Value::is_object)
}

/// Loads injected host module entries, ordered by file name, refusing missing hooks and invalid stability.
pub fn load_host_hooks_from_entries(
    mut entries: Vec<HostModuleEntry>,
) -> PortResult<Vec<HostHook>> {
    entries.sort_by(|left, right| left.file_name.cmp(&right.file_name));
    let mut hooks = Vec::with_capacity(entries.len());
    for entry in entries {
        let Some(hook) = entry.host_hook else {
            return Err(PortError::plain(format!(
                "{} does not export hostHook.",
                entry.file_name
            )));
        };
        if hook.stability != "stable" && hook.stability != "beta" {
            return Err(PortError::plain(format!(
                "{} must declare stable or beta hook support.",
                entry.file_name
            )));
        }
        hooks.push(hook);
    }
    Ok(hooks)
}

pub fn load_host_hooks(entries: Vec<HostModuleEntry>) -> PortResult<Vec<HostHook>> {
    load_host_hooks_from_entries(entries)
}

fn hook(
    adapter: crate::port::agent_hooks::types::HostAdapter,
    stability: &str,
    markers: &[&str],
    binaries: &[&str],
    setup: fn(&SetupOptions) -> PortResult<String>,
) -> HostHook {
    HostHook {
        adapter,
        stability: stability.to_string(),
        markers: markers.iter().map(|marker| marker.to_string()).collect(),
        binaries: binaries.iter().map(|binary| binary.to_string()).collect(),
        setup,
    }
}

/// The built-in hosts, in file name order.
pub fn built_in_host_hooks() -> Vec<HostHook> {
    vec![
        hook(
            claude_code::adapter(),
            "stable",
            &[".claude"],
            &["claude"],
            claude_host::setup,
        ),
        hook(
            cline::adapter(),
            "beta",
            &[".cline", ".clinerules"],
            &["cline"],
            cline_host::setup,
        ),
        hook(
            codex::adapter(),
            "stable",
            &[".codex"],
            &["codex"],
            codex_host::setup,
        ),
        hook(
            copilot::adapter(),
            "beta",
            &[
                ".copilot",
                ".github/hooks",
                ".github/copilot-instructions.md",
            ],
            &["copilot"],
            copilot_host::setup,
        ),
        hook(
            cursor::adapter(),
            "stable",
            &[".cursor"],
            &["cursor", "cursor-agent"],
            cursor_host::setup,
        ),
        hook(
            devin::adapter(),
            "beta",
            &[".devin"],
            &["devin"],
            devin_host::setup,
        ),
        hook(
            gemini::adapter(),
            "beta",
            &[".gemini"],
            &["gemini"],
            gemini_host::setup,
        ),
    ]
}

fn valid_host_id(id: &str) -> bool {
    let mut characters = id.chars();
    matches!(characters.next(), Some('a'..='z'))
        && characters.all(|character| matches!(character, 'a'..='z' | '0'..='9' | '-'))
}

/// A per-edit process needs only the requested host. Validate the ID before resolving the entry.
pub fn built_in_host_hook(id: &str) -> Option<HostHook> {
    if !valid_host_id(id) {
        return None;
    }
    built_in_host_hooks()
        .into_iter()
        .find(|hook| hook.adapter.id == id)
}
