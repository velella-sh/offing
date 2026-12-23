---
title: Fix hints in guard answers
---

# 0116. Fix hints in guard answers

**Status:** accepted

A blocked write named a replacement in prose, so an agent still had to guess a
version or a command. Guard answers, snippet findings and the Claude Code,
Codex and Cursor hook feedback now carry two optional fields:

- `suggestedVersion`: Ebb's recommended release line for a Node.js or Python
  runtime, or the version in an Action's reviewed replacement.
- `fixCommand`: `npm` or `pip` uninstall and install, built only when both the
  checked package and the reviewed replacement are lowercase registry names.
  Offing prints it and never runs it.

Ebb does not record the latest release of a package, so a package command names
no version and the package manager resolves it. Runtime and Action findings get
no command, because no shell command edits the file being written. The
post-edit hook omits runtime versions: reading a release schedule in each new
process does not fit its 200 ms budget.

`offing.agent-guard.response.v1` and `offing.check-snippet.v1` gain the fields
additively. A strict validator holding the earlier schema rejects an answer
that carries them. The published conformance checker accepts them.

[Agent Guard protocol v1](../spec/agent-guard/v1.md)
