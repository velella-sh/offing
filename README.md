<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/velella-sh/offing/main/.github/assets/mark-night.svg"><img src="https://raw.githubusercontent.com/velella-sh/offing/main/.github/assets/mark-day.svg" width="96" height="96" alt="Offing"></picture></p>
<h1 align="center">Offing</h1>
<p align="center"><strong>See what's in the offing. Fix it before it lands.</strong><br>Local-first end-of-life and deprecation scanner for your repository.</p>

<p align="center"><a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/velella-sh/offing/ci.yml?branch=main&label=CI&logo=github&logoColor=white&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="Coverage" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fvelella-sh%2Foffing%2Fbadges%2Fcoverage.json&labelColor=1F1F28&style=flat"></a>
  <a href="https://www.npmjs.com/package/@velella/offing"><img alt="npm" src="https://img.shields.io/npm/v/@velella/offing?logo=npm&logoColor=white&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/offing/blob/main/LICENSE"><img alt="License: Apache-2.0" src="https://img.shields.io/github/license/velella-sh/offing?labelColor=1F1F28&color=6A5590&style=flat"></a>
  <!-- <a href="https://github.com/velella-sh/offing/actions/workflows/ci.yml"><img alt="Offing" src="https://raw.githubusercontent.com/velella-sh/offing/badges/offing-badge.svg"></a> -->
  <a href="https://securityscorecards.dev/viewer/?uri=github.com/velella-sh/offing"><img alt="OpenSSF Scorecard" src="https://img.shields.io/ossf-scorecard/github.com/velella-sh/offing?label=openssf%20scorecard&labelColor=1F1F28&color=6A5590&style=flat"></a>
  <a href="https://github.com/velella-sh/ebb"><img alt="EOL data by Ebb" src="https://raw.githubusercontent.com/velella-sh/offing/main/brand/badges/eol-data-by-ebb.svg"></a>
  <!-- <a href="https://skills.sh/velella-sh/offing/offing"><img alt="skills.sh" src="https://skills.sh/b/velella-sh/offing"></a></p> -->

**Three jobs:** find what is ending, fix it, and keep new deprecations out.

| Job | Run |
| --- | --- |
| Find what reaches end of life | `npx @velella/offing scan .` |
| Preview the fix, nothing is written | `npx @velella/offing fix . --dry-run` |
| Stop a deprecated package before it is installed | `npx @velella/offing guard npm install <package>` |

<p align="center"><img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/assets/demos/hero.gif" width="900" alt="Terminal recording: npx @velella/offing scan . reports the deprecated request package and an end-of-life Node.js range with file, line, replacement and sources, then offing fix . --dry-run previews the patch"></p>

<p align="center"><a href="https://velella.sh/offing/i18n/zh/">中文</a> · <a href="https://velella.sh/offing/i18n/ja/">日本語</a> · <a href="https://velella.sh/offing/i18n/es/">Español</a> · <a href="https://velella.sh/offing/i18n/pt/">Português</a> · <a href="https://velella.sh/offing/i18n/fa/">فارسی</a></p>

**Vulnerability scanners tell you what is exploitable today. Offing tells you what stops working next.**

Runtimes, packages and GitHub Actions get end-of-life dates and deprecation notices. Nobody reads those notices, so the first sign is a red CI run on the deadline. Offing reads your repository, finds every dependency on a deadline, and points at the exact file and line with the date, the source and the replacement.

- **Local-first.** It scans your checkout. Your code does not leave your machine.
- **Evidence, not guesses.** Every finding cites its source and says how confident the match is.
- **Built for agents too.** A coding agent can check a package before adding it, so it stops suggesting `request` in the year it went away.

## Try it now

Needs Node.js 22 or newer and a Git checkout. No install, no account, no config.

```bash
npx --yes @velella/offing scan .
```

