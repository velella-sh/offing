//! Port of `src/agent-hooks/hosts/claude-code.ts`.

use crate::port::agent_hooks::setup_report::hooks_file_report;
use crate::port::agent_hooks::types::SetupOptions;
use crate::port::init_agents::init_claude_hooks;
use crate::port::offing_error::PortResult;

pub fn setup(options: &SetupOptions) -> PortResult<String> {
    let result = init_claude_hooks(options)?;
    Ok(hooks_file_report(
        &result,
        options.dry_run,
        options.remove,
        "Claude Code now runs Offing after Write, Edit, and MultiEdit.",
    ))
}
