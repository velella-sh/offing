# README and CI time on 0.1.4

Checked on 2026-12-24 for [#1469](https://github.com/velella-sh/offing/issues/1469).

- Every README GIF is a recording made with the published `@velella/offing@0.1.4`. `tests/demo-tapes.test.ts` ties each one to an existing file and to the release manifest.
- **Not met:** the pull request p50 of `ci.yml` was 6m 53s (p90 9m 4s) over the last 50 completed runs (32 of them pull requests), above the five-minute target. Measured with `tools/ci-duration.ts`; tracked in [#1220](https://github.com/velella-sh/offing/issues/1220). The maintainer accepted this time for the release and closed #1469 with the target unmet.
