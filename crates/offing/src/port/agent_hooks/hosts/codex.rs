//! Port of `src/agent-hooks/hosts/codex.ts`.

use crate::port::agent_hooks::setup_report::hooks_file_report;
use crate::port::agent_hooks::types::SetupOptions;
use crate::port::init_agents::init_codex_hooks;
use crate::port::offing_error::PortResult;

pub fn setup(options: &SetupOptions) -> PortResult<String> {
    let result = init_codex_hooks(options)?;
    Ok(hooks_file_report(
        &result,
        options.dry_run,
        options.remove,
        "Codex now runs Offing after apply_patch.",
    ))
}
