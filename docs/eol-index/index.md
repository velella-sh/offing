---
title: End-of-life index
description: Weekly Offing lifecycle scans of pinned public GitHub repositories.
layout: doc
permalink: /eol-index/
---

# End-of-life index

Offing scans the [pinned public corpus](https://github.com/velella-sh/offing/tree/main/benchmarks/public-repositories) weekly. The index counts the declared-dependency lifecycle findings in the latest complete corpus scan. It excludes transitive findings and describes the pinned commits rather than the repositories' current branches. A zero count means Offing reported no findings within that scope. The linked CI run records any differences from the corpus's reviewed expectations separately from these scan counts.

Each repository page links its commit, the Ebb data version, the source CI run, and a badge you can embed. Run artifacts are retained for 90 days.

To reproduce a snapshot, download `eol-index-evidence` from its linked run, check `corpus-result.json` against `reportSha256` in the snapshot, and rebuild from the report and `eol-index-pin.json`:

```sh
npm run build
node dist/tools/eol-index.js build corpus-result.json eol-index-pin.json docs
```
