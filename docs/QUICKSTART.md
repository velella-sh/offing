---
title: "Quickstart"
description: "Five copy-paste steps, from the first scan to a baseline in CI. You need Node.js 22 or newer and a repository to scan. Every command runs locally; nothing is uploaded."
---

# Quickstart

Five copy-paste steps, from the first scan to a baseline in CI. You need Node.js 22 or newer and a repository to scan. Every command runs locally; nothing is uploaded.

> [!NOTE]
> Scans run locally and upload nothing. `npx` may download Offing and its dependencies before the scan starts.

## 1. Run Offing without configuration

From the directory you want to scan:

```bash
npx --yes @velella/offing
```

No subcommand is needed. Offing scans the current directory and prints the top findings and upcoming lifecycle deadlines. After installation, it reads repository files such as manifests, lockfiles, workflows, and source files, plus local Ebb lifecycle data. The first run never prompts, writes files, or uses the network. If Git history is unavailable, it still scans the files on disk. For the full report with finding IDs, replacements, and evidence, run `npx --yes @velella/offing scan .`. Use `npx --yes @velella/offing --json` for the structured forecast without the next-step hints.

If the first Autopilot wave has confirmed offline codemods, the forecast ends with their count. Run `npx --yes @velella/offing autopilot . --dry-run --wave 0` to see which findings have a deterministic edit available. The preview uses the current files without applying patches or running tests. If the wave has no offline fixes, the forecast says there is nothing for Autopilot to fix and omits the preview command.

The bare invocation requires Offing 0.1.2 or later. Use a checkout of Offing to try it before release.

### Try the demo

From a checkout of [Offing](https://github.com/velella-sh/offing), run:

```bash
npm ci
npm run example --silent -- demo --as-of 2026-10-25
```

The example runner copies the demo into a temporary directory and runs Offing there without a subcommand. The fixed date makes the output reproducible:

```text
Weather: clear
Forecast: 2026-10-25 to 2027-10-25
Lifecycle findings: 5; upcoming deadlines: 0; no data: 0.
  HIGH Unsupported actions/checkout runtime (.github/workflows/ci.yml:9)
  MEDIUM Node.js 18 is end-of-life (package.json:5)
  MEDIUM Node.js 19 is end-of-life (package.json:5)
Git history is not available; Offing scanned the files on disk.

Next: offing forecast
Next: offing init --hooks
Next: offing init --agents (add agent guard instructions)
```

### First download size

On macOS arm64 with Node.js 22.23.1 and npm 10.9.8, a clean-cache `npx` install of the published `@velella/offing@0.1.1` downloaded **5,208,351 compressed bytes** (about 5.21 MB) across 12 package tarballs, including dependencies. This excludes registry metadata and protocol overhead; the exact size can vary by platform and dependency versions. To remeasure from the Offing checkout, run `npm run benchmark:first-run -- --npx-size`.

### Time to the first forecast

A hosted release dry run installed the `velella-offing-0.1.1.tgz` candidate from commit `b2597c58488f` against pinned snapshots of Koa, Sample Project, and Bubble Tea. Each of the 18 samples used a fresh npm cache. The candidate came from a local tarball, so the tarball download span measures its registry dependencies. The report also records npm's full install phase, which includes downloads, and the time from the end of installation to the first forecast. [Candidate timing evidence](https://github.com/velella-sh/offing/actions/runs/47486225925)

| Hosted runner | Node.js 22.23.5 | Node.js 24.22.3 |
| --- | ---: | ---: |
| Linux x64 | 1.827–3.242 s | 2.473–3.047 s |
| macOS arm64 | 4.417–5.481 s | 4.145–5.283 s |
| Windows x64 | 6.079–7.797 s | 7.131–8.078 s |

All 18 samples passed the 10-second budget in this dry run. The same gate retains timings when a sample misses, as it did in an earlier Windows run on Node.js 22. [Earlier timing evidence](https://github.com/velella-sh/offing/actions/runs/46086052323)

The weekly benchmark installs an exact published version from npm, so its tarball download span also covers Offing itself. The published `@velella/offing@0.1.1` installed on five runner pairs but its bare invocation printed no forecast. The macOS Node.js 24 job was canceled. The published first-forecast budget remains unverified. [Published 0.1.1 timing evidence](https://github.com/velella-sh/offing/actions/runs/46466927361) · [Weekly First minute runs](https://github.com/velella-sh/offing/actions/workflows/first-minute.yml)

## 2. Check one dependency before adding it

```bash
npx @velella/ebb check pkg:npm/request@2.88.2
```

[Ebb](https://velella.sh/ebb/) answers this: the command prints the lifecycle problem, the replacement, and the evidence. It exits `1` when the package is deprecated or worse (`--fail-on`) and `0` otherwise. `no-data` means Ebb has no rule for the package, not that it is safe.

## 3. Read the evidence for one finding

Pick one supported finding from the full scan. To review its source and migration
context, make a local edit, and verify the outcome before setting up CI, follow
[Verify one local edit](RECEIPTS.md#verify-one-local-edit). The recipe uses the installed
CLI and keeps its evidence outside your checkout. If the scan has no supported
finding you can address, stop there.

## 4. Add the check to CI

Create `.github/workflows/offing.yml`:

```yaml
name: Offing

on:
  pull_request:

permissions:
  contents: read

jobs:
  scan:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: velella-sh/offing@v0.1.1
        with:
          fail-on-severity: high
```

The action annotates the pull request, can upload SARIF to code scanning, and fails the job on a finding at or above the chosen severity. See the [GitHub Action guide](GITHUB_ACTION.md) for inputs, permissions, and artifacts.

## 5. Add a baseline

Accept the findings you already know about, then report only new regressions:

```bash
npx @velella/offing baseline .
npx @velella/offing scan . --baseline .offing-baseline.json
```

Commit `.offing-baseline.json`. The action reads the same file with `baseline: .offing-baseline.json`.

## Next

- [Install Offing on every channel](INSTALL.md)
- [Use it with an agent](AGENT_SKILLS.md) through the Agent Skill or the [local MCP server](MCP.md)
- [Lifecycle rules](RULES.md) and the [evidence policy](../CONTRIBUTING.md#evidence-policy)
- [Contribute](../CONTRIBUTING.md)
