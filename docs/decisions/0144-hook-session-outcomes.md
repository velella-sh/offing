# 0144: Hooks record confirmed fixes and session ends

- Status: accepted
- Date: 2026-12-29

## Context

[0142](0142-session-report.md) counts a fix only for a later `passed` event that names the rejected rule. The hooks wrote none, and no `session-end`, because [event v1](0141-agent-memory.md) stores no file identity: a hook run could not tell which clean scan answers which rejection.

## Decision

- Keep event v1 and keep file identity out of events. Beside them, agent memory keeps one `pending/` marker per session, file, and rejected rule, named by SHA-256 digests of the three; it holds only the rule ID and expires like an event.
- A marker is removed when a finished post-edit scan covers its file and finds the rule nowhere in that file, at any severity. A rule with no marker left in the session gets a `passed` event that names it.
- A write refused before it happened leaves a marker too. A check before a write never removes one.
- `offing hook session-end <host>` records `session-end` for Claude Code, Codex, Cursor, Copilot, Gemini CLI, and Devin. Cline has no such hook.
- A session is `closed` only when its last event is a `session-end`, so a resumed session is `open` again.

## Consequences

A fix made outside the hooks' view, such as by a shell command or in a renamed file, stays `remaining`. A rejected file that no detector can parse reads as clean. A v2 event schema was not needed; a producer that must share file identity across machines would need one.
