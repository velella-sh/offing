# 0139. Report lifecycle evidence in Markdown answers

Status: accepted

Use `offing check-snippet --markdown <file|-> [--json]` to check a bounded Markdown
answer against Offing's existing snippet detectors and Ebb dependency rules.
Both input routes use the same source map and report. The existing single-file
snippet JSON contract remains available via `--path`.

The [offing.answer-check.v1 schema](../../schemas/answer-check.v1.schema.json)
records per-block coverage and source-mapped lifecycle evidence, including the
data version and remediation when available. It carries no raw snippet code or
command text. Unavailable inputs, no-data responses and evaluation errors have
distinct coverage outcomes. [CLI reference](../ANSWER_CHECK.md)
