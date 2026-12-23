# Transitive overrides on npm, pnpm and Yarn samples

Candidate build of `offing fix . --lockfile --branch` for [#1454](https://github.com/velella-sh/offing/issues/1454), run on 2026-12-23. The published version has not been checked yet.

Each sample depends on `karma@5.2.3` only, with `socket.io@2.3.0` locked underneath it (rule `npm.package.socket.io.security-before-2.4.0`).

| Sample | Tool | Override written | Frozen install | `npm test` | `socket.io` finding after |
| --- | --- | --- | --- | --- | --- |
| npm | npm 10.9.8 | `overrides` | `npm ci` passed | loads 2.5.1 through karma | 0 |
| pnpm | pnpm 10.34.10 | `pnpm.overrides` | `pnpm install --frozen-lockfile` passed | loads 2.5.1 through karma | 0 |
| Yarn Classic | yarn 1.22.22 | `resolutions` | `yarn install --frozen-lockfile` passed | loads 2.5.1 through karma | 0 |

The other transitive findings in these samples (`glob`, `inflight`, `rimraf`, and on npm `date-format` and `streamroller`) were left unchanged, each with the parents and ranges that block it, for example `karma@5.2.3 requires glob@^7.1.6`.
