---
title: "Install the CI gate in stages"
description: "Preview, apply, change and remove a managed Offing check in GitHub Actions."
---

# Install the CI gate in stages

`offing init --ci <level>` writes a GitHub Actions check for pull requests. Start with Observe. Preview every change with `--dry-run`, then repeat it with `--yes`.

```sh
offing init --ci observe --dry-run
offing init --ci observe --yes
offing init --ci remove --dry-run
```

## Levels

| Case | Observe | Protect | Enforce |
| --- | --- | --- | --- |
| Scope | Pull request diff | Pull request diff | Checkout, or the configured `path` and `paths` |
| Old finding only | Not reported, job passes | Job passes | Fails at high severity or above |
| New finding at high or above | Reported, job passes | Job fails | Job fails |
| New finding below high | Reported, job passes | Reported, job passes | Reported, job passes |
| Baseline entry with a valid `expires` | Not used | Not used | Suppressed |
| Baseline entry past `expires` | Not used | Not used | Returns and can fail the job |
| Tool error, such as a missing base commit | Job fails with an error, not a policy gate failure | Same | Same |

Explicit policy rules and `action` gates in `.offing.json` are your own settings and apply at every level, including Observe. The installed Action is pinned to v0.1.7.

## Where the check goes

Without `--job`, Offing writes a standalone `.github/workflows/offing.yml` with `contents: read`, no secrets, comments or SARIF upload. To add one step to a job you already have, name it:

```sh
offing init --ci observe --job .github/workflows/ci.yml#test --dry-run
```

The job keeps its name, checkout path and filters. It must run on `pull_request`, declare read-only permissions, and check out the event commit once. Observe and Protect also need `fetch-depth: 0`. Offing explains why a job does not qualify and leaves it unchanged.

Offing marks what it wrote with a checksum. Applying the same level again changes nothing. A new level replaces the managed part, and `remove` restores the bytes around it exactly. An edited workflow or step is reported as a conflict and nothing is written.

An existing direct or shared Offing installation, or a reusable workflow Offing cannot read, is left for you to review.

## Options and the planner

`init` owns `--ci`, `--job`, `--dry-run` and `--yes`. `--ci` cannot be combined with other setup options, including `--agent-memory`. `--dry-run` wins over `--yes`. [Adoption proposals](CI_ADOPTION_KIT.md) and [organization rollout](ORG_ROLLOUT.md) reuse the same planner, `planInstallation` in `src/ci-adoption/`.

## Verification record

`tests/ci-adoption-06b.test.ts` and `tests/ci-adoption-06e.test.ts` cover these rules offline, including a fork pull request event. A local diff scan of a two-package fixture took 837 ms on the first run and 882 ms and 971 ms on repeats (Offing 0.1.7, Ebb 0.3.3, Node 22.23.1, macOS arm64, Apple M5). The Action does not keep a cache between these runs. No hosted GitHub run of the generated workflow has been recorded.
