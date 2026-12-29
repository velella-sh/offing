# 0142: The session report contract

- Status: accepted
- Date: 2026-12-29

## Context

A session's outcomes should be reportable without attributing anything the records cannot show. The [agent event contract](0141-agent-memory.md) stores no file identity, so a later clean scan cannot be tied to an earlier rejection unless it names the rule.

## Decision

- Add `offing.session-report.v1` ([schema](../../schemas/session-report.v1.schema.json), [guide](../AGENT_SESSION_REPORT.md)), printed by `offing usage --session <id>` as JSON, Markdown, or SVG. The aggregate `offing usage` output is unchanged.
- A fix is counted only for a strictly later `passed` event that names the rejected rule. A missing follow-up stays `remaining`.
- The report carries a digest of the session ID, and replaces a rule ID or data version that is not shaped like a public one with a digest.

## Consequences

The built-in hooks write neither rule-naming passes nor `session-end`, so their sessions report `open` with no confirmed fixes until a producer records them.
