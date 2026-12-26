---
title: Launch drafts for maintainers
---

# Launch drafts for maintainers

The user-facing guides are in the [launch kit](https://velella.sh/offing/launch/).

The [State of EOL 2027 outreach drafts](https://velella.sh/offing/internal/launch/state-of-eol-2027/) cover the dated study and its interactive gallery.

Launch materials for maintainers. Use the author notes for Hacker News and
Reddit to write in your own words. Review the social drafts and editorial note
against the current release and the channel's rules before sharing them.

| Draft | Channel | What it is for |
| --- | --- | --- |
| [show-hn.md](https://velella.sh/offing/internal/launch/show-hn/) | Hacker News (Show HN) | Author notes with the forecast, guard, and benchmark evidence |
| [reddit-devops.md](https://velella.sh/offing/internal/launch/reddit-devops/) | r/devops, r/programming | Separate author notes for the weekly promotion thread and a technical write-up |
| [newsletters.md](https://velella.sh/offing/internal/launch/newsletters/) | Newsletters | A 150-word note and five editorial suggestion routes |
| [social.md](https://velella.sh/offing/internal/launch/social/) | X, Bluesky, Mastodon, LinkedIn | A four-post thread, two standalone drafts, and clip captions |
| [screenshots.md](https://velella.sh/offing/internal/launch/screenshots/) | Any channel | The existing screenshots, what each shows, and where to use it |
| [FAQ answers](https://velella.sh/offing/internal/launch/faq-answers/) | Any channel | Five questions with links to release and benchmark evidence |

## Before you post

- Post one channel at a time and stay to answer replies. Cross-posting the same
  text everywhere on the same day reads as a campaign.
- Use the current release or install command from the repository. Keep the
  version shown in a recording and the version used for a benchmark tied to
  the evidence for each.
- Keep the claims as written. Do not add stars, download counts, user counts, or
  "fastest" or "best" claims. The project publishes adoption numbers only from
  reproducible public sources ([ADOPTION.md](https://velella.sh/offing/internal/ADOPTION/)).
- Do not imply hosted analysis, automatic code changes, complete ecosystem
  coverage, or guaranteed migration safety. Those are explicitly out of scope in
  the [distribution brand checklist](https://velella.sh/offing/internal/DISTRIBUTION_BRAND/).
- When a channel needs an image, upload the file listed in
  [screenshots.md](https://velella.sh/offing/internal/launch/screenshots/). Do not invent a screenshot or edit a finding
  count into one.
- Disclose that you maintain the project where the channel requires it, and
  follow the channel's self-promotion rules.
- These pages publish with the documentation site. Keep private contacts,
  embargo dates, and unreleased claims out of them.

## Fact check

| Claim used in the drafts | Source in this repository |
| --- | --- |
| Scans run locally, make no network requests, and need no account | [PRIVACY.md](https://velella.sh/offing/PRIVACY/), [README.md](https://github.com/velella-sh/offing/blob/main/README.md) |
| Findings include severity, exact file and line, replacement, evidence, and migration context | [README.md](https://github.com/velella-sh/offing/blob/main/README.md), [QUICKSTART.md](https://velella.sh/offing/QUICKSTART/), [MIGRATION_PACKETS.md](https://velella.sh/offing/MIGRATION_PACKETS/) |
| Every lifecycle claim cites an authoritative, versioned source; rules are reviewed data | [AGENTS.md](https://github.com/velella-sh/offing/blob/main/AGENTS.md), [RULES.md](https://velella.sh/offing/RULES/), [CONTRIBUTING.md](https://github.com/velella-sh/offing/blob/main/CONTRIBUTING.md) |
| Detectors parse repository files and never execute repository code | [AGENTS.md](https://github.com/velella-sh/offing/blob/main/AGENTS.md), [PRIVACY.md](https://velella.sh/offing/PRIVACY/) |
| A baseline accepts known findings with an owner, reason, and expiry; CI gates on severity | [GITHUB_ACTION.md](https://velella.sh/offing/GITHUB_ACTION/) |
| The GitHub Action writes annotations, a job summary, an optional PR comment, and optional SARIF | [GITHUB_ACTION.md](https://velella.sh/offing/GITHUB_ACTION/) |
| The GitLab CI/CD component writes a JSON report and a Code Quality report | [GITLAB.md](https://velella.sh/offing/GITLAB/) |
| The MCP tools cover scan, list, explain, context, verify, and check | [MCP.md](https://velella.sh/offing/MCP/) |
| Ecosystem coverage and maturity levels | [COMPATIBILITY.md](https://velella.sh/offing/COMPATIBILITY/) |
| A package with no rule reports `no-data`, which is not a claim of safety | [README.md](https://github.com/velella-sh/offing/blob/main/README.md), [QUICKSTART.md](https://velella.sh/offing/QUICKSTART/) |
| Corpus results, including false positives and false negatives | [VALIDATION.md](https://velella.sh/offing/VALIDATION/) |
| In recorded Codex and Cursor runs, pre-write hooks denied 153 of 160 requested risky edits (95.6%) and blocked 0 of 40 clean controls | [Pinned guardrail benchmark](https://github.com/velella-sh/offing/blob/0558ad6638bbfab5dad2fbf4e12d040c57f9ff2a/docs/BENCHMARKS.md#agent-guardrail-benchmark) |
| Scope limits and approved brand language | [DISTRIBUTION_BRAND.md](https://velella.sh/offing/internal/DISTRIBUTION_BRAND/), [PRODUCT.md](https://velella.sh/offing/internal/PRODUCT/) |

## Assets

The forecast and guard guides use stills from the 0.1.1 recordings. The other launch captures are in
[`docs/assets/screenshots/`](https://github.com/velella-sh/offing/tree/main/docs/assets/screenshots).
The [screenshot guide](https://velella.sh/offing/internal/launch/screenshots/) records the source and purpose of each capture.

## After the launch

Keep questions and corrections in the issue tracker, and turn
repeated questions into documentation or detector work. Do not promise a date
for a detector or a rule that has no reviewed source.
