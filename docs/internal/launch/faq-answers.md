---
title: Evidence for launch questions
permalink: /internal/launch/faq-answers/
---

# Evidence for launch questions

Use these facts and links when answering questions about the launch. For setup and troubleshooting, see the [Offing FAQ](https://velella.sh/offing/launch/FAQ/).

## What can I try from the published release?

Run the forecast in a local checkout with Node.js 22 or newer. The pinned example uses an August 2026 reference date so it reproduces the September deadline and workflow line from the recording. The terminal guard in published Offing `0.1.1` refuses the deprecated `request@2.88.2` dry run before npm starts. Published project hooks provide after-edit feedback. To try the pre-write hook examples, build a checkout with pre-write support.
[Forecast example](https://velella.sh/offing/launch/forecast-in-30-seconds/) · [Guard setup and release details](https://velella.sh/offing/launch/guard-in-one-command/)

## How does Offing know a version is going out of support?

The forecast matches the version it finds in a repository with reviewed lifecycle rules. A finding identifies the rule, the evidence source, and the affected file and line. If `ebb check` reports `no-data`, the loaded dataset has no applicable rule for that version. Check the project's upstream support information for that case.
[Rule evidence](https://velella.sh/offing/RULES/) · [Offing and Ebb](https://velella.sh/offing/launch/offing-and-ebb/) · [Coverage by ecosystem](https://velella.sh/offing/COMPATIBILITY/)

## What does the 95.6% benchmark measure?

With pre-write hooks from a checkout build, Offing denied 153 of 160 requested risky edits (95.6%) and blocked 0 of 40 clean controls in recorded Codex and Cursor runs. The benchmark paired each task with a run using the same prompt and model with hooks off. It measures hook decisions for fixed, single-file tasks. Build and application outcomes fall outside the sample.
[Method and reproduction steps](https://velella.sh/offing/launch/how-we-measured/) · [Pinned results](https://github.com/velella-sh/offing/blob/0558ad6638bbfab5dad2fbf4e12d040c57f9ff2a/docs/BENCHMARKS.md#agent-guardrail-benchmark)

## Do I need an account or have to upload the repository?

A local scan reads the checkout and lifecycle data on your machine, needs no account, and makes no network requests. Installing Offing from npm or fetching an optional dataset is a separate operation. Check the privacy guide before enabling an integration that posts a report or runs on a hosted service.
[Privacy and network behavior](https://velella.sh/offing/PRIVACY/)

## How does this fit with Renovate or Dependabot?

Update bots report available versions and can automate dependency updates. Offing reports lifecycle events, including support deadlines, and points to the affected declaration or usage. Both can run in the same repository. The comparison names where the tools' coverage overlaps and where each has a different result.
[Measured comparison](https://velella.sh/offing/COMPARISON/)
