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
| `confirmedFixes` | Rejected rules that a strictly later `passed` event of the same session names. |
| `remaining` | Rejected rules with no such event. |
| `unattributed` | Changes that name no rule. They never count as a fix. |

## Incomplete sessions

- `open`: no `session-end` event was recorded, so later changes may be missing.
- `no-events`: nothing was recorded under this ID. Check the ID and that memory was on during the session.
- The Offing hooks do not yet record `session-end`, or a `passed` event that names a rule. A session recorded only by them therefore stays `open` and shows its rejected rules as `remaining`, even when you fixed them. Run `offing scan` to see what is still in the repository.
- Records expire after 30 days, so an old session can be partial or gone.

A project without agent memory, or a store that cannot be read, is an error, not an empty report.

## Privacy

The report holds counts, rule IDs, Ebb data versions, and a short digest of the session ID. It holds no path, name, source text, conversation, or token count. See the [schema](SCHEMAS.md#session-report).
