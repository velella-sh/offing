# 0141: Opt-in local agent memory and the agent event contract

- Status: accepted
- Date: 2026-12-29

## Context

A rule an agent keeps tripping over should become an instruction. That needs records that tell projects and sessions apart, which the usage log deliberately does not hold. The session report ([#1967](https://github.com/velella-sh/offing/issues/1967) publishes to it) needs the same events.

## Decision

- Add `offing.agent-event.v1` ([schema](../../schemas/agent-event.v1.schema.json), [spec](../spec/agent-memory/v1.md)). No CLI JSON output changes.
- Opt-in is per project, through `offing init --agent-memory`. Records live in Offing's cache directory under a digest of the project root, not inside the repository, because repository contents are untrusted.
- One file per event, linked into place. This gives concurrent-safe, idempotent writes with no lock file or database.
- A suggestion needs one rule rejected in two sessions with an unchanged Ebb verdict. Instruction files change only with `init --agents --agent-memory`, inside `<!-- offing-memory:begin -->` markers.
- Recording runs after the hook has its answer and fails open.

## Consequences

Old usage-log entries are never imported. Deleting the cache directory deletes the memory. Version 1 is closed, so a new field needs version 2.
