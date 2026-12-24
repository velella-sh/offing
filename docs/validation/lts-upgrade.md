# One LTS upgrade across a multi-file repository

Published `@velella/offing@0.1.4`, run on 2026-12-24, for [#1444](https://github.com/velella-sh/offing/issues/1444).

The sample stated Node.js 18, 20 and 22 in `.nvmrc`, `.node-version`, `package.json` (`engines` and `devEngines`), a Dockerfile (`ARG` and two `FROM` lines) and a workflow matrix. `offing fix . --runtime node --branch` committed all 5 files on one branch and moved every version to 24. On that branch `offing drift . --check` exited 0 with the single release 24.

Limits:

- The run stopped at the local branch. It did not open a pull request on GitHub (`--pr`).
- One finding remains that is not a runtime pin: the sample workflow uses `actions/setup-node@v4`, whose own runtime is unsupported. `fix --actions` covers it, not `fix --runtime`.
- The re-scan also lists `nodejs.runtime.eol-24` as new. These are LOW notices for the scheduled end of Node.js 24 on 2028-04-30.
