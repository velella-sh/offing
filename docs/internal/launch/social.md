---
title: Social drafts
---

# Social posts

## X and Bluesky thread

The two clips use the published Offing `0.1.1` package. Attach the matching
video and captions for posts 2 and 3. Each post fits both services.
[X character limits](https://docs.x.com/fundamentals/counting-characters) · [Bluesky post limits](https://bsky.network/docs/intent-links/)

**Post 1**

```text
I maintain Offing, a local CLI for lifecycle deadlines in a checkout. The forecast shows where a dated runtime, package, or Action is used. The terminal guard checks a proposed install before the package manager starts.
```

**Post 2**

```text
This Offing 0.1.1 recording shows a GitHub Actions workflow with an upcoming checkout runtime deadline. The forecast lists the deadline and the workflow line. Try the example: https://velella.sh/offing/launch/forecast-in-30-seconds/
```

[Forecast clip](https://velella.sh/offing/demos/forecast.mp4) · [Forecast captions](https://velella.sh/offing/demos/forecast.srt)

The forecast video shows a terminal grouping lifecycle events by date and
pointing to the affected workflow line in a demo checkout.

**Post 3**

```text
The 0.1.1 terminal guard refuses an offline dry run for deprecated request@2.88.2 before npm starts. Published project hooks give after-edit feedback. The pre-write hook examples use a checkout build. https://velella.sh/offing/launch/guard-in-one-command/
```

[Guard clip](https://velella.sh/offing/demos/guard.mp4) · [Guard captions](https://velella.sh/offing/demos/guard.srt)

The guard video shows a refused npm command, the package deprecation, its
evidence URL, and a short native fetch example.

**Post 4**

```text
In recorded Codex and Cursor runs with a checkout build, Offing denied 153 of 160 requested risky edits (95.6%) and blocked 0 of 40 clean controls. The tasks and models were fixed. https://velella.sh/offing/BENCHMARKS/#agent-guardrail-benchmark
```

[Pinned benchmark and raw results](https://github.com/velella-sh/offing/blob/0558ad6638bbfab5dad2fbf4e12d040c57f9ff2a/docs/BENCHMARKS.md#agent-guardrail-benchmark)

## Mastodon

Attach `../assets/screenshots/treemap.webp`.

```text
Offing finds lifecycle deadlines locally in a repository and shows the files and lines that use the affected versions. Its terminal guard can check a proposed install before the package manager starts.

In recorded Codex and Cursor runs with a checkout build, Offing denied 153 of 160 requested risky edits (95.6%) and blocked 0 of 40 clean controls. The benchmark used fixed tasks and one model per host.

https://velella.sh/offing/BENCHMARKS/#agent-guardrail-benchmark
```

Alt text for the image describes a treemap of findings by file, sized by
severity-weighted finding count and colored by each file's highest severity.

## LinkedIn

Attach `../assets/screenshots/job-summary.webp`.

```text
Offing shows lifecycle deadlines in a checkout and points to the file and line using each affected version. The GitHub Action can report findings during review.

The 0.1.1 demo starts with a forecast for a GitHub Actions checkout runtime. A second recording shows the terminal guard refusing a deprecated package before npm starts. Its published agent hooks give after-edit feedback.

In recorded Codex and Cursor runs with a checkout build, Offing denied 153 of 160 requested risky edits (95.6%) and blocked 0 of 40 clean controls. The benchmark used fixed tasks and one model per host.

https://velella.sh/offing/BENCHMARKS/#agent-guardrail-benchmark
```

Alt text for the image describes a GitHub Actions job summary showing two high
and one medium finding, with file locations and evidence labels.
