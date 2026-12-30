---
title: Changelog
description: Every Offing release, with a stable link per version.
---

Every release is listed below, newest first. Each heading has a stable anchor, so a link such as [`CHANGELOG.html#v0.1.0`](#v0.1.0) keeps working after later releases. The repository's [CHANGELOG.md](https://github.com/velella-sh/offing/blob/main/CHANGELOG.md) is the source of truth; the [GitHub releases](https://github.com/velella-sh/offing/releases) carry the published notes.

<a id="unreleased"></a>

## Unreleased {#unreleased}

<a id="v0.1.9"></a>

## 0.1.9 - 2026-12-30 {#v0.1.9}

- Add `offing scan --actions-lock` to list offline GitHub Actions lockfile coverage and lockfile-only changes. (#2060)
- Add opt-in `offing scan --ci --ci-incremental`, which scans only what a change reaches in the Actions graph and falls back to a full evaluation otherwise. (#2060)
- Download only the signed daily delta in `offing data update` when the cached data is its base.
- Take every detector's end-of-life verdict from Ebb, and report a deprecated npm package declared as a prerelease range such as `^7.0.0-alpha.1`.
- Update Ebb to 0.3.4: `actions/checkout`, `setup-node` and other action findings now name the Node.js runtime of the exact major you use.
- Report end-of-life Godot and Unity versions in `project.godot` and `ProjectVersion.txt`.
- Report incompatible versions a repository states in `scan`: JavaScript, Python, database driver, build tool and Bioconductor pairs, Kubernetes version skew, and CUDA, driver and framework pairs. They are informational and do not change the exit code.
- Report end-of-life Haskell (GHC), Julia, Lua, and Perl versions in `stack.yaml`, `*.cabal`, `Project.toml`, `Manifest.toml`, `*.rockspec`, and `cpanfile`.
- Report operating system packages whose support differs from their distribution, with their own date: RHEL Application Streams, Alpine `main` and `community`, and Debian and Ubuntu exceptions, from Ebb's distribution claims.
- Declare purchased or extended support, such as Ubuntu Pro or Debian ELTS, under `support` in `.offing.json`. A result that relies on it names it in text, JSON and HTML.
- Add opt-in upgrade review to `offing diff --upgrades` for GitHub Actions and scoped Node and Python runtime references, with lockfile and merge-result evidence.
- Verify selected `offing fix` targets in an isolated copy, inspect required-check readiness and merge-queue setup, and show read-only dependency upgrade evidence in the GitHub Actions Job Summary.
- Report weakened upgrade validation and lost runtime support coverage in opt-in diffs and GitHub Actions summaries.
- Report ended WordPress core and `Tested up to` versions, ended `Requires PHP` minimums in WordPress plugins, and end-of-life Magento core.

<a id="v0.1.8"></a>

## 0.1.8 - 2026-12-30 {#v0.1.8}

- Add a read-only audit of repository agent instructions with source locations, Ebb evidence, and shareable JSON or Markdown.
- Add opt-in local agent memory: `offing init --agent-memory` records repeated hook rejections per project, `init --agents --dry-run` previews suggestions, and `init --clear-agent-memory` deletes them.
- Add `offing usage --session <id>` to report one agent session from opt-in local memory as JSON, Markdown, or SVG.
- Check multi-block Markdown answers with `offing check-snippet --markdown`, with original source lines, lifecycle evidence and per-block coverage in Markdown or JSON.
- Report Manifest V2 and replaced or deprecated keys in a browser extension's `manifest.json`.
- Add the Offing check to an existing job with `offing init --ci <level> --job <workflow>#<job>`, and use the baseline inside the scanned `path` for Enforce.
- Rerun `offing setup --proposal` into the same directory: earlier proposal files are removed, absent replay evidence is reported with a typed reason, and the proposal JSON files have a published schema.
- Skip CI files vendored under `bower_components`, which the repository's CI never runs.
- Add `offing diff --replay --last 100` to measure historical CI policy impact, and let `offing diff` review a patch from a file or stdin against a Git commit.
- Translate the text output and errors of `init`, `setup`, `doctor`, `watch`, `plan`, `fleet`, `receipt` and `fix` into the five CLI languages.
- Report end-of-life Drupal core requirements in `composer.json`, `*.info.yml`, and `*.info`.
- Refresh bundled lifecycle rules and evidence with Ebb 0.3.3.
- Report end-of-life Godot versions in `project.godot`.
- Treat a finding in a locally called workflow or action as declared, not pulled in: `offing fix` replaces archived actions there too.
- Report end-of-life Lua and Perl requirements in `*.rockspec` and `cpanfile`.
- Report end-of-life nixpkgs channels in `flake.lock` and Bazel versions in `.bazelversion` and `MODULE.bazel`.
- Report an end-of-life Node.js pinned in `.nvmrc` or `.node-version` in a repository that has no `package.json`, including `nvm use` examples in the instruction audit.
- Stage GitHub CI adoption with pinned Fleet plans, reviewable single-repository proposals, managed installation modes, and journaled local rollout and rollback.
- Replace `paperclip` with `kt-paperclip` in a `Gemfile` without a lockfile in `offing fix`, the RubyGems successor Ebb names. (#1994)
- `offing diff --patch` and `--stdin` no longer report a finding as new and resolved when its file is only renamed.
- Report confirmed fixes and closed sessions in `offing usage --session` from the built-in hooks; run `offing init --hooks` again to install the session-end hook.
- `check-snippet` reports a removed API once, not also as deprecated.
- Add an opt-in portable CI policy gate for explicit Git commit pairs, GitHub Actions events, and the GitLab CI Component.
- Fix the CI gate on Windows when GNU tar is first on `PATH`: a base commit now unpacks.

<a id="v0.1.7"></a>

## 0.1.7 - 2026-12-28 {#v0.1.7}

- **Breaking:** The Action has 19 inputs instead of 55. Settings moved to the `action` key of `.offing.json`; `kube-version`, `auto-merge` and `policy` use the existing `kubeVersion`, `autoMerge` and `policy`/`extends` keys; `image-pull`, `sarif`, `upload-report`, `report-name`, `why-red-log`, `attribution` and the four `autopilot-*` caps are removed. (#1873)
- Let a workflow run the Action more than once with `upload-badge` on: the later badge replaces the earlier artifact instead of failing the step.
- Shrink the archive a `uses: velella-sh/offing` step downloads by leaving out benchmarks, docs, tests and validation data.
- Warn about removed or changed action inputs: `offing fix --check-inputs`, `fix --pr` and `fix-pr` compare `action.yml` of both versions and keep a step on its version when an input it uses is gone. (#1867)
- Add `offing scan --action-tree`: judge the actions that actions use, and their Node.js runtimes, and show which workflow action brings each one in; it reads `action.yml` from the GitHub API, so it is off by default. (#1904)
- Archived actions are reported with the successor Ebb names, on any ref including branches. `offing fix --check-inputs` and the fix pull request replace one with that successor when every input and output the step uses exists in it, and otherwise say why not. A replacement is never merged automatically.
- Judge literal GitLab CI and CircleCI `docker.image` images, including `cimg` Node.js, Python, Ruby, and PHP images, by the lifecycle of the software inside them.
- `offing scan` now judges images in Jenkins, Bitbucket Pipelines, Travis CI, Buildkite, Woodpecker, Drone and Cloud Build files, and Travis CI runtime versions ([#1834](https://github.com/velella-sh/offing/issues/1834)).
- `offing scan` lists every GitHub Actions job as broken, dated, or undated with its earliest cause and source, and draws them on a timeline in text and HTML output; JSON gains an optional `jobs` array ([decision 0130](decisions/0130-scan-ci-jobs.md)).
- Follow local reusable workflows and local composite actions (`./` and `$/`) in scans, judge the steps inside them, and show the chain from the calling workflow to each finding. (#1839, #1840)
- Expand `strategy.matrix` (`include`, `exclude`) and constant `env` variables in GitHub Actions workflows, name the matrix combination in each finding, and report what cannot be resolved as unclassified. (#1824, #1825)
- Report end-of-life versions that workflow `run` scripts install or run (`nvm`, `fnm`, `volta`, `pyenv`, `rbenv`, `rvm`, NodeSource, `docker run`) and `uses: docker://` images. (#1826)
- Let `offing fix --actions` rewrite `runs-on` labels, including matrix, `include` and `exclude` values, when the Ebb runner rule names a replacement, and judge runner labels that come from a matrix. (#1861)
- Report GitHub-hosted runner labels in `runs-on` that GitHub has removed or will remove, in string, list, and group form. (#1820)
- Let `offing fix --actions` upgrade SHA-pinned actions: the SHA and its version comment change together, using a recorded release SHA with a link to check it. (#1865, #1866)
- `offing scan owner/repo` scans a public GitHub repository without an install step or a token; it needs `git`, fetches only the files the detectors read, and leaves nothing behind ([decision 0131](decisions/0131-scan-remote-repository.md)).
- Add the `selfHostedLabels` key to `.offing.json`: a `runs-on` job that asks for one of these labels, or for `self-hosted`, gets no GitHub runner finding and no unclassified entry. (#1845)
- Say whether a failed CI run shows an end of life with `offing scan --why-red <log>`; anything without a removal message is "unknown". (#1858)
- The Action keeps the suggested baseline in the job summary when a read-only token or a blocked network stops the pull request comment, says when it skips the commit status of a fork, and CI now runs it with a read-only token and no outbound network. (#1877, #1878)

<a id="v0.1.6"></a>

## 0.1.6 - 2026-12-28 {#v0.1.6}

- Support the GitHub Action on Windows and macOS runners; CI runs its conformance check on both. (#1691)
- Report end-of-life Bun versions pinned in the top-level `packageManager` field of `package.json`.
- **Changed default:** with `mode` unset, the GitHub Action now reports only the findings a pull request adds (`diff`) instead of the whole checkout, and fetches the base and head commits itself on a shallow checkout. Set `mode: scan` for the old behavior; `sbom`, `image`, `paths`, `baseline` and `release-gate-days` keep `scan` on their own. (#1684)
- Report end-of-life runtimes pinned in `setup-go`, `setup-java`, `setup-ruby`, `setup-php`, `setup-beam`, `setup-bun` and `setup-deno` workflow steps. (#1679)
- Translate the six `offing --help` comments that stayed English in every language (`codemod test`, `init --hooks-for`, `--list` and `--remove`, `proof verify`).
- Upgrade to Ebb 0.3.1 and import only its official entry points; bundled lifecycle data and successor targets change with it. (#1651)
- Show only `scan`, `fix` and `guard` in `offing --help`; `offing --help --all` prints every command.
- Raise Python notebook kernel metadata and Helm `PodDisruptionBudget` API versions in `offing fix`, and group uncovered findings by cause in the codemod coverage report.
- Move a Dockerfile, Compose or job image past a release line with an announced end of life, so `offing fix` writes `node:24` instead of `node:22` and the fix can earn a `passed` verdict. (#1507)
- The GitLab mirror of a release is now pushed after the package is on npm, so the CI/CD Catalog release no longer times out, and the docs no longer say the component is already listed. (#1696)
- Report end-of-life Elixir, Deno and Bun base images, including Elixir OTP and Deno/Bun image variants.
- Link each npm download count on a fix pull request to the measured period, not to the moving "last-week" address, so the number can be reproduced.
- Link each forecast `No data` entry to Ebb's new-product form, prefilled with the component and PURL. (#1706)
- **Breaking:** `offing check`, `offing lookup`, `offing recommend`, `offing rules lint`, and the `check_dependency` and `recommend_version` MCP tools are removed: end-of-life answers come from [Ebb](https://velella.sh/ebb/) (`npx @velella/ebb check`, `npx @velella/ebb versions`). `offing new-rule` is renamed to `offing new-fixtures`, the dependency hooks now ask `offing guard --protocol`, and rule requests go to Ebb (#1661, #1662, #1663, #1664, #1665).
- Name each forecast window of the organization dashboard chart by both ends (`3 to 6 months`): the windows do not overlap, so `Within 12 months` showed only months 6 to 12.
- Show the deadline, target version and upgrade path of an ending Node.js or Python line in `offing plan`, with their sources. (#1658)
- Remove the `countdown`, `glance`, `status-card`, `wrapped` and `timelapse` commands; use `forecast` and `scan`.
- Refuse a mistyped or unknown option with a usage error (exit 2) in `scan`, `baseline`, `explain`, `context`, `report-issue`, `forecast`, `receipt`, `rollup`, `diff`, `doctor`, `data`, `capabilities`, `renovate-preset` and `dependabot-config`, instead of ignoring it and reporting different results than you asked for.
- Grant `issues: write` in the `offing-upgrade.yml` workflow template, so a `/offing upgrade` comment on an issue gets its reply instead of a 403 warning. (#1463)

<a id="v0.1.5"></a>

## 0.1.5 - 2026-12-24 {#v0.1.5}

- The Action can turn on GitHub auto-merge for a verified fix pull request: list the allowed fixers in the `auto-merge` input or `autoMerge` in `.offing.json`. It is off by default and is turned on only inside `pullRequests.window`. A fix or upgrade update now turns off auto-merge that was already on before pushing new content.
- Report deprecated Helm charts in `Chart.yaml` dependencies, helmfile releases, and Argo CD applications.
- `offing fix` moves a deprecated `Chart.yaml` dependency to the successor chart and version that Ebb data names, and refuses it otherwise.
- Limit pull requests with `pullRequests` in `.offing.json`: a time `window`, a `maxOpen` cap and `groupBy: "ecosystem"` for one pull request per ecosystem. The fix pull request, Autopilot and `offing upgrade --pr` respect them.
- Add the `cooldown` key to `.offing.json`: `fix`, `upgrade` and Autopilot select a release only when Ebb dates it at least that many days back, and say why. A target with no Ebb release date is not selected (#1523).
- Fix pull requests now show merge-confidence signals: the age and downloads of each npm or PyPI target version, and the success rate of each migration in public receipts, each with its source or "not enough data".
- The `serverless` detector now also reads runtimes in AWS CDK and Pulumi code (TypeScript, JavaScript, Python), `serverless.ts`, and App Engine `app.yaml`, without executing anything; a computed runtime is reported as unknown.
- Judge Kubernetes APIs against the target cluster: `--kube-version`, the Action `kube-version` input and `kubeVersion` in `.offing.json` limit `scan` and `fix` to the APIs removed by that release. A `Chart.yaml` with a bounded `kubeVersion` now does the same for its own files.
- Replace renamed Maven, Gradle, NuGet and Go dependencies in `offing fix` when the successor builds without code changes, such as `mysql-connector-java`, `Polly-Signed` and `streadway/amqp`. (#1541)
- Add `offing drift --inventory` and the `production_drift` MCP tool, which compare the version the code states with the version running on Lambda, EKS and Kubernetes, with a sample weekly workflow. (#1555)
- Estimate the hours to clear each finding, as a low, likely and high range with reasons, in `scan`, `plan`, JSON, SARIF and MCP. (#1561)
- Scan Jupyter, Colab and Kaggle notebooks: `%pip`, `!pip` and `%conda` installs, imports, and the kernel's Python version, with the cell and line of each finding. Cells are never executed (#1573).
- Read PEP 723 script metadata and `npm:` imports in Deno and Bun scripts, and fix the version inside the same block. `jsr:` imports are listed as unclassified. (#1578)
- Add `offing fix` codemods for the `javax` to `jakarta` move on Spring Boot 3 and for PHP 8 removals. (#1583)
- Read Nx, Turborepo, Cargo and Go workspaces, show how many packages each finding reaches, group reports by package, and add `scan --package <name>`. (#1588)
- `offing scan`, `explain`, `check`, `--help` and first-run output are available in Chinese, Japanese, Spanish, Portuguese and Persian: pass `--lang <zh|ja|es|pt|fa>` or set `LANG`. Untranslated messages stay English; JSON, SARIF, other `--format` outputs and exit codes do not change.
- Run the agent staleness leaderboard monthly under a budget cap, recheck every number with a second program, and link each result row to its CI run and commit. (#1567)
- Add a Dev Container feature, `ghcr.io/velella-sh/offing/offing`, that installs the CLI and can run `offing scan` when the container is created.
- Run the GitHub Action in Forgejo Actions and Gitea Actions: it posts the pull request comment and an `offing` commit status with that server's API, and sends the token only to that server.
- The container detector checks system packages: `apt-get install`, `apk add` and `yum install` lines in Dockerfiles, and the dpkg, apk and SQLite RPM databases of an image filesystem. Findings come from Ebb's distribution rules and name the exact line; a package without data is listed as `no-data`, never as safe ([#1508](https://github.com/velella-sh/offing/issues/1508)).
- Return `verifyResult` from the `verify_migration` MCP tool again when a finding is still reported, instead of dropping it at the answer size limit.

<a id="v0.1.4"></a>

## 0.1.4 - 2026-12-24 {#v0.1.4}

- Rescue workflows broken by the Node 20 removal: `offing fix --actions --pr`, `offing fleet <organization> --actions --pr` and the Action `actions-rescue` input open one pull request per repository, and end-of-life `container:` and `services:` images in workflow jobs are now reported and fixed. (#1419)
- Record why an Autopilot wave did not turn green in a tracking issue, and accept an Autopilot proof file in `offing verify`. Add `issues: write` to an installed Autopilot workflow to get the issue.
- List only findings that matter by default: `offing scan` text, Markdown, and compact output and the Action summary, comment, and annotations rank by use in code and deadline and leave out packages with no source usage; `--show-all` or `show-all: true` lists everything, gates and reports are unchanged, and `--format vex` exports the ranking. (#1455)
- Make the agent edit hook start faster by building it into one file and loading the hook installer only during setup.
- Return a suggested version and a runnable replacement command from the guard, `check_snippet` and the Claude Code, Codex and Cursor hooks. (#1435)
- Keep the image variant when `offing fix` upgrades a base image in Dockerfiles, Compose files and Kubernetes manifests, moving to the next codename with a warning when needed. (#1445)
- Add `offing org-dashboard` and a GitHub Pages workflow template that publish end-of-life deadlines, the forecast and progress for every repository of an organization, and record the Ebb data version in `offing fleet --json --forecast-input`.
- Refuse a product name longer than 200 characters at once instead of spending seconds searching for a near match, so `lookup` and the `recommend_version` MCP tool answer quickly on oversized input.
- Move every Node.js, Python or Go version pin to one LTS or supported line with `offing fix --runtime <name>` or the Action input `fix-runtime`, and read `devEngines` and Dockerfile `ARG` pins in `offing drift`.
- Override a transitive end-of-life npm package with `offing fix --lockfile` through npm `overrides`, Yarn `resolutions` or `pnpm.overrides` with a refreshed lockfile, or report the parent range that blocks it. (#1450)
- `offing upgrade` of an image moves a codename or Alpine variant that the new release does not publish, such as `python:3.13-slim-buster`, instead of writing a tag that does not exist. (#1445)
- Add `offing upgrade <name> <version> [--pr]` and the Action's opt-in `/offing upgrade` comment command, which move a runtime, image or direct npm package to a version and open a ready pull request. (#1461, #1462)
- Point the Autopilot, fix pull request, actions rescue and upgrade workflow templates at the published `velella-sh/offing@v0` tag instead of a `v1` tag that does not exist. (#957)
- Update parse5 to 8.1.1 for GHSA-wp8c-jm64-5g84. (#1418)

<a id="v0.1.3"></a>

## 0.1.3 - 2026-12-22 {#v0.1.3}

- Starting with 0.1.3, the signed Action `v0` tag follows stable 0.x releases. The Action now uses the CLI and Docker scan exit status classes (`0`–`5`) and reports findings without blocking unless a gate is configured. Set `fail-on-severity: high` explicitly to retain the old default.
- Ship pinned templates and guides for GitHub Actions, GitLab CI/CD, Bitbucket Pipelines, Azure Pipelines, and Jenkins with lifecycle gates, image scanning, `offing init` detection, monthly acceptance evidence, and integration detection patterns.
- Fix the container image build by dropping the `COPY web` step, since the standalone `web/` directory was removed when the forecast moved to a Mizzen tool island (`#1289`); the 0.1.2 image failed with `"/web": not found`.
- Refresh bundled lifecycle rules and evidence with Ebb 0.2.10.
- Update bundled Ebb lifecycle evidence and keep runtime recommendations within released, supported lines. (#1383)
- Read SBOMs and installed lifecycle declarations through Ebb, support SPDX 3.0 JSON-LD scans, and write Ebb SBOM predictions.
- Resolve runtime release lines, recommendations, upgrade targets and GitHub Actions runtime retirements with Ebb.
- Resolve Node.js LTS codenames and match Python version specifiers using Ebb.
- Use Ebb directly for lifecycle data and rule pages, keep the lookup, recommend, check and MCP data tools as deprecated compatibility wrappers, and show the bundled Ebb data version with its link.
- Scan local, registry, and saved Linux container images for Ebb lifecycle findings in the CLI, Docker image, and GitHub Action.
- Add opt-in `--fail-on-eol` and `--fail-within` scan gates and matching Action inputs, with migration guides for xeol and the Ebb Action.
- Run the npm publish job in a GitHub `npm` environment so each release appears under the repository's Deployments; the npm Trusted Publisher must name the `npm` environment before the next release.
- Publish a weekly end-of-life index with pinned repository snapshots, CI evidence, and Offing badges.
- Add lifecycle severity, scan categories, and accepted baseline and policy suppressions to the versioned Offing SARIF profile.

<a id="v0.1.2"></a>

## 0.1.2 - 2026-12-13 {#v0.1.2}

- Stabilize the Claude Code, Codex, and Cursor edit hooks with host detection, installation reports, safe removal, and a warning when lifecycle data is unavailable.
- Catch deprecated and removed APIs in snippets and block supported agent writes before they reach disk.
- Serve the browser forecast through a Mizzen and Lateen `tool-island` page at `/forecast/app/`, removing the standalone `web/forecast/` HTML, CSS, and build pipeline (`#363`, `#729`, `#771`, `#803`, `#832`).
- Verify recorded Autopilot migrations against their original wave, show live progress, and resume exhausted recordings without resetting the run budget.
- Preview an Autopilot migration wave, candidate commands and a prompt, or prepare and undo an isolated Git worktree with a versioned phase record. (#366)
- Add the migration proof v1 format, redacted artifact preparation, and `offing proof verify` for offline Git and log checks.
- Add `offing fleet` for pinned, bounded GitHub organization and GitLab group scans with resumable caching and rollup reports.
- Plan pinned migration campaigns from a Fleet recording and read saved campaign state through CLI and MCP.
- Run approved local campaign replays in bounded batches and retain resumable per-repository verification evidence.
- Upgrade blocker graphs show the first supporting dependency release when it is available in the installed Ebb compatibility data.
- Add offline runtime upgrade simulations to forecast and MCP with pinned fleet readiness evidence.
- Add `offing attest` to bind artifact SHA-256 digests to lifecycle evidence and re-evaluate attested deadlines offline.
- Add lifecycle release and rollback decisions for repositories, SBOMs, and verified attestations, with an optional release gate for GitHub Actions.
- Explain when the first forecast has no offline Autopilot fixes and omit an empty preview command.
- Add a launch readiness report with evidence links, open-issue counts, adoption snapshots, and optional checks against a deployed Pages build.
- Package import codemods use Ebb’s reviewed successor data and edit only the observed module specifiers.
- Check Go, Java, and C# source snippets for the lifecycle usage rules in the selected Ebb registry.
- Export the Fleet v1 schema from the npm package, build the organization scanner from the exact reusable workflow commit, and retain the reusable organization workflow's reports and opt-in owner digests for 14 days.
- Publish reproducible Offing accuracy by ecosystem and detector maturity, with a separate held-out comparison and per-ecosystem trends.
- The GitHub Action's diff report now finds deprecated APIs on changed JavaScript, TypeScript and Python lines, locates newly added npm dependencies at their declarations, and records the evidence used to attribute a PR to a coding agent.
- Include deterministic fix suggestions and migration packets in agent PR reviews, and leave findings already posted inline out of the PR countdown comment.
- Add optional verified bot attribution and inline lifecycle reviews to GitHub Action diff mode.
- Add an opt-in Claude Code migration driver to the GitHub Action with scoped edits, approved Docker tests and a single workflow-selected credential.
- Publish pull request lifecycle forecasts in the GitHub Actions job summary, Offing comment, and calendar artifact.
- Define the GitHub Action v1 contract, report UTC days to the next deadline, and make JSON artifact uploads opt-in.
- Add a versioned local Agent Driver contract, deterministic replay, and opt-in Claude Code, Codex, Gemini CLI and Aider drivers with an independent conformance check.
- Added Agent Guard v1, a shared lifecycle decision for CLI, MCP, and agent hooks, with standalone conformance checks.
- Replay and rescore captured agent experiments with a pinned private task holdout.
- Add `offing migrate` to run a local agent against a scoped migration packet and record the result on a reviewable Git branch.
- Add a least-privilege GitHub Actions template for informational lifecycle reviews of same-repository agent pull requests.
- Reconcile bot-owned agent review comments on reruns and support informational fork reviews through separate read-only and write jobs.
- Recalculate Autopilot evaluation rates and medians offline from an explicitly synthetic fixture with verified failure links.
- Prepare recorded Autopilot edits in an isolated checkout with exact path, budget and secret guards, and record the reason a replay stops.
- Validate the optional Autopilot settings for budgets, path scope, test commands, driver selection and secret environment names in .offing.json.
- Show signed Ebb runtime estimates with confidence and date ranges in the browser forecast, including public repository links.
- Define browser forecast records v1 for dated findings, coverage notices and calendar downloads.
- Bundle the pinned command-launch dependencies to reduce cold-install registry fetches.
- Queue campaign board Pages builds from reviewed state artifacts so pending runs can retain their own snapshots.
- Add `offing campaign-board` to export campaign progress, estimates and a README badge for Mizzen and Lateen.
- Publish verified campaign branches and proof bundles to approved GitHub and GitLab repositories, reconcile saved requests, refresh host evidence, and track progress in a private GitHub operations issue.
- Allow campaign branch creation on Windows while keeping Git configuration, hooks, and credentials isolated.
- Expand offline fix previews for runtime pins, GitHub Actions, Python packaging, and Kubernetes APIs with fixture-tested patches and explicit refusal reasons.
- Fix Codemod Kit fixture checks on Git for Windows by using an empty temporary Git configuration.
- Add a fixture-driven codemod kit, a built-in scaffolding command, and `offing codemod test` for testing an external declaration.
- Validate Offing config with `offing config validate`, `offing doctor`, and the `offing-config` pre-commit hook. Diagnostics include source locations and fixes, with a versioned JSON result for CI.
- Show the same configured test commands in doctor and Autopilot previews, and use a lockfile-preserving install flag for Yarn Classic.
- Ship the manual Autopilot and opt-in scheduled Campaign workflow templates with the npm package. (#957, #1015)
- Default explicitly requested replay and test execution to pinned Docker and verify the guard and proof paths with packaged fixtures.
- Build the container image without the removed `registry` and `data` directories, so the release publishes it.
- Add offline container image lineage to the CLI, MCP, and container scan evidence, with opt-in public digest lookups and cross-repository fleet links.
- Fix Docker builds by including the forecast web sources required by the TypeScript build.
- Refresh lifecycle data with Ebb 0.2.2 and preserve managed Kubernetes findings in Terraform scans.
- Resolve Debian and Ubuntu release codenames with Ebb's packaged table in Docker tags and root filesystems.
- Show Ebb end-of-life estimates and their confidence ranges in matching Forecast horizons.
- Show the implied base operating system for reviewed official container images in lineage reports, with exact-tag and digest evidence from Ebb.
- Use Ebb for package lifecycle checks and SBOM enrichment, including release-line deadlines when available.
- Use the Ebb Lifecycle Format in `offing sbom enrich`, including for historical data pins, and preserve advisory predictions already in the input.
- Continue to verify and use older signed lifecycle data bundles after upgrading to Ebb 0.2.1. (#1232)
- Extend Gradle and Android parsing (`libs.versions.toml` `[plugins]` and multi-line tables, `libs.*` catalog resolution, `compileSdk(34)` and legacy `*Version` forms, `gradle-wrapper.properties` and AGP `no-data` reporting, and `mise.toml` Java pins).
- Keep the first forecast read-only and show how to add agent guard instructions.
- First run now reports confirmed offline Autopilot codemods in the first wave and gives the exact read-only preview command.
- Reproduce deterministic fix measurements from pinned repositories with `npm run fix-evals`.
- Include JUnit failures and standalone test-run records with hash-verifiable logs in isolated fix evaluations.
- Include verification receipts and artifacts in scheduled fix pull requests, preserve branches with contributor commits, and expose optional labels and PR outputs.
- Add organization lifecycle forecasts by owner and repository, with portable pinned evidence, shareable SVG cards, owner calendars and Markdown digests.
- Scan exact public GitHub revisions across owners with a pinned `fleet --repos` file.
- Apply organization and team lifecycle policy with an offline commit pin and explain where each rule value came from.
- Add `buckets` to the forecast JSON and to `forecast_repository`: the events grouped by how many months away they are (0-3, 3-6, 6-12, then up to the horizon), the same grouping the terminal report prints.
- Show forecast weather, dated events by horizon, affected locations, and lifecycle data gaps in the terminal forecast.
- Forecast coverage gaps for npm dependencies now point to the declaration line in `package.json`.
- Export repository lifecycle dates as an iCalendar file with `offing forecast --ics [file]`, including all-day events and upcoming reminders.
- Match published forecast dates to pinned containers and Python runtimes, and distinguish artifact service and runtime retirement when Ebb provides separate rules.
- Show forecast predictions as tentative iCalendar events and in a labeled SVG lane.
- Filter repository forecast estimates with `--min-confidence` or hide them with `--no-predicted`.
- Run public GitHub repository forecasts from shareable browser links with explicit approval, cancellation and per-file results.
- Use terminal runtime matching in browser forecasts and read npm lockfile v1 and templated requirements files.
- Expose the browser forecast through the Mizzen tool-island module contract.
- Export the typed forecast tool module and its records schema for offline consumers.
- Add a browser lifecycle forecast for npm and Python dependency files and GitHub Actions workflows, with signed Ebb data and local calendar and text exports.
- Add versioned local stack context through MCP and supported agent session-start hooks.
- Guard installs across npm, pnpm, Yarn, Bun, pip, and uv with configurable severity and one-time package allowances.
- Compress the vendored Tree-sitter payloads to reduce the npm download size while bundling the Go, Java and C# grammars.
- Add opt-in guarded Autopilot waves, budget summaries, and verifiable pull request evidence to the GitHub Action.
- Speed up unchanged re-scans by reusing results keyed on file fingerprints, detector version, and data version; a warm hit skips content hashing when size and mtime still match.
- Add named lifecycle policy rules, expiring exceptions, and `offing scan --lookahead` gates.
- Keep .NET source-only API rules and future Node.js retirement notices from producing unrelated runtime findings. (#1232)
- Add versioned CycloneDX lifecycle evidence properties and SPDX 3.0.1 annotations to `offing sbom enrich`.
- Hold every MCP tool answer under 2,000 tokens. A cut answer keeps the most severe findings and ends with a `more` field that counts what is missing and says where to read it; `check_dependency` now answers with the replacement before the status.
- Exit successfully when the MCP stdio client disconnects.
- Record npm's indexed dependents count in weekly launch metrics and the readiness report. (#1279)
- Skip the lockfile dependency walk for npm rules whose package the lockfile never resolves, restoring large-monorepo scan times.
- Plan offline dependency swaps from reviewed Ebb successor rules with explicit version ranges, and explain when a manifest cannot be changed safely.
- Run explicitly requested Autopilot tests in the pinned Fix Evals containers and report cases that pass on retry.
- Show grouped lifecycle deadlines for changed lines in pull request comments and use the same summary on forks.
- Publish the optional predicted end-of-life evidence contract for Forecast v1.
- Include Ebb end-of-life predictions in SARIF and enriched SBOMs, and report them as advisory warnings in release gates.
- Let repository policy opt into Ebb-predicted dates by confidence and label estimates in stack context.
- Attest redacted migration proofs in GitHub Actions and document how to verify the workflow signature.
- Reduce the number of files npm unpacks by shipping only TypeScript declarations reachable from public exports.
- Keep Python requirement, classifier and version specifier parsing responsive on malformed input.
- Build redacted migration proof from a recorded Autopilot run, including verified test outcomes and log digests.
- Warn about explicitly labeled end-of-life predictions in release-gate SBOMs and add SARIF output for rollback readiness.
- Register reviewed npm and PyPI package replacement codemods and document dry-run diffs in `docs/CODEMODS.md`.
- Check changed Go, Java and C# source lines for deprecated and removed APIs in GitHub Action diff reviews.
- Define the rollback-readiness CLI flags and validate rollback candidates and the warning window.
- Include versioned lifecycle evidence in SARIF rules and results and provide a standalone checker for SARIF profile v1.
- Scan CycloneDX, SPDX, and Syft JSON SBOMs offline from the CLI, GitHub Action, or MCP, with component JSON Pointer locations and the existing report formats.
- Publish Offing's public JSON schemas at their canonical identifiers and include the previous identifiers as compatibility aliases for one release.
- Let snippet checks compare Go, Java, and C# lifecycle findings with explicitly supplied project runtime evidence.
- Promote the Terraform and database detectors to stable.
- Add `offing doctor --tests` to preview test and build commands for JavaScript, Python, Go, Maven, Gradle, and .NET from local project files.
- Group runtime upgrade blockers by their locked dependency paths in the CLI and MCP, with Mermaid and SVG output.
- Verify guarded Autopilot replay turns with pinned container tests and retain local migration evidence.
- Add a versioned verification result for receipts, branch fixes, MCP, and pull request receipts.
- Scan runtime declarations in mise and npm devEngines files and Python and pip declarations in Conda environments.
- Run a local scan and show a short lifecycle forecast when Offing is invoked without a subcommand.
- Delegate SBOM enrichment to Ebb (#1228). (#1316)
- Finish agent leaderboard site cards, navigation, and monthly workflow (#383). (#1294)
- Serve browser forecast as a Mizzen tool island (#363). (#1289)
- Add reviewed npm and PyPI package replacement codemods (#357). (#1288)
- Record npm dependents in launch metrics. (#1279)
- Filter repository forecast predictions. (#1274)
- Show signed Ebb predictions in browser forecasts. (#1270)
- Replay private agent benchmark holdouts. (#1264)
- Score Java, Go, and .NET leaderboard tasks. (#1260)
- Plan offline package successor manifest swaps. (#1258)
- Apply labeled predictions in policy and stack context. (#1257)
- Report declared runtime targets in snippet checks. (#1253)
- Check Go, Java and C# snippets against Ebb rules. (#1247)
- Exchange advisory Ebb predictions through SARIF and SBOMs. (#1243)
- Export forecast predictions in calendars and SVGs. (#1241)
- Report reviewed base operating systems in lineage. (#1240)
- Show Ebb predictions in repository forecasts. (#1236)
- Expose the forecast tool island contract. (#1234)
- Ship Autopilot and Campaign consumer workflows. (#1218)
- Read scoped launch documentation evidence. (#1213)
- Verify released demo inventory and readiness. (#1212)
- Ship agent review consumer conformance and verify launch links. (#1210)
- Publish the recorded Campaign Board demo. (#1205)
- Publish and reconcile approved campaign reviews. (#1200)
- Align supported forecast files with terminal runtime matching. (#1198)
- Verify and queue packaged campaign board builds. (#1197)
- Run forecasts from consented public GitHub links. (#1196)
- Keep predicted lifecycle dates advisory in release gates. (#1195)
- Export the versioned forecast tool module. (#1194)
- Replay and rescore pinned agent benchmark experiments. (#1191)
- Publish guarded Autopilot waves from the GitHub Action. (#1187)
- Publish audited fix evaluation results. (#1182)
- Run approved local migration campaign batches. (#1183)
- Finish first-minute guidance and gate release timing. (#1178)
- Enrich upgrade blockers with Ebb runtime support. (#1177)
- Preview offline Autopilot fixes on first run. (#1153)
- Run the scoped migration driver from the Action. (#1151)
- Complete and resume verified Autopilot replays. (#1142)
- Attest and verify migration proof bundles. (#1140)
- Verify recorded Autopilot migrations in pinned containers. (#1134)
- Default approved Autopilot replay and tests to pinned Docker. (#1133)
- Prepare the offline forecast-island module. (#1131)
- Run approved tests in pinned containers. (#1129)
- Vendor and load three local guard language frontends. (#1127)
- Enforce Autopilot guards in prepared replay workflows. (#1126)
- Reconcile agent reviews and support isolated fork publication. (#1125)
- Publish proof from recorded Autopilot runs. (#1124)
- Bound public GitHub reads for Forecast Link. (#1123)
- Capture isolated JUnit and test-run evidence. (#1122)
- Enrich agent lifecycle reviews with deterministic fixes. (#1120)
- Pin fleet rollout and export its schema. (#1119)
- Share configured test plans and preserve lockfiles. (#1118)
- Attribute and review agent-introduced lifecycle findings. (#1117)
- Report synthetic Autopilot evaluations offline. (#1115)
- Pin the State of EOL 2027 repository cohort (#458). (#1114)
- Specify predicted end-of-life evidence in Forecast v1 (#381). (#1112)
- Report changed-line lifecycle evidence for agent PRs (#384). (#1107)
- Report launch readiness evidence (#391). (#1108)
- Verify portable migration proof bundles. (#1103)
- Share browser forecast records and parsers. (#1104)
- Supply reviewed freshness context to coding agents (#385). (#1099)
- Export campaign progress as a Mizzen board. (#1100)
- Measure cold first forecasts and bound the npm package (#389). (#1089)
- Plan and inspect pinned migration campaigns. (#1097)
- Simulate runtime upgrades on repositories and fleet results. (#1095)
- Prepare and preview Autopilot migration runs (#366). (#1091)
- Expand lifecycle codemod coverage (#364). (#1087)
- Add Autopilot safety limits and guarded replay (#372). (#1088)
- Reproduce deterministic fix evaluation from pinned repositories. (#1086)
- Gate releases and rollback on lifecycle evidence (#388). (#1085)
- Preview project test commands and record test evidence (#368). (#1083)
- Add a fixture-driven codemod kit (#362). (#1082)
- Attest artifact lifecycle evidence (#387). (#1081)
- Trace container base image lineage (#380). (#1080)
- Show pinned fleet deadlines by owner and repository (#374). (#1079)
- Apply commit-pinned lifecycle policies across fleets (#377). (#1077)
- Scan pinned repository fleets (#373). (#1075)
- Publish the opt-in agent driver contract (#367). (#1074)
- Safeguard scheduled fix pull requests and attach evidence (#358). (#1073)
- Publish versioned SBOM lifecycle properties (#354). (#1072)
- Run scoped local agent migrations (#365). (#1070)
- Enforce forward-looking lifecycle policy gates (#356). (#1071)
- Visualize runtime upgrade blockers (#378). (#1067)
- Publish one verification result contract (#361). (#1066)
- Scan local SBOMs from CLI, MCP, and GitHub Action (#355). (#1064)
- Publish the reproducible accuracy dashboard (#352). (#1062)
- Publish Agent Guard v1 protocol (#347). (#1059)
- Publish stable JSON schema contracts (#344). (#1058)
- Complete Gradle and Android lifecycle detection (#349). (#1055)
- Validate Offing configuration before merge. (#1053)
- Show lifecycle countdowns on changed PR lines. (#1052)
- Publish and verify the lifecycle SARIF profile. (#1050)
- Scan version-manager and environment files. (#978)
- Publish the Offing Action v1 contract. (#903)
- Return short, actionable answers from the MCP tools. (#330)
- Run a zero-config first-run forecast. (#319)
- Guard deprecated APIs before agent file writes. (#314)
- Guard installs across package managers. (#313)
- Stabilize agent edit hooks. (#311)
- Run lifecycle forecasts in the browser. (#310)
- Publish lifecycle forecasts in pull requests. (#309)
- Export forecast dates as an iCalendar file. (#308)
- Ship the terminal forecast report. (#307)
- Promote terraform and database detectors to stable. (#96)
- Incremental scans that reuse unchanged results. (#93)
- Stabilize warm hook latency test and log pinned-dependency dismissals. (#1327)
- Restore monorepo scan budget, clear the sample-SBOM alert, and raise line coverage to 96%. (#1318)
- Use Ebb for package lifecycle checks. (#1314)
- Adopt Ebb 0.2.2 lifecycle data and refresh site tools. (#1309)
- Read Debian and Ubuntu codenames from Ebb (#746). (#1290)
- Review changed Java, Go and .NET lifecycle usage. (#1255)
- Use Ebb successors for compatible package imports. (#1235)
- Pass matched release lines to repository forecasts. (#1227)
- Avoid backtracking in Python input parsers. (#1219)
- Isolate campaign Git on Windows. (#1209)
- Bind lifecycle attestations to exact release artifacts. (#1184)
- Stabilize main CI. (#1155)
- Restore the nightly mutation build and baseline. (#1137)
- Bound Windows test workers to available CPUs. (#1101)
- Wait for both badge artifact producers. (#1098)
- Use the self-repository action in Fix Evals. (#1093)
- Use portable Git config for codemod conformance. (#1090)
- Run the agent driver checker example from any directory. (#1076)
- Run the standalone verify checker on Windows. (#1069)
- Link to deployed Agent Guard resources. (#1065)
- Keep the full validation corpus fetchable and cached. (#1054)
- Include forecast web sources in Docker builds. (#1049)
- Copy tsconfig.base.json so the image build uses the project compiler options. (#101)
- Match scoped npm pack tarball in package smoke. (#100)
- Stop copying registry and data, which no longer exist. (#44)

<a id="v0.1.1"></a>

## 0.1.1 - 2026-11-12 {#v0.1.1}

- Release the Offing package and Action with the post-publish checks fixed to use the `@velella/offing` package name. The package contents are the same as 0.1.0.

<a id="v0.1.0"></a>

## 0.1.0 - 2026-11-11 {#v0.1.0}

- First release of Offing.
