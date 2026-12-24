# Default findings and omissions

Published `@velella/offing@0.1.4`, run on 2026-12-24 with bundled data 0.2.10, for [#1459](https://github.com/velella-sh/offing/issues/1459). The exposure conformance script passed against the installed CLI (`check.mjs --cli`). States come from `offing scan --format vex`.

| Sample | All findings | Listed by default | `exploitable` | `in_triage` | `not_affected` (omitted) |
| --- | --- | --- | --- | --- | --- |
| [`examples/demo`](../../examples/demo) | 5 | 5 | 1 | 4 | 0 |
| [`examples/gallery`](../../examples/gallery/README.md) | 65 | 65 | 0 | 65 | 0 |
| [`examples/drift/nodejs`](../../examples/drift/nodejs) | 5 | 5 | 0 | 5 | 0 |
| mixed usage | 2 | 1 | 1 | 0 | 1 |

The mixed sample declares `request@2.88.2` and `jade@1.11.0`, and its source imports and calls only `request`. The default report listed `request` with both usage lines and printed `1 finding omitted: no source usage found (code_not_reachable). Use --show-all to list them.` `--show-all` listed both. No finding with usage was omitted.

The candidate build was not measured again here.
