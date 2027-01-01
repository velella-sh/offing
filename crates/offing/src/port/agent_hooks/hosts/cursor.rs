//! Port of `src/agent-hooks/hosts/cursor.ts`.

use crate::port::agent_hooks::setup_report::hooks_file_report;
use crate::port::agent_hooks::types::SetupOptions;
use crate::port::init_agents::{InitAgentsResult, init_cursor_hooks};
use crate::port::offing_error::PortResult;

/// What `init` prints for the Cursor rule that accompanies the hooks-file merge.
pub fn rule_report(result: &InitAgentsResult, dry_run: bool) -> String {
    if result.change == "unchanged" {
        return format!(
            "{} already has the current Offing section; nothing to change.\n",
            result.file
        );
    }
    if dry_run {
        let verb = match result.change.as_str() {
            "created" => "create",
            "added" => "add the Offing section to",
            _ => "update",
        };
        return format!(
            "Would {verb} {}: Offing dependency-check instructions.\n",
            result.file
        );
    }
    match result.change.as_str() {
        "created" => format!("Created {}.\n", result.file),
        "added" => format!("Added the Offing section to {}.\n", result.file),
        _ => format!("Updated the Offing section in {}.\n", result.file),
    }
}

pub fn setup(options: &SetupOptions) -> PortResult<String> {
    let result = init_cursor_hooks(options)?;
    let hooks = hooks_file_report(
        &result.hooks,
        options.dry_run,
        options.remove,
        "Cursor now runs Offing afterFileEdit (audit log only; the agent reads .cursor/rules/offing.mdc).",
    );
    if options.remove {
        Ok(hooks)
    } else {
        Ok(format!(
            "{hooks}{}",
            rule_report(&result.rule, options.dry_run)
        ))
    }
}
