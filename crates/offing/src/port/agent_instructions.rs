//! Port of `src/agent-instructions.ts`.

use crate::port::offing_error::{PortError, PortResult};
use serde::{Deserialize, Serialize};

pub const SECTION_BEGIN: &str = "<!-- offing:begin -->";
pub const SECTION_END: &str = "<!-- offing:end -->";

pub const DEPENDENCY_CHECK_INSTRUCTIONS: &str = "Before you add a new package, runtime, or GitHub Action to this project, or pick one to replace another, check it with Ebb.

- Run `npx @velella/ebb check <purl>` with a Package URL, for example `pkg:npm/request@2.88.2`, `pkg:pypi/nose@1.3.7`, or `pkg:github/actions/checkout@v4`. With Ebb's MCP server, call its `check` tool.
- If it reports the package as affected, prefer the replacement it names and tell the user why, citing the evidence links it returns.
- Give the version you intend to use. No data means Ebb has no rule for that package; it is not a claim that the package is safe.
- Do not use this check for security vulnerability audits or for routine upgrades of dependencies the project already uses.
";

pub fn agent_section() -> String {
    format!(
        "{SECTION_BEGIN}\n<!-- This section is maintained by `offing init --agents`. Edit around it, not inside it. -->\n## Offing dependency check\n\n{DEPENDENCY_CHECK_INSTRUCTIONS}{SECTION_END}"
    )
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionUpdate {
    pub text: String,
    pub change: String,
}

pub fn agent_file_error(message: impl Into<String>) -> PortError {
    PortError::named("AgentFileError", "invalid-agent-file", message)
}

pub fn agent_file_error_new(message: &str) -> PortError {
    agent_file_error(message)
}

pub fn with_agent_section(existing: Option<&str>) -> PortResult<SectionUpdate> {
    update_section(existing, &agent_section(), SECTION_BEGIN, SECTION_END)
}

/// Returns `existing` with the managed block added or refreshed, preserving everything outside the markers.
pub fn update_section(
    existing: Option<&str>,
    block: &str,
    begin: &str,
    end: &str,
) -> PortResult<SectionUpdate> {
    let Some(existing) = existing.filter(|text| !text.is_empty()) else {
        return Ok(if block.is_empty() {
            SectionUpdate {
                text: String::new(),
                change: "unchanged".into(),
            }
        } else {
            SectionUpdate {
                text: format!("{block}\n"),
                change: "created".into(),
            }
        });
    };

    let newline = if existing.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let section = block.replace('\n', newline);
    let begins = existing.split(begin).count() - 1;
    let ends = existing.split(end).count() - 1;
    if begins == 0 && ends == 0 {
        if block.is_empty() {
            return Ok(SectionUpdate {
                text: existing.to_string(),
                change: "unchanged".into(),
            });
        }
        let separator = if existing.ends_with(newline) {
            newline.to_string()
        } else {
            format!("{newline}{newline}")
        };
        return Ok(SectionUpdate {
            text: format!("{existing}{separator}{section}{newline}"),
            change: "added".into(),
        });
    }
    if begins != 1 || ends != 1 {
        return Err(agent_file_error(format!(
            "The file has {begins} \"{begin}\" and {ends} \"{end}\" markers; there must be exactly one of each. Fix them by hand and run the command again. Nothing was changed."
        )));
    }
    let start = existing.find(begin).unwrap_or(0);
    let stop = existing.find(end).unwrap_or(0);
    if stop < start {
        return Err(agent_file_error(format!(
            "The \"{end}\" marker comes before \"{begin}\". Fix them by hand and run the command again. Nothing was changed."
        )));
    }
    let text = format!(
        "{}{}{}",
        &existing[..start],
        section,
        &existing[stop + end.len()..]
    );
    let change = if text == existing {
        "unchanged"
    } else {
        "updated"
    };
    Ok(SectionUpdate {
        text,
        change: change.into(),
    })
}

/// A small unified diff of the one region that changes, with two lines of context.
pub fn render_diff(file: &str, before: &str, after: &str) -> String {
    let old: Vec<&str> = before.split('\n').collect();
    let next: Vec<&str> = after.split('\n').collect();
    let mut prefix = 0;
    while prefix < old.len() && prefix < next.len() && old[prefix] == next[prefix] {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix < old.len() - prefix
        && suffix < next.len() - prefix
        && old[old.len() - 1 - suffix] == next[next.len() - 1 - suffix]
    {
        suffix += 1;
    }
    let context_start = prefix.saturating_sub(2);
    let context_end = suffix.min(2);
    let removed = &old[prefix..old.len() - suffix];
    let added = &next[prefix..next.len() - suffix];
    let head = &old[context_start..prefix];
    let tail_start = old.len() - suffix;
    let tail = &old[tail_start..tail_start + context_end];
    let old_count = head.len() + removed.len() + tail.len();
    let new_count = head.len() + added.len() + tail.len();
    let mut lines = vec![
        format!("--- a/{file}"),
        format!("+++ b/{file}"),
        format!(
            "@@ -{},{} +{},{} @@",
            context_start + 1,
            old_count,
            context_start + 1,
            new_count
        ),
    ];
    lines.extend(head.iter().map(|line| format!(" {line}")));
    lines.extend(removed.iter().map(|line| format!("-{line}")));
    lines.extend(added.iter().map(|line| format!("+{line}")));
    lines.extend(tail.iter().map(|line| format!(" {line}")));
    lines.join("\n")
}
