---
title: Agents that write today's code
description: Measure agent staleness, review agent pull requests inline, load stack context at session start, and guard Go, Java, and .NET snippets.
layout: guide
---

# Agents that write today's code

Keep coding agents off deprecated dependencies, end-of-life runtimes, and removed APIs across session start, pre-write edits, and pull request review.

## Measure agent staleness

The [Agent staleness leaderboard](https://velella.sh/offing/leaderboard/) compares plain prompts against Offing hooks and stack context on fixed, version-free project tasks. Each cohort scores saved files offline against pinned lifecycle rules and reports staleness rates with 95% Wilson intervals. The leaderboard page tracks progress toward the first measured run.

## Review agent pull requests inline

Copy the [workflow template](https://github.com/velella-sh/offing/blob/main/templates/workflows/offing-agent-review.yml) into `.github/workflows/` to run Offing in diff mode on same-repository pull requests. When Offing recognizes agent provenance on a pull request, it posts inline comments on added or changed lines with the deprecation, replacement, and evidence. See [Inline lifecycle reviews for coding agents](https://velella.sh/offing/AGENT_REVIEW/) for inputs and fork handling.

In a hosted sandbox check, a Codex-authored pull request that added `request@2.88.2` to `package.json` received an inline review from `github-actions[bot]` on line 5 recommending native `fetch` or a maintained HTTP client, plus a summary counting one introduced finding. [Sandbox pull request](https://github.com/velella-sh/offing-review-sandbox/pull/1) · [Hosted run](https://github.com/velella-sh/offing-review-sandbox/actions/runs/47512985290)

## Load stack context at session start

From your project root, run a scan and preview the hook configuration before starting a local agent session. [Stack context](https://velella.sh/offing/STACK_CONTEXT/) · [Hooks](https://velella.sh/offing/HOOKS/) · [MCP server](https://velella.sh/offing/MCP/)

```bash
offing scan .
offing init --hooks --dry-run
```

Once hooks are installed with `offing init --hooks`, `offing hook session-start <host>` reads the current UTC day's cached scan without rerunning detectors. On surfaces that run an Offing MCP server, the `stack_context` tool and `offing://stack/context` resource return the same `offing.stack-context.v1` summary, capped at 1,000 estimated tokens.

## Guard Go, Java, and .NET snippets

`offing check-snippet` and the `check_snippet` MCP tool parse Go, Java, and C# (.NET) snippets offline and flag deprecated or removed APIs before a file is written. [Check a snippet before writing](https://velella.sh/offing/check-snippet/)

```bash
printf '%s\n' 'import "io/ioutil"' | offing check-snippet --path main.go --json
printf '%s\n' 'import org.apache.log4j.Logger;' | offing check-snippet --path Demo.java --json
printf '%s\n' 'class Demo { void Run() { new System.Runtime.Serialization.Formatters.Binary.BinaryFormatter().Serialize(stream, value); } }' | offing check-snippet --path Program.cs --json
```

The Go check reports `go.api.io-ioutil.deprecated` (deprecated in Go 1.16). The Java check reports `java.maven.org.slf4j.slf4j-log4j12.relocated` (`org.slf4j:slf4j-reload4j`). The C# check reports `dotnet.api.binaryformatter.deprecated` (.NET 5) and `dotnet.api.binaryformatter.removed` (.NET 9). Pass `--project-file` (`go.mod`, `build.gradle`, `build.gradle.kts`, or a `.csproj` file) to compare findings against your project's declared target.
