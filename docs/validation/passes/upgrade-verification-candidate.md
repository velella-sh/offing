---
title: Upgrade verification candidate acceptance
description: Reproduce the packaged upgrade review and companion acceptance checks.
---

# Upgrade verification candidate acceptance

Build and pack the candidate from a clean checkout after `npm run check`.
Install the tarball in a fresh directory, or extract it next to independently
installed production dependencies. Run the same fixtures against the bundled
Action with its runtime assets present.

```sh
OFFING_CANDIDATE_CLI=/absolute/install/node_modules/@velella/offing/dist/src/cli.js \
OFFING_CANDIDATE_ACTION=/absolute/checkout/dist/action/index.js \
sh tests/fixtures/dependency-bot-companion/review-candidate.sh
```

Record the exact source SHA, npm tarball SHA-256, Ebb package and bundled data
version, result and CI run in the candidate pull request. The fixture
expectations are below.

| ID | Input | Expected |
| --- | --- | --- |
| O19-01 | Nine Action references in one scope | Separate 8/9 and 9/9 results; plain diff parity. |
| O19-02 | Moving destination, queue group, missing or conflicted result | Original 8/8 and result 8/9, group attribution, and explicit unknown reasons. |
| O19-03 | Lock-only change, indirect dependency, uncovered workflow | Match the public scan schema and record indirect commit change and uncovered path. |
| O19-04 | Introduced and remaining divergence with an explicit exception | Report the relevant divergence and exclude the declared exception. |
| O19-05 | Runtime workspace and deliberate matrix | Correlate a local literal upgrade, remaining reference and unknown; exclude the deliberate matrix. |
| O19-07 | Isolated verified patch and mixed target/file-wide evaluation | Report the resolved target, separate unrelated debt, and keep the original workflow bytes. |
| O19-08 | Readiness rules, queue on/off, path filters and fork-safe install | Report why the check may be unavailable and generate the same job context on both events. |
| O19-10 | Two grouped upgrades in a PR, a fork and a merge group | Show two groups and unchanged Protect decisions. The network trap sees zero requests. |

Record any deferral in the candidate acceptance issue with its rationale and
the maintainer who approved it. Use the same candidate SHA for all results.