```text
Found 5 lifecycle risks. The most urgent:
  HIGH Unsupported actions/checkout runtime (.github/workflows/ci.yml:9)
  MEDIUM Node.js 18 is end-of-life (package.json:5)
  MEDIUM Node.js 19 is end-of-life (package.json:5)
  …and 2 more below.

HIGH request is deprecated
package.json:8
Confidence: range
request is declared in dependencies as 2.88.2. The package is fully deprecated
and no new changes are expected.
Replacement: Native fetch or a maintained HTTP client
Deadline: 2020-02-11
Advisories: GHSA-p8p7-x288-28g6
Usage: src/client.js:1 — import request
Usage: src/client.js:4 — call request.get
Source: https://www.npmjs.com/package/request
```

Then preview the fix without writing anything: `npx --yes @velella/offing fix . --dry-run`. Want the calendar view? `npx --yes @velella/offing forecast .` lists what ends in the next twelve months, month by month.

## Where it fits

| You want to                              | Run                                                                                                                                                                                                           |
| ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| See what is ending in this repository    | `npx @velella/offing scan .`                                                                                                                                                                                  |
| See what ends in the next twelve months  | `npx @velella/offing forecast .`                                                                                                                                                                              |
| Check one dependency before you add it   | `npx @velella/ebb check pkg:npm/request@2.88.2`                                                                                                                                                            |
| Stop deprecated code before it is pushed | `npx @velella/offing init --hooks --dry-run` previews the Git hook                                                                                                                                            |
| Gate every pull request                  | the [GitHub Action](https://velella.sh/offing/GITHUB_ACTION/) below                                                                                                                                           |
| Keep your coding agent honest            | `npx skills add velella-sh/offing` ([Agent Skill](https://velella.sh/offing/AGENT_SKILLS/)) or the [local MCP server](https://velella.sh/offing/MCP/) (also [`llms.txt`](https://velella.sh/offing/llms.txt)) |

Add it to CI:

```yaml
- uses: actions/checkout@v7
- uses: velella-sh/offing@v0.1.5
```

It comments on the pull request once and updates the comment on every push.

## What it reads

Node.js and npm, Python, Go, Rust, GitHub Actions and more. See [Ecosystems](https://velella.sh/offing/ECOSYSTEMS/) for every file it reads and what it reports, and the [compatibility matrix](https://velella.sh/offing/COMPATIBILITY/#ecosystem-coverage) for how deep each one goes.

Lifecycle data comes from [Ebb](https://github.com/velella-sh/ebb), an open dataset, and it is signed and versioned so a scan is reproducible. This release bundles Ebb data version `0.3.1` ([release notes](https://github.com/velella-sh/ebb/releases/tag/v0.3.1)).

## Demos

Recorded from the published CLI. The agent and bot recordings are replays: no model or agent host is running.

<details>
<summary>Guard a package install</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/guard.gif" width="900" alt="Terminal recording: offing guard refuses to install the deprecated request package and names the replacement">

</details>

<details>
<summary>Forecast a Fleet of repositories</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/fleet.gif" width="900" alt="Terminal recording: offing forecast reads a saved Fleet capture of 20 repositories and groups Node.js 18 deadlines by owner">

</details>

<details>
<summary>Find runtime drift</summary>

[Against production](docs/DRIFT.md#production-drift): `offing drift . --inventory lambda.json`

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/drift.gif" width="900" alt="Terminal recording: offing drift lists every Node.js and Python pin of a repository and shows that they select releases 18 and 22">

</details>

<details>
<summary>Trace container image lineage</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/lineage.gif" width="900" alt="Terminal recording: offing lineage traces each container image base and marks the end-of-life ones">

</details>

<details>
<summary>Rescue GitHub Actions workflows</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/actions-rescue.gif" width="900" alt="Terminal recording: offing fix --actions --dry-run previews new action versions, a new job image and a replacement for set-output">

</details>

<details>
<summary>The weekly migration bot (recorded replay)</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/eol-bot.gif" width="900" alt="Terminal recording: a recorded autopilot replay migrates a sample project and runs its tests, with no model">

</details>

<details>
<summary>Organization dashboard</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/org-dashboard.gif" width="900" alt="Terminal recording: offing org-dashboard exports dashboard data from a sample Fleet recording">

</details>

<details>
<summary>Upgrade on demand</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/upgrade-on-demand.gif" width="900" alt="Terminal recording: offing upgrade nodejs 24 --dry-run previews the changed version pins">

</details>

<details>
<summary>Agent hook replay for Claude Code</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-claude-code.gif" width="900" alt="Terminal recording: a replayed Claude Code hook payload reports jade and returns a fix command">

</details>

<details>
<summary>Agent hook replay for Codex</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-codex.gif" width="900" alt="Terminal recording: a replayed Codex hook payload reports jade and returns a fix command">

</details>

<details>
<summary>Agent hook replay for Cursor</summary>

<img src="https://raw.githubusercontent.com/velella-sh/offing/main/docs/demos/agents-fresh-cursor.gif" width="900" alt="Terminal recording: a replayed Cursor hook payload reports jade and returns a fix command">

</details>

## Does it work?

- [Offing measured 50 of 60 pinned repositories, and workflow validation stayed green in all 45 GitHub Actions fixer cases.](https://velella.sh/offing/fix-evals/) [Raw run report](https://github.com/velella-sh/offing/blob/main/benchmarks/fix-evals/results/2026-11-28/report.json).
- [The State of EOL 2027 study analyzed 1,000 of 1,000 pinned public GitHub repositories and found at least one runtime past end of life in 383 of the 1,000 successful scans.](https://velella.sh/offing/reports/state-of-eol-2027/#lifecycle-findings)

How it differs from tools you already run: [Renovate](https://velella.sh/offing/compare/renovate/), [Dependabot](https://velella.sh/offing/compare/dependabot/), [endoflife.date](https://velella.sh/offing/compare/endoflife-date/), [HeroDevs](https://velella.sh/offing/compare/herodevs/) and [xeol](https://velella.sh/offing/compare/xeol/). The [comparison overview](https://velella.sh/offing/compare/) has the measurements.

## Go further

- [Quickstart](https://velella.sh/offing/QUICKSTART/): first scan, baselines, adopting Offing on a repository that already has findings.
- [Demos](https://velella.sh/offing/DEMO/): recordings of the dependency guard, fix previews, baselines and forecasts.
- [Usage guide](https://velella.sh/offing/USAGE/) and [CLI reference](https://velella.sh/offing/CLI/).
- [Autopilot](https://velella.sh/offing/launch/let-autopilot-do-the-upgrade/), [Fleet](https://velella.sh/offing/FLEET/) and [Campaigns](https://velella.sh/offing/CAMPAIGNS/) for upgrades across many repositories.
- [Roadmap](https://velella.sh/offing/ROADMAP/), [architecture](https://velella.sh/offing/ARCHITECTURE/) and [validation](https://velella.sh/offing/VALIDATION/).

If Offing catches something before it breaks your build, a star helps other people find it. [Questions and issues](https://github.com/velella-sh/offing/issues) · [Security](https://github.com/velella-sh/offing/blob/main/SECURITY.md) · [Contributing](https://github.com/velella-sh/offing/blob/main/CONTRIBUTING.md)

## License and brand

Offing source code is licensed under the [Apache License 2.0](https://github.com/velella-sh/offing/blob/main/LICENSE). The lifecycle data it reads comes from [Ebb](https://github.com/velella-sh/ebb) (`@velella/ebb`): code under the [MIT License](https://github.com/velella-sh/ebb/blob/main/LICENSE), dataset under [CC BY 4.0](https://github.com/velella-sh/ebb/blob/main/LICENSE-DATA), attribution in [`ATTRIBUTION.md`](https://github.com/velella-sh/ebb/blob/main/ATTRIBUTION.md). The Offing name, logo, and files in [`brand/`](https://github.com/velella-sh/offing/tree/main/brand) are proprietary brand assets under separate [brand asset terms](https://github.com/velella-sh/offing/blob/main/brand/LICENSE.md).
