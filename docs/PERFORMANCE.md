---
title: Performance
description: Recorded scan-time and memory results for Offing — method, hardware, repositories, and the commands that reproduce them.
---

# Performance

This page publishes Offing's recorded performance results. Every number below comes from a documented run in this repository; none is estimated. Budgets, gates, and benchmark harness detail live in [Benchmarks](BENCHMARKS.md). Accuracy and corpus growth live in [Validation](VALIDATION.md).

Scan time means local Offing analysis only. Network and Git checkout time are reported separately when a harness measures them, and are never mixed into the scan figures below.

## Hardware

Unless a row names something else, the reference runs used the development machine:

| Field | Value |
| --- | --- |
| OS | macOS (Apple silicon) |
| Node.js | 22 (22.23 for the monorepo reference; 26 for the first-run reference) |
| Network during measurement | none — scans and synthetic fixtures stay offline |

Treat every duration as a reference point, not a cross-machine guarantee. CI enforces the ceilings in [Benchmarks](BENCHMARKS.md); those ceilings carry roughly an order of magnitude of margin over the reference so runner noise does not trip them.

## Repositories and fixtures

| Suite | What is scanned | Where it is pinned |
| --- | --- | --- |
| v0.1 public corpus | 20 public repositories at immutable commits (ten Node.js, nine Python, one Node.js / GitHub Actions) | [`benchmarks/public-repositories/`](../benchmarks/public-repositories/); method in [Validation corpus](validation/corpus.md) |
| Smoke fixture | `tests/fixtures/smoke` (known deprecated npm package and Node.js runtime) | committed fixture; timed by `benchmarks/perf-budget.ts` |
| Synthetic monorepo | Temporary ~100k-file npm workspaces tree built offline | `benchmarks/monorepo.ts` (not a public repository) |
| Real monorepo (CI gate) | [`babel/babel`](https://github.com/babel/babel) at commit `992afd97a0535c1fa8a3d9eb33e8b5fde4ad2c55` | `.github/workflows/ci.yml` (`perf-budget` job); wall clock is gated, not published as a reference row here |
| Five largest public monorepos | [`microsoft/TypeScript`](https://github.com/microsoft/TypeScript), [`vercel/next.js`](https://github.com/vercel/next.js), [`microsoft/vscode`](https://github.com/microsoft/vscode), [`storybookjs/storybook`](https://github.com/storybookjs/storybook), [`facebook/react`](https://github.com/facebook/react) at the commits in [`benchmarks/large-monorepos.json`](../benchmarks/large-monorepos.json) | Nightly [Large monorepos](../.github/workflows/large-monorepos.yml) workflow; wall time and peak RSS published in the job summary and artifact |
| Source-usage corpus | 200 generated TypeScript files, plus this repository's `src/**/*.ts` for the engine comparison | `benchmarks/source-usage.ts` |

## Results

### Public corpus (v0.1, 20 repositories)

Recorded on the development machine as part of the v0.1 validation run published in [Validation corpus: Results](validation/corpus.md#results). Scan time excludes checkout.

| Measure | Result |
| --- | ---: |
| Repositories | 20 |
| Expected findings | 27 |
| Median scan time | 8.19 ms |
| p95 scan time | 48.88 ms |
| Slowest scan | 49.73 ms |

### Fixed smoke fixture (performance budget)

Reference run 2026-10-28 (macOS, Apple silicon, Node.js 22), published in [Benchmarks — Scan performance budget](BENCHMARKS.md#scan-performance-budget). One warm-up, then three measured in-process scans with caches off.

| Measurement | Budget | Reference |
| --- | ---: | ---: |
| Mean wall time | 2,000 ms | 4–11 ms |
| Peak resident set size | 768 MB | 87 MB |

### Synthetic ~100k-file monorepo

Reference run 2026-10-29 (macOS, Apple silicon, Node.js 22.23), published in [Benchmarks — Large-monorepo performance](BENCHMARKS.md#large-monorepo-performance). Caches disabled (`noCache: true`).

| Measurement | Budget | Reference |
| --- | ---: | ---: |
| Mean wall time (≥100,000 files) | 5,000 ms | 716 ms |
| Peak resident set size | observational (CI ceiling 1,536 MB) | 132 MB |
| Findings (synthetic fixture) | > 0 | 9 |

### Time to first useful finding

Reference run 2026-10-28 (macOS, Apple silicon, Node.js 26) against the local build on the smoke fixture, published in [Benchmarks — Time to first useful finding](BENCHMARKS.md#time-to-first-useful-finding).

| Measure | Result |
| --- | ---: |
| Clean scan wall time | 0.28 s |
| Findings reported | 4 |

### CLI start-up

Reference on the development machine after the fast `--version` path, published in [Benchmarks — CLI start-up budget](BENCHMARKS.md#cli-start-up-budget). Median of seven runs after one warm-up; CI ceiling 400 ms.

| Measure | Before fast path | Reference |
| --- | ---: | ---: |
| `offing --version` median wall time | ~940 ms | ~22 ms |

### Source-usage analysis

Reference runs published in [Benchmarks — Source usage analysis](BENCHMARKS.md#source-usage-analysis).

| Run | Date | Result |
| --- | --- | --- |
| Controlled 200-file corpus (400 expected usages) | 2026-10-14 | precision 1.0, recall 1.0, 29.64 ms |
| Regex vs tree-sitter on `src/**/*.ts` (120 files, 15 runs after warm-up) | 2026-10-21 | regex median 26.93 ms / p95 31.86 ms; tree-sitter median 131.70 ms / p95 151.55 ms (cold first run 240.60 ms) |

## Method

1. **Corpus scans** check out each pinned commit, run every built-in detector offline, compare findings to ground truth, and report per-repository scan time separately from checkout time ([Validation corpus](validation/corpus.md#method)).
2. **Budget benchmarks** copy or synthesize a fixture, disable scan caches, run a warm-up, then measure wall time and peak RSS in-process (`benchmarks/perf-budget.ts`, `benchmarks/monorepo.ts`). A scan that reports no findings fails the gate.
3. **Start-up** spawns the built CLI with `--version` only (`benchmarks/startup.ts`).
4. **First useful finding** times a clean scan of the smoke fixture (`benchmarks/first-run.ts`).
5. No suite executes repository code or uses the network during the timed scan itself.

## Reproduce

Requires Node.js 22 or newer. Corpus validation needs network once to fetch pinned repositories (or a warmed `OFFING_CORPUS_CACHE`); every other command below is offline after `npm ci`.

```bash
npm ci
npm run build --silent

# Smoke-fixture performance budget (CI gate).
npm run benchmark:perf-budget -- --check

# Synthetic ~100k-file monorepo (CI gate).
npm run benchmark:monorepo -- --check

# CLI start-up budget.
npm run benchmark:startup

# Bare Offing on the example repositories.
npm run benchmark:first-run

# Source-usage precision, recall, and engine comparison.
npm run benchmark:usage

# Public corpus (scan times appear in the harness summary; warm the cache first).
export OFFING_CORPUS_CACHE=~/.cache/offing-corpus
npm run corpus:warm   # once
npm run validate:public-repos -- --offline
```

## Artefacts

- Budget harnesses: [`benchmarks/perf-budget.ts`](../benchmarks/perf-budget.ts), [`benchmarks/monorepo.ts`](../benchmarks/monorepo.ts), [`benchmarks/startup.ts`](../benchmarks/startup.ts), [`benchmarks/first-run.ts`](../benchmarks/first-run.ts), [`benchmarks/source-usage.ts`](../benchmarks/source-usage.ts)
- Corpus harness and pins: [`benchmarks/public-repositories.ts`](../benchmarks/public-repositories.ts), [`benchmarks/public-repositories/`](../benchmarks/public-repositories/)
- Methodology and ceilings: [Benchmarks](BENCHMARKS.md)
- Accuracy record: [Validation](VALIDATION.md), [Validation corpus](validation/corpus.md)

## GitHub Action, from install to result

Measured on a GitHub-hosted `ubuntu-latest` runner on 2026-12-28, Node.js 24, one un-warmed run on the smoke fixture ([run 52306685564](https://github.com/velella-sh/offing/actions/runs/52306685564)). The `check` job in [CI](../.github/workflows/ci.yml) fails when a budget is passed.

| Phase | Measured | Budget |
| --- | ---: | ---: |
| Download of the source archive (network, not gated) | 534 ms for 3.8 MB | none |
| Archive with the bundle, gzipped | 6,794,723 bytes | 10,000,000 bytes |
| Unpack both archives | 133 ms | 5,000 ms |
| Load every bundled data file | 585 ms | 3,000 ms |
| Scan, from Node.js start to the written report | 528 ms | 5,000 ms |

The time budgets carry a 20% tolerance; the byte budget has none. A scan loads only the data files it needs, so the data figure is an upper bound that overlaps the scan figure.

The slowest step was the download: the source archive was 36.3 MB before `.gitattributes` left out `benchmarks/`, `docs/` (except `docs/spec/`), `tests/` and `validation/`. Reproduce with `npm run build && npm run build:action && node dist/benchmarks/action-cold-start.js --check`.

## Release cold-start matrix

[Release performance](https://github.com/velella-sh/offing/actions/workflows/release-performance.yml) compares the candidate ref's `npm pack` tarball, standalone binary and container with a pinned public version. The workflow reports the candidate commit and artifact identities, the resolved npm Ebb version, and three raw samples plus medians per platform and artifact. The [0.1.3 acceptance issue](https://github.com/velella-sh/offing/issues/1381) and [release tracker](https://github.com/velella-sh/offing/issues/1382) record the release-specific runs. The workflow's public baseline defaults to 0.1.3. No 0.1.2 image was published, so enable `public_image` only for 0.1.3 or later.

| Metric | Runner and cache conditions | Ceiling |
| --- | --- | ---: |
| npm, first JSON output after installation | Ubuntu, macOS and Windows; new fixture and npm cache per repetition | 3,000 ms median |
| npm, cold `npx`-equivalent first JSON output | Same runners; independent empty npm cache for `npm exec` each time | 30,000 ms median on Ubuntu and macOS; 90,000 ms on Windows |
| Standalone binary, first JSON output | Same runners; empty SEA extraction cache per repetition | 8,000 ms median |
| Linux container, first JSON output | Hosted Ubuntu; fresh container without network for each scan | 5,000 ms median |
| Packaged CLI scanning pinned Babel | Hosted Ubuntu; three scans per npm artifact with Offing's scan cache disabled | 5,000 ms and 768 MiB peak RSS per scan |

`npm pack` measures acquiring the main tarball; `npm install` measures extraction and dependency resolution, including any dependency downloads. Candidate tarball acquisition is local. For standalone binaries, the public download and the copy/permission step are distinct. Docker reports `pull` (transfer and layer unpack together) or local `load`, then container creation and first output separately. Each Docker sample removes its image after use; for a fully cold comparison start with a fresh engine without shared layers. For macOS or Windows with Docker Desktop in Linux-container mode, run the same probe locally and identify the engine architecture in the evidence. GitHub-hosted macOS and Windows jobs do not provision a Linux Docker engine.

The download and install samples include network variance. Compare the raw samples along with the median; do not compare local candidate acquisition times to public network download times as though they represented the same phase. Scan budgets reuse the fixture, synthetic monorepo and pinned Babel checks from `ci.yml` and apply on merge-queue runs and pushes to `main`. CI also forces both budget violations on the synthetic fixture and checks that both are reported with a failing exit status.

```bash
node benchmarks/cold-start.ts npm @velella/offing@0.1.3 npm-public.json
node benchmarks/cold-start.ts npm ./candidate.tgz npm-candidate.json
node benchmarks/cold-start.ts binary ./offing-binary binary-candidate.json
node benchmarks/cold-start.ts docker ghcr.io/velella-sh/offing:0.1.3 docker-public.json 5000
# Deliberately fail the gate after recording the samples.
node benchmarks/cold-start.ts npm @velella/offing@0.1.3 budget-failure.json 0.001
```

### 0.1.3 published results

[Run 51307302485](https://github.com/velella-sh/offing/actions/runs/51307302485), 2026-12-23, ref `ff6e9c3d56ffad49d2c6e9bed4d711b906f63fe2`, npm Ebb data 0.2.10. Medians of three samples of the published artifacts; the raw samples and the candidate reports are in the run's artifacts. Every median is under its ceiling.

| First output, median | Ubuntu x64 | macOS arm64 | Windows x64 |
| --- | ---: | ---: | ---: |
| npm, after installation | 658 ms | 411 ms | 933 ms |
| npm, cold `npx`-equivalent | 2,769 ms | 2,442 ms | 30,736 ms |
| Standalone binary | 867 ms | 1,017 ms | 4,841 ms |
| Linux container | 892 ms | not measured | not measured |

The packaged CLI scanned pinned Babel in at most 3,042 ms with 205 MiB peak RSS.

Comparable-tool observation: [Renovate #12736](https://github.com/renovatebot/renovate/issues/12736) reports a self-hosted performance regression and requests investigation (0 GitHub reactions when checked). This is one report, with no inference about wider demand.
