---
title: Show HN author notes
---

# Show HN

The maintainer writes the submission and any replies in their own words. Use the
facts below to check the opening, demo, and benchmark claim.
[Hacker News guidelines](https://news.ycombinator.com/newsguidelines.html) · [Show HN guidelines](https://news.ycombinator.com/showhn.html)

## Opening facts

- Forecast identifies upcoming support deadlines in a checkout. The recording
  shows an Actions runtime deadline beside the workflow line that uses it.
  [Forecast guide](../../launch/forecast-in-30-seconds.md) · [0.1.1 recording](https://velella.sh/offing/demos/forecast.mp4)
- The terminal guard in published Offing `0.1.1` refuses an offline dry run for
  deprecated `request@2.88.2` before npm starts. Published project hooks give
  after-edit feedback. A checkout build with pre-write support is required for
  the pre-write examples in the host guides.
  [Guard guide](../../launch/guard-in-one-command.md) · [0.1.1 recording](https://velella.sh/offing/demos/guard.mp4)
- Benchmark fact for the first paragraph. In recorded Codex and Cursor runs,
  Offing’s hooks denied **153 of 160 requested risky edits (95.6%)** and
  blocked **0 of 40 clean controls**. This measures hook decisions for fixed
  single-file tasks, with one recorded model per host.
  [Pinned benchmark and raw results](https://github.com/velella-sh/offing/blob/0558ad6638bbfab5dad2fbf4e12d040c57f9ff2a/docs/BENCHMARKS.md#agent-guardrail-benchmark)

## Example readers can try

Prefix the title with `Show HN` and use the repository as the submission URL.
The forecast example runs from a
checkout with Node.js 22 or newer and shows how a dated rule connects to its
exact source line. The guard recording uses a separate package-install case.
[Repository](https://github.com/velella-sh/offing) · [Offing 0.1.1 release](https://github.com/velella-sh/offing/releases/tag/v0.1.1) · [Runnable forecast example](../../launch/forecast-in-30-seconds.md)

For technical replies, keep the benchmark result tied to hook decisions.
The raw inputs show fixed prompts and recorded outcomes, and some denied
requests later had an accepted replacement. A scan parses repository files
locally, and the compatibility matrix documents rule coverage.
[Benchmark method](https://github.com/velella-sh/offing/blob/0558ad6638bbfab5dad2fbf4e12d040c57f9ff2a/docs/BENCHMARKS.md#agent-guardrail-benchmark) · [Compatibility](../../COMPATIBILITY.md)
