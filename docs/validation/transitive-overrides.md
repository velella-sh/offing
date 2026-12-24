# Transitive overrides on npm, pnpm and Yarn samples

Candidate build of `offing fix . --lockfile --branch` for [#1454](https://github.com/velella-sh/offing/issues/1454), run on 2026-12-23. The published version was checked on 2026-12-24; see below.

Each sample depends on `karma@5.2.3` only, with `socket.io@2.3.0` locked underneath it (rule `npm.package.socket.io.security-before-2.4.0`).

| Sample | Tool | Override written | Frozen install | `npm test` | `socket.io` finding after |
| --- | --- | --- | --- | --- | --- |
| npm | npm 10.9.8 | `overrides` | `npm ci` passed | loads 2.5.1 through karma | 0 |
| pnpm | pnpm 10.34.10 | `pnpm.overrides` | `pnpm install --frozen-lockfile` passed | loads 2.5.1 through karma | 0 |
| Yarn Classic | yarn 1.22.22 | `resolutions` | `yarn install --frozen-lockfile` passed | loads 2.5.1 through karma | 0 |

The other transitive findings in these samples (`glob`, `inflight`, `rimraf`, and on npm `date-format` and `streamroller`) were left unchanged, each with the parents and ranges that block it, for example `karma@5.2.3 requires glob@^7.1.6`.

## Published 0.1.4

`@velella/offing@0.1.4` from npm, run on 2026-12-24 with npm 10.9.8, pnpm 10.34.10 and Yarn 1.22.22. On all three samples `offing fix . --lockfile --branch` wrote the same override as the candidate (`socket.io` 2.5.1), the frozen install passed, `npm test` (or `pnpm test`, `yarn test`) loaded 2.5.1 through karma, and the `socket.io` finding was gone.
