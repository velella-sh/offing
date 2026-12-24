---
title: Agent staleness leaderboard
description: Measured lifecycle findings in coding-agent outputs, grouped by model and Offing setup.
layout: doc
---

# Agent staleness leaderboard

How often does a coding agent pick a deprecated dependency, an end-of-life runtime, or a removed API when writing a project file?

## Results

**No measured results yet.** Follow the [first measured run](https://github.com/velella-sh/offing/issues/996) for progress.

::record-table{from="agent-leaderboard" anchor="result-" caption="Recorded outcomes by agent, model, and setup" columns='[{"field":"agent","label":"Agent and model"},{"field":"setup","label":"Setup and starting project"},{"field":"attempts","label":"Attempts","kind":"number"},{"field":"completed","label":"Scored outputs","kind":"number"},{"field":"stale","label":"With findings","kind":"number"},{"field":"ratePercent","label":"Staleness (%)","kind":"number"},{"field":"interval","label":"95% Wilson interval"},{"field":"ciRun","label":"CI run","kind":"url"},{"field":"commit","label":"Commit","kind":"url"}]'}

::bar-chart{from="agent-leaderboard" category="label" value="rate" format="percent" domain="0,1" title="Share of scored outputs with a lifecycle finding" href="href" missing="No scored outputs"}

## Method

The benchmark gives agents fixed, version-free tasks that ask for one project file. Each cohort groups attempts by agent version, model, settings, starting project, and setup. The benchmark defaults to five attempts per task and setup.

- **Plain** uses the task prompt.
- **Hooks** adds Offing’s project instructions and hooks where the agent supports them. The monthly run leaves this setup out, because it turns agent hooks off.
- **Context** adds Offing’s stack context for the starting project to the prompt.

Offing scores an output as stale when it finds at least one lifecycle issue covered by its pinned rules. That includes end-of-life runtimes, deprecated dependencies, and deprecated or removed APIs where the source analyzers have evidence. The denominator is completed attempts with a scored output. Attempts without a scorable output stay in the attempt count. The 95% Wilson interval describes uncertainty in the observed share. A cohort with zero scored outputs has no estimate or interval. The benchmark includes cohorts where Offing has little effect or increases the finding rate.

## Monthly run

A scheduled workflow captures the cohort under an owner-approved spend cap. One task in five is written fresh each month and published only with that month’s results. A second program recounts every number from the stored attempts before the data is proposed. Each row links the CI run that captured its numbers and the scored commit.

## Limits

The scorer reads saved files offline. Runtime behavior, dynamically chosen dependencies, and lifecycle changes absent from the bundled evidence fall outside the measurement. The result applies to the recorded tasks, agent settings, and scoring pins. Prompt and model changes can change the outcome.

The [replay and scoring guide](https://github.com/velella-sh/offing/tree/main/benchmarks/agent-harness#rebuild-the-leaderboard-offline) explains the run metadata and how to reproduce a result. The [public task definitions](https://github.com/velella-sh/offing/blob/main/benchmarks/agent-staleness/tasks.json) describe the starter cohort. Held-out tasks are released with their experiments.

```sh
npm run leaderboard -- --check-committed
```
