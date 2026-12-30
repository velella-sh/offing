---
title: Required check readiness
description: Inspect workflow checks and merge queue coverage before requiring them.
---

# Required check readiness

Run `offing doctor . --ci` to inspect workflow check names, triggers, path or
branch filters, job conditions and explicit write permissions. To correlate the
workflow evidence with facts from your repository rules, supply a local JSON
file and its branch.

```sh
offing doctor . --ci --ci-branch main --ci-rules rules.json
```

```json
{"source":"ruleset export","branch":"main","checks":["lifecycle"],"queue":true}
```

Use `null` when the queue state is unknown, or `{"status":"access-denied"}`
when the rules could not be read. Without applicable ruleset facts, the
report derives workflow facts locally and reports the requirements as
unknown. Doctor's readiness report is advisory.

For a new standalone workflow used with a merge queue, run
`offing init . --ci protect --merge-queue --dry-run` and review the edit.
The workflow uses one stable job on both `pull_request` and `merge_group`,
with read-only contents access and no path filters, so docs-only and fork
pull requests can report the same context.
