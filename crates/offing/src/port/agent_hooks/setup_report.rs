//! Port of `src/agent-hooks/setup-report.ts`.

use crate::port::init_agents::InitClaudeHooksResult;

/// What `init --hooks-for <host>` prints for one host hooks file; one shape for every host.
pub fn hooks_file_report(
    result: &InitClaudeHooksResult,
    dry_run: bool,
    remove: bool,
    done: &str,
) -> String {
    if remove {
        if result.change == "unchanged" {
            return String::new();
        }
        let verb = if dry_run { "Would remove" } else { "Removed" };
        return format!("{verb} the Offing post-edit hook from {}.\n", result.file);
    }
    if result.change == "unchanged" {
        return format!(
            "{} already has the current Offing post-edit hook; nothing to change.\n",
            result.file
        );
    }
    let verb = if result.change == "created" {
        "create"
    } else {
        "update"
    };
    if dry_run {
        let detail = if result.change == "created" {
            result.diff.as_str()
        } else {
            done
        };
        return format!("Would {verb} {}:\n\n{detail}\n", result.file);
    }
    let past = if result.change == "created" {
        "Created"
    } else {
        "Updated"
    };
    format!("{past} {}; {done}\n", result.file)
}
