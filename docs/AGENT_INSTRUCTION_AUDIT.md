---
title: Agent instruction audit
description: Find end-of-life runtimes and deprecated packages in the examples of your agent instruction files.
---

# Agent instruction audit

```bash
offing scan . --instructions                     # Markdown
offing scan . --instructions --json              # also: --format json
offing scan . --instructions --data-version <v>  # pin the lifecycle data
```

The audit reads the instructions your repository gives to coding agents and reports examples that lead to an end-of-life or deprecated choice, with the file, heading, line, source and replacement. It runs offline, executes nothing and changes no file. Reports hold no command or block text. It takes one local directory and cannot be combined with `--ci`; the ordinary `offing scan` does not read these examples.

## Files it reads

`AGENTS.md`, `CLAUDE.md`, `SKILL.md`, `.md` and `.mdc` files under `.cursor/rules/`, and `.github/copilot-instructions.md`, in any directory. The section Offing itself manages is skipped.

## What it checks

- Fenced blocks that the [answer check](ANSWER_CHECK_CONTRACT.md) types, such as a `dockerfile` block.
- `npm`, `pnpm`, `yarn`, `bun`, `pip` and `uv` install commands that name registry packages, in a shell block or inline code. Only common install flags are accepted.
- `nvm use|install <version>` and `pyenv install|use <version>`.

## Ignore rules

`ignore` patterns in a `.offing.json` apply to its own directory and below. Vendor and build directories (`node_modules`, `vendor`, `dist`, `build`, `fixtures` and the like) and symlinks are never followed.

## Outcomes

| Status | Meaning |
|---|---|
| `finding` | Ebb has lifecycle evidence for the example. |
| `no-data` | Checked, and Ebb has no lifecycle evidence. This does not mean the choice is supported. |
| `unknown` | Ambiguous prose, an unsupported command or an unsupported block. Nothing was judged. |
| `historical` | The heading or the line before marks the example as historical or negative. |
| `error` | The check of this example failed. |

## Limits

One run reads at most 20,000 directory entries, 200 instruction files and 300 examples, and 1 MB and 100 blocks per file. A limit, an unreadable file and an invalid `.offing.json` appear under `issues`; symlinks and unsupported files do too.

| Exit | Meaning |
|---|---|
| `0` | The audit completed, with or without findings. |
| `2` | Invalid arguments. |
| `3` | Something was not read: unreadable input, a limit, or an invalid ignore configuration. |
| `5` | An example could not be evaluated. |

## Try it

[`tests/fixtures/agent-instruction-audit-02d`](https://github.com/velella-sh/offing/tree/main/tests/fixtures/agent-instruction-audit-02d) holds one file of each format:

```bash
offing scan tests/fixtures/agent-instruction-audit-02d --instructions
```

It reports five findings, two `unknown` examples and one `historical` example. See the [schema](SCHEMAS.md#instruction-audit).
