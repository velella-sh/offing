//! Port of `src/agent-hooks/hosts/devin.ts`.

use crate::port::agent_hooks::setup_report::hooks_file_report;
use crate::port::agent_hooks::types::SetupOptions;
use crate::port::init_agents::init_devin_hooks;
use crate::port::offing_error::PortResult;

pub fn setup(options: &SetupOptions) -> PortResult<String> {
    let result = init_devin_hooks(options)?;
    Ok(hooks_file_report(
        &result,
        options.dry_run,
        options.remove,
        "Devin Local now runs Offing after write, edit, and apply_patch.",
    ))
}
