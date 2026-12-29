# 0138. Report lifecycle evidence in agent instruction files

Status: accepted

Use `offing scan . --instructions --json` for the
[`offing.instruction-audit.v1` contract](../../schemas/instruction-audit.v1.schema.json)
or `--format markdown` for a shareable report. The route reads nested
`AGENTS.md`, `CLAUDE.md`, `SKILL.md`, `.cursor/rules/` Markdown files and
`.github/copilot-instructions.md`. A directory's `.offing.json` ignore patterns
are scoped to that directory. Vendor directories and symlinks are skipped.

Instruction content remains inert. Apply the
[shared Markdown source map](../ANSWER_CHECK_CONTRACT.md) to typed blocks and
recognized installation or runtime examples. Use Ebb rules and the existing
snippet scanner. Emit original file, heading and line, source and replacement
when available. Raw commands and block contents stay out of both reports.
Historical examples, unknown inputs, absent lifecycle evidence and scan
errors have separate outcomes. The managed Offing section is skipped.

A completed audit exits 0 even when it reports findings. Unreadable or
truncated discovery exits 3. Candidate evaluation failure exits 5. The
classic scan and portable CI gate keep their existing output formats.
