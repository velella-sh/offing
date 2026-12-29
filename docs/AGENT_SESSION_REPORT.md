---
title: Agent session report
description: Report what one agent session's hook checks rejected, fixed, and left open, from local opt-in records.
---

# Agent session report

```bash
offing init --agent-memory                              # once, before the session
offing usage --session <id>                             # Markdown
offing usage --session <id> --format json               # also: --json
offing usage --session <id> --format svg > session.svg
```

Run it in the project's folder. `<id>` is the session ID your agent host sends to the Offing hooks. The report reads the [agent memory events](spec/agent-memory/v1.md) of this project only. It is printed, never published; review it before you share it.

## What the numbers mean

| Field | Meaning |
|---|---|
| `preventions` | Rejections recorded by a hook, counted once per change and rule. |
| `suggestions` | Rules of this session that project memory now [suggests as instructions](spec/agent-memory/v1.md#rules). This also depends on other sessions. |
| `confirmedFixes` | Rejected rules that a strictly later `passed` event of the same session names. The hooks write one when [every file rejected for the rule scans clean](#how-the-hooks-confirm-a-fix). |
| `remaining` | Rejected rules with no such event. |
| `unattributed` | Changes that name no rule. They never count as a fix. |

## How the hooks confirm a fix

The hooks remember which files were rejected for a rule, as digests beside the events, never as paths. After a later edit of such a file, a finished scan that finds the rule nowhere in it clears that file. When no rejected file of the rule is left in the session, the rule is fixed. An edit of any other file clears nothing, and neither does a check before a write.

A fix the hooks did not see, such as one made by a shell command or by moving the code to another file, stays `remaining`. A rejected file that Offing can no longer parse reports nothing and counts as clean.

## Incomplete sessions

- `open`: the last record is not a `session-end`, so later changes may be missing. A resumed session is open again.
- `no-events`: nothing was recorded under this ID. Check the ID and that memory was on during the session.
- `closed` needs the host's session-end hook, which `offing init --hooks` installs for Claude Code, Codex, Cursor, GitHub Copilot, Gemini CLI, and Devin. Cline has none, so its sessions stay `open`. Hooks installed by an earlier version need `offing init --hooks` again.
- Records expire after 30 days, so an old session can be partial or gone.

A project without agent memory, or a store that cannot be read, is an error, not an empty report.

## Privacy

The report holds counts, rule IDs, Ebb data versions, and a short digest of the session ID. It holds no path, name, source text, conversation, or token count. See the [schema](SCHEMAS.md#session-report).
