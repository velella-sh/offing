//! Port of `src/agent-hooks/hosts/copilot.ts`.

use crate::port::agent_hooks::setup_report::hooks_file_report;
use crate::port::agent_hooks::types::SetupOptions;
use crate::port::init_agents::init_copilot_hooks;
use crate::port::offing_error::PortResult;

pub fn setup(options: &SetupOptions) -> PortResult<String> {
    let result = init_copilot_hooks(options)?;
    Ok(hooks_file_report(
        &result,
        options.dry_run,
        options.remove,
        "GitHub Copilot now runs Offing after create and edit.",
    ))
}
