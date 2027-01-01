//! Port of `src/agent-hooks/hosts/cline.ts`.

use crate::port::agent_hooks::setup_report::hooks_file_report;
use crate::port::agent_hooks::types::SetupOptions;
use crate::port::init_agents::{init_cline_hooks, init_cline_session_start};
use crate::port::offing_error::PortResult;

pub fn setup(options: &SetupOptions) -> PortResult<String> {
    let post_edit = init_cline_hooks(options)?;
    let session = init_cline_session_start(options)?;
    let report = hooks_file_report(
        &post_edit,
        options.dry_run,
        options.remove,
        "Cline now runs Offing after write_to_file and replace_in_file; turn on Hooks in Cline's feature settings.",
    );
    if session.change == "unchanged" {
        return Ok(report);
    }
    let verb = if options.remove {
        if options.dry_run {
            "Would remove"
        } else {
            "Removed"
        }
    } else if options.dry_run {
        "Would install"
    } else {
        "Installed"
    };
    Ok(format!(
        "{report}{verb} Offing session-start context at {}.\n",
        session.file
    ))
}
