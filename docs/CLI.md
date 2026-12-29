---
title: "CLI reference"
description: "Every command runs locally. Scans read repository files and bundled lifecycle data; only scan owner/repo fetches the repository first."
---

# CLI reference

`offing --help` prints the three main jobs, `scan`, `fix` and `guard`; `offing --help --all` prints every command with an example. This page is the readable version of the same reference: what each command does, which flags it takes, and the exit codes a script or agent can rely on. Passing `--help` after a command name prints the full list too.

Every command runs locally. Scans read repository files and bundled lifecycle data, and no scan of a local path uses the network. Only `scan <owner>/<repo>`, `data update` and the Skill install in `setup --yes` download anything; see [Privacy](PRIVACY.md).

See [Offing configuration](CONFIG.md) for `offing config validate [path] [--json]` and editor completion.

## Global options

| Option | What it does |
| --- | --- |
| `-h`, `--help` | Print the three main jobs and exit `0`; with `--all` or after a command, print every command. |
| `-v`, `--version` | Print the package version and exit `0`. |
| `--debug` | On an unexpected failure (`internal`, exit `5`), print the stack trace to stderr. |
| `--json` | Print a machine-readable document where the command supports one. Same as `--format json` for `scan`, `check`, and `forecast`. |
| `--format <name>` | Choose the output format. `scan` accepts all thirteen formats below; `forecast` accepts `text`, `json`, and `mermaid`; `check` accepts `text` and `json`; `rollup` accepts `json` and `html`. |
| `--data-version <version>` | Pin the lifecycle data for this run, for example `2026.10.01` or `bundled`. Same as `OFFING_DATA_VERSION`. Pinned data is read from disk; nothing is downloaded. |
| `--no-cache` | Bypass the scan cache and re-read every file. Available on `scan`. Same as `OFFING_NO_CACHE=1`. |
| `--lang <code>` | Language of messages: `en`, `zh`, `ja`, `es`, `pt`, or `fa`. The default follows `LC_ALL`, `LC_MESSAGES`, then `LANG`. See [Languages](#languages). |

## Languages

`--help`, the first-run forecast, and the text output of `scan`, `explain`, `check`, `init`, `setup`, `doctor`, `watch`, `plan`, `fleet`, `receipt` and `fix`, with their errors, are translated. Anything not yet translated stays English. `--json`, every `--format` other than `text`, and exit codes are the same in every language.

These stay English on purpose:

- finding titles and summaries from the lifecycle data, and the reasons a codemod or plan gives for a site;
- text written to files, pull requests or coding agents: instruction files, hooks, workflows, receipts, HTML reports and migration packets;
- severity words, check states, table headers and project test plans;
- every command not listed above.

## Scanning and reporting

With no subcommand, `offing` scans the current directory and prints a short forecast without prompting. Use `offing --as-of YYYY-MM-DD` to set the reference date, or `offing --json` for the same machine-readable output as `offing forecast --json`.

### `scan`

```bash
offing scan [path...] [--json | --format <format>]
```

Finds lifecycle risks in a repository and prints each one with its severity, exact file and line, replacement, and evidence source. Results are cached locally by file content hash, detector version, and data version; an unchanged re-scan reuses those results after a size and mtime check and skips re-reading file bytes. The scan itself is read-only.

| Flag | What it does |
| --- | --- |
| `<owner>/<repo>` | Scan a public GitHub repository by name. See [Scan a public repository](#scan-a-public-repository). |
| `[path...]` | Directory to scan, default `.`. Several paths scan several projects and report per-project and combined counts. With several paths only `--json` and `--format text\|json` are accepted, and `--baseline` and `--write-status` are rejected. |
| `--format <format>` | Output format; see the table below. |
| `--json` | Same as `--format json`. |
| `--instructions` | Audit the examples in agent instruction files instead. Takes `--json` or `--format markdown`. See the [instruction audit guide](AGENT_INSTRUCTION_AUDIT.md). |
| `--demo` | Scan an in-memory demo project that always has findings. Takes no path and cannot be combined with `--all`, `--baseline`, or `--write-status`. |
| `--sbom <file\|->` | Read a local CycloneDX, SPDX or Syft JSON SBOM from a file or stdin. See [Scan an SBOM](SBOM_SCAN.md). |
| `--image <image:ref\|archive.tar>` | Scan a Linux image already present in Docker, or a `docker image save` archive. You can also use `offing scan image:<ref>`. See [Scan a container image](IMAGE_SCAN.md). |
| `--image-pull` | Explicitly pull the `image:<ref>` target before scanning. |
| `--action-tree` | Also judge the actions that actions use, and their Node.js runtimes; `Path` shows which workflow action brings each one in. **This reads `action.yml` from the GitHub API** (`GITHUB_TOKEN`, `GH_TOKEN` or `gh auth login`; public actions also work without one, at a low rate limit). See [decision 0134](decisions/0134-action-tree.md). |
| `--fail-on <severity\|none>` | Exit `1` when at least one finding is at or above this severity. Severities, lowest to highest: `info`, `low`, `medium`, `high`, `critical`. Default: the config's `failOn`, else `none`. |
| `--fail-on-eol` | Exit `1` on a known deadline on or before the scan's reference date. |
| `--fail-within <days>` | Exit `1` on a known future deadline within this many whole days (0–3650, inclusive). Can be combined with `--fail-on-eol`. |
| `--all <dir>` | Scan every Git repository found under `<dir>`. |
| `--ignore <path>` | Skip a path or glob during the scan. Repeatable; overrides the config's `ignore` list. |
| `--only <selector>` | Keep only findings for an ecosystem or rule-id prefix, such as `npm` or `npm.package.request`. Repeatable. |
| `--exclude <selector>` | Drop findings for an ecosystem or rule-id prefix. Repeatable. |
| `--baseline <file>` | Compare against a baseline of accepted findings. Repeatable. |
| `--baseline-warn-days <n>` | Warn about suppressions that expire within `n` days. Default `14`, range `0`–`365`. |
| `--on-expired <resurface\|fail>` | What a suppression past its `expires` date does: `resurface` the finding (default) or fail with exit `1`. |
| `--as-of <YYYY-MM-DD>` | Evaluate lifecycle status as of this date instead of today. |
| `--today <YYYY-MM-DD>` | Alias for `--as-of`. |
| `--min-support-days <n>` | Warn on lines whose support ends within `n` days. Range `0`–`3650`. |
| `--write-status` | Write `OFFING_STATUS.md` at the root of the scanned repository. |
| `--interactive` | Browse findings and open one in `$EDITOR`; falls back to plain text when stdout is not a terminal. |
| `--by-owner` | Group findings by `CODEOWNERS` owner; files with no owner are listed as unowned. Supports `text` and `json` only. |
| `--package <name>` | Monorepo: report one workspace package, by name or directory. See [Monorepos](#monorepos). |
| `--why-red <file>` | Say whether a failed run's log or annotations show an end of life. Repeatable; text output only. See [Why is CI red?](#why-is-ci-red). |
| `--no-cache` | Re-scan every file instead of using the cache. |

The baseline, date, and ignore options also apply to `explain`, `context`, and `report-issue`, which scan the repository before they look up a finding.

### Why is CI red?

Download the evidence yourself, then give it to Offing. Offing reads only these files and calls no GitHub API.

```bash
gh run view <run-id> --log-failed > failed.log
```

```bash
gh api repos/<owner>/<repo>/check-runs/<job-id>/annotations > annotations.json
```

```bash
offing scan . --why-red failed.log --why-red annotations.json
```

The answer comes before the report. It says `end of life` only when an error line or a failure annotation carries a message GitHub prints for a removal: a retired `actions/upload-artifact`, `actions/download-artifact` or `actions/cache` version, the disabled `set-env` or `add-path` command, a runner brownout, or an unsupported macOS configuration. It names the evidence line and the matching findings. Anything else is `unknown`, which does not mean the run is healthy.

In a workflow, run this command in a step after the failure. Fetching the files needs `actions: read` and `checks: read`, which the workflow grants explicitly.

### Scan a public repository

```bash
npx @velella/offing scan expressjs/express
```

One `owner/repo` argument with nothing at that local path is read from github.com. A local path with the same name wins, so `./owner/repo` is always local. This is the only form of `scan` that uses the network. It needs `git` and no token, and sends no credentials.

Offing fetches the default branch at depth 1 and checks out only the files its detectors read, plus `CODEOWNERS`, into a temporary directory. It runs no hooks and no repository code, ignores the repository's Offing configuration, writes no scan cache, and deletes the directory when the scan ends. `--write-status` is rejected. `--baseline` files are read from your current directory.

### Monorepos

Offing reads workspaces from `package.json`, `pnpm-workspace.yaml`, `lerna.json`, `turbo.json`, `nx.json`, Cargo `[workspace]`, `go.work` and `[tool.uv.workspace]`, and runs no build tool. Each finding then shows `affectedPackages`: the packages that hold it plus every package that depends on them, or `0` when it sits outside every package. Reports rank by that number and group findings by package.

```bash
offing scan . --package @acme/core
```

Only declared dependencies count. An Nx edge that exists only as a source import is not read; declare it in `implicitDependencies` or `package.json`.

| `--format` | Output |
| --- | --- |
| `text` | Human-readable summary, most urgent first. The default. |
| `json` | Versioned scan document that conforms to [`schemas/scan.v1.schema.json`](../schemas/scan.v1.schema.json). |
| `markdown` | Paste-ready report with a table and evidence links. |
| `junit` | JUnit XML with one failed test case per finding. |
| `sarif` | SARIF 2.1.0 for GitHub code scanning. |
| `rdjson` | reviewdog diagnostic JSON for `reviewdog -f=rdjson`. |
| `codequality` | GitLab Code Quality JSON. |
| `compact` | One line per finding, for an agent's context window. |
| `html` | Self-contained report with the embedded JSON result and the forecast. |
| `slack` | Slack incoming-webhook payload. |
| `teams` | Microsoft Teams Adaptive Card. |
| `webhook` | Generic JSON payload with severity counts and every finding. |
| `mermaid` | Fenced Mermaid Gantt chart of support windows, for READMEs, issues, and pull request comments. |

The `mermaid` format prints a fenced `mermaid` block that GitHub renders natively. Each section is an ecosystem and each bar runs from the observation day (`--as-of`, or today) to the deadline. A subject that has already ended is a `crit` milestone at its deadline; one that ends within 30 days is a `crit` bar. A `today` milestone follows `--as-of`. The chart draws at most 40 bars; a final line counts the rest, and `--format json` still lists every finding. [Showcase](SHOWCASE.md#mermaid-support-windows) has a complete example.

### `drift`

```bash
offing drift [path] [--json] [--check] [--runtime <id>] [--align <release>]
offing drift [path] --inventory <file>... [--json] [--check] [--redact]
```

Reports every runtime version a repository states, at its exact `path:line`, and whether the values agree. It reads repository files only: no runtime is executed and no network is used. `--align` prints a unified diff; nothing is written.

| Flag | What it does |
| --- | --- |
| `[path]` | Repository root. Default `.`. |
| `--json` | Print the drift document, which conforms to [`schemas/drift.v1.schema.json`](../schemas/drift.v1.schema.json). |
| `--check` | Exit `1` when a runtime's pins disagree or a floor is above the lowest pinned release. |
| `--runtime <id>` | Read one runtime only, such as `ruby`. |
| `--align <release>` | Print a patch that makes the alignable pins select `release`, such as `3.4`. Requires `--runtime`, refuses floors and ranges, and never writes a file. |

[Drift](DRIFT.md) lists the sources each runtime collector reads, its release granularity, and what it reports as unresolved.

### `forecast`

```bash
offing forecast [path] [--months <n>] [--as-of <YYYY-MM-DD>] [--svg [--animate] | --timeline | --json | --format mermaid]
offing forecast [path] [--months <n>] [--as-of <YYYY-MM-DD>] --ics [file] [--force]
```

Lists dated end-of-life events in 3-, 6-, and 12-month ranges, with a weather summary and the affected locations. See [Forecast](forecast.md) for the full contract and runnable examples.

| Flag | What it does |
| --- | --- |
| `--months <n>` | How many months ahead to look. Whole number from `1` to `36`; default `12`. |
| `--as-of <YYYY-MM-DD>` | Treat this date as today. |
| `--svg` | Print a self-contained SVG timeline for a README or a slide. Cannot be combined with `--timeline` or `--json`. |
| `--animate` | With `--svg`, grow a bar from today to each event in date order and pulse the today marker twice with CSS. `prefers-reduced-motion: reduce` shows the final frame immediately. |
| `--timeline` | Draw the forecast as a terminal timeline instead of a list. Cannot be combined with `--json`, `--svg`, or `--format mermaid`. |
| `--format mermaid` | Print a fenced Mermaid Gantt chart of the dated events, grouped by ecosystem. |
| `--json` | Print the forecast document. |
| `--ics [file]` | Export an [iCalendar file](forecast-calendar.md) to stdout or the named file. |
| `--force` | Allow `--ics <file>` to replace the named file. |

The SVG has no script and no external references, so it is safe to commit and embed as an image. [Showcase](SHOWCASE.md) covers embedding it in a README and refreshing it on a schedule.

### `prompt`

```bash
offing prompt [path] [--format <text|json>] [--symbol <s>]
```

Prints a short shell prompt segment such as `⏳2` when the repository has lifecycle findings, and nothing otherwise. It reads only the scan cache that `scan` and `watch` write, so it never scans, starts a process, or uses the network, and it exits `0`. A missing or stale cache prints nothing. The count is the high and critical findings when there are any, otherwise all findings.

| Flag | What it does |
| --- | --- |
| `[path]` | Directory to look at. Default `.`. |
| `--format <text\|json>` | Print the segment (default) or an `offing.prompt.v1` document. |
| `--symbol <s>` | Symbol before the count. Default `⏳`; `--symbol EOL:` gives ASCII. |

[Prompt guide](PROMPT.md) has copy-paste snippets for Starship, oh-my-zsh, Powerlevel10k, fish, and bash.

### `upgrade`

```
offing upgrade <name> <version> [path] [--dry-run | --pr]
```

Moves one target to the version you name. `<name>` is resolved in this order:

- A runtime id (`nodejs` or `node`, `python`, `go`, `ruby`, and the others `offing drift` reads): its pins move to your version, including `FROM` lines and `setup-*` workflow steps. Give the version the way the pins write it, usually a release line such as `24` or `3.13`. Node.js, Python and Go are rewritten exactly as [`fix --runtime`](FIX_PR.md) rewrites them, so `engines.node` moves too; for the others, version floors are left alone.
- A direct dependency in the root `package.json`: the declared range keeps its `^`, `~` or `>=`, and the root lockfile is refreshed by npm, pnpm or Yarn in a temporary copy with lifecycle scripts off. This step uses the network. Workspaces are not supported.
- An image named by a Dockerfile `FROM` line or an `image:` line in a workflow, Compose or GitLab CI file: the tag is replaced and a variant such as `-alpine` is kept.

Say `npm:<name>` or `image:<name>` when a name is both. Without a flag the files are written; `--dry-run` prints the diff; `--pr` pushes `offing/upgrade/<name>-<version>` and opens a ready pull request against the default branch, using `GITHUB_TOKEN`, `GH_TOKEN` or `gh auth`. What could not be rewritten is printed as a warning, as is a target that is end of life. Offing does not run your tests.

### `upgrade-check`
offing upgrade-check --to <runtime@version> [path] [--json] [--graph] [--format mermaid|svg]
Answers from files already in the repository whether the project can move to a target runtime. It reads lockfiles and manifests only: no package manager runs, nothing is installed, and nothing is fetched.
| `--to <runtime@version>` | Required. Target runtime and release, for example `php@8.4` or `nodejs@22`. `node`, `py`, and `golang` are accepted as runtime aliases. |
| `[path]` | Repository root, default `.`. |
| `--json` | Print the `offing.upgrade.v1` document that conforms to [`schemas/upgrade.v1.schema.json`](../schemas/upgrade.v1.schema.json). |
The text output starts with the verdict, then lists every blocker, warning, and unknown as `path:line  subject  reason  [evidence]`. Exit `1` when the verdict is `blocked`, `0` for `ready` and `unknown`, and `2` for bad input. An `unknown` verdict means no analyzer found evidence for that runtime in this repository; it is not a statement that the upgrade is safe. [Upgrade check](UPGRADE_CHECK.md) lists the files and fields each analyzer reads.

### `badge`

```bash
offing badge [path] --snippet <markdown|html|rst> [--repo <owner/name>] [--branch <name>]
offing badge [path] --shields
```

Prints the README markup for the badge a repository publishes from its badge branch.

| Flag | What it does |
| --- | --- |
| `--snippet <markdown\|html\|rst>` | Markup flavor to print. Required unless `--shields` is given. |
| `--repo <owner/name>` | Repository to point the badge at. Defaults to the `origin` remote. |
| `--branch <name>` | Branch that publishes the badge. Default `offing-badge`. |
| `--shields` | Print shields.io endpoint JSON built from a scan of `[path]` instead of markup. |

### `diff`

```bash
offing diff <base>..<head> [path] [--json]
offing diff --replay --last 100 --json
offing diff (--patch <file> | --stdin) --base <commit> [path] [--json]
```

Ref comparisons scan both refs and report introduced and fixed findings. They exit `1` when the change introduced findings.

[CI policy replay](CI_POLICY_REPLAY.md) compares Observe, Protect and Enforce on historical changes. Patch review applies a bounded unified diff to an isolated copy of the selected base. Use `git diff | offing diff --stdin --base HEAD` when there are no staged changes. If comparing staged changes, use `git diff --cached` with their actual base. Match the base to the diff whenever the index and working tree differ.

| Flag | What it does |
| --- | --- |
| `[path]` | Repository path. Default `.`. |
| `--json` | Print the structured diff. |

### `rollup`

```bash
offing rollup <report.json>... [--owners <file>] [--json | --html]
```

Merges saved scan reports by product and owner. It reads files only and scans nothing.

| Flag | What it does |
| --- | --- |
| `--owners <file>` | Map paths to owners. |
| `--json` | Print the merged result as JSON. |
| `--html` | Print a self-contained HTML report. |

### `renovate-preset`

```bash
offing renovate-preset [path]
```

Prints Renovate `packageRules` for replacements and runtime pins as JSON. It does not edit a Renovate config or write any file.

### `dependabot-config`

```bash
offing dependabot-config [path]
```

Prints a `dependabot.yml` that groups updates for deprecated packages. It writes no file.

### `fix`

```bash
offing fix [path] [--dry-run | --branch] [--json | --show [--no-animation]] [--lockfile] [--check-inputs]
offing fix [path] --runtime <node|python|go> [--dry-run | --branch | --pr] [--json]
```

Prints patches for deterministic fixes; nothing is written by default. Apply the printed patches with `offing fix | git apply`.

| Flag | What it does |
| --- | --- |
| `--dry-run` | Print the patches and write nothing. This is the default behaviour. |
| `--branch` | Apply the fixes on a local `offing/fix` branch and commit them. It never pushes. Cannot be combined with `--dry-run` or `--json`. |
| `--json` | Print the fix plan as JSON. |
| `--show` | Play the fix as a before-and-after view: each patch's removed lines in red, then its added lines in green, then the findings left unchanged in dim text with their reasons, ending on `12 → 3 findings`. Without `--branch` nothing is written to the repository; the "after" count comes from scanning a temporary copy with the patches applied. With `--branch` it shows what was committed. Cannot be combined with `--json`. |
| `--no-animation` | With `--show`, print the static view instead of typing it out. Off a terminal the static view is always used. |
| `--lockfile` | Also override transitive end-of-life npm packages and refresh the lockfile. **This runs npm, pnpm or Yarn Classic and uses the network** ([decision 0115](decisions/0115-fix-lockfile-runs-package-manager.md)). Lifecycle scripts are off and the work happens in a temporary copy of `package.json` and the lockfile. An override is added only when a newer release outside the lifecycle rule fits every parent range; otherwise the blocking parents and the dependency path are reported. Root `package.json` only, no workspaces. |
| `--check-inputs` | Before raising an action's major version, compare `action.yml` of both versions. **This uses the GitHub API** (`GITHUB_TOKEN`, `GH_TOKEN` or `gh auth login`; public actions also work without one). A step that passes a removed input keeps its version; a changed input is a warning ([decision 0132](decisions/0132-compare-action-inputs.md)). An archived action is replaced by the successor Ebb names only when every input and output the step uses exists in it; otherwise the reason is printed. `--pr` always compares. |
| `--runtime <name>` | Move every version pin of `node`, `python` or `go` to one release line, instead of running the fixers. See below. |
| `--pr` | With `--runtime` (or `--actions`), push the change and open or update one pull request. |

#### Runtime upgrades

`offing fix --runtime <name>` rewrites the places [`offing drift`](#drift) reads: version files, `.tool-versions`, `package.json` `engines` and `devEngines`, the `go.mod` toolchain, Dockerfile `FROM` and the `ARG` that feeds it, CI images, `setup-*` inputs and CI matrices. Node.js moves to a supported LTS line. Python and Go have no LTS, so they move to the next supported line, and the output and pull request say so. The line is never below a newer pin or floor the repository already states. `requires-python` and the `go` directive are left unchanged. A value that cannot be rewritten exactly, such as a compound range or a digest-pinned image, is listed as a warning. Check that rewritten image tags exist and run your tests before merging.

### `baseline`

```bash
offing baseline [path] [--output <file>]
```

Writes the current findings as accepted findings, carrying the history forward from an existing baseline file.

| Flag | What it does |
| --- | --- |
| `--output <file>` | Destination file. Default `.offing-baseline.json`. |

### `lineage`

Run `offing lineage [path]` to trace container image bases and build stages.
Use `--json` for the versioned graph, `--format mermaid` for a flowchart, or
`--resolve-digests` to allow optional public registry lookups for digest-only
references. [Container image lineage](LINEAGE.md)

## Supply-chain checks

### `check-snippet`

```bash
offing check-snippet --path <path> [--project-file <path>] [--json]   # content arrives on stdin
```

Pipe the proposed snippet on stdin and pass its intended repository-relative path with `--path`. Offing checks the snippet in a temporary directory and prints findings with locations relative to the snippet. By default it reads no repository files. The optional project file supplies runtime evidence for [Go, Java and C#](check-snippet.md#go-java-and-c-source-snippets).

| Flag | What it does |
| --- | --- |
| `--path <path>` | The repository-relative path the snippet is meant to be written to; it decides which detector reads it. Required. |
| `--project-file <path>` | A project file relative to the current directory. Supported files are `go.mod`, `build.gradle`, `build.gradle.kts`, and `.csproj` files. |
| `--json` | Print the structured check result (`offing.check-snippet.v1`). |

Paths that are absolute, contain `..`, or exceed 256 characters are rejected, as is content over 1 MB.

### `guard`

Check dependencies against local lifecycle data before running npm, pnpm, Yarn, Bun, pip, or uv. See [Guard package installs](guard.md) for supported commands, flags, and examples.

### `usage`

```bash
offing usage [--file <path>] [--json]
offing usage --session <id> [--format json|markdown|svg]
```

Summarizes the local log of dependency checks. Logging is off unless `OFFING_USAGE_LOG` is set to `1` (the default file) or to a file path, and nothing leaves the machine.

| Flag | What it does |
| --- | --- |
| `--file <path>` | Read another log file. Defaults to the log named by `OFFING_USAGE_LOG`. |
| `--json` | Print the summary as JSON. |
| `--session <id>` | Report one agent session instead. Needs `offing init --agent-memory`. See the [session report guide](AGENT_SESSION_REPORT.md). |
| `--format <format>` | With `--session`: `markdown` (default), `json`, or `svg`. `--json` means `json`. |

## Deployed resources

### `inventory`

```bash
offing inventory <file>... [--format auto|<importer-id>] [--json] [--fail-on <severity|none>] [--redact]
```

Reports end-of-life runtimes, images, engines, operating systems, and cluster objects from the export files that cloud and cluster tools already produce, such as `kubectl get -o json` or `terraform show -json`. Offing never calls a provider API: you run the export command, and Offing reads the file. Each result names the importer, the file, and the JSON Pointer to the exact version value the claim rests on.

A file no importer recognizes is listed, and the run exits `2`, after the recognized files are still reported.

| Flag | What it does |
| --- | --- |
| `--format auto\|<importer-id>` | Read the files with one importer instead of auto-detection. Default `auto`. |
| `--json` | Print the `offing.inventory.v1` report. |
| `--fail-on <severity\|none>` | Exit `1` when an affected result is at or above the severity. Default: the config's `failOn`, else `high`. |
| `--redact` | Replace every resource name with the first 12 hex characters of its SHA-256. |

## Integrations

### `mcp`

```bash
offing mcp
```

Starts the local MCP server on stdin and stdout. The server owns both streams until the host disconnects, so the command has no exit code. See [Local MCP server](MCP.md).

### `data`

```bash
offing data status [--json]
offing data update [--data-version <version>] [--json]
```

`status` shows the active lifecycle data version and its age. `update` downloads and verifies signed data; this is one of the few commands that uses the network. Downloaded data is not active until you pin it with `--data-version` (or the config or environment).

| Flag | What it does |
| --- | --- |
| `--data-version <version>` | Version to download, or `bundled`. |
| `--json` | Print the status or update result as JSON. |

### `export`

```bash
offing export --format cle [--data-version <version>]
offing export --format portal [path...] [--data-version <version>] [--report-base-url <url>]
```

| Flag | What it does |
| --- | --- |
| `--format cle` | Print CLE 1.0 snapshots, one JSON document per line and component. Rules that cannot be represented are skipped and counted on stderr. |
| `--format portal` | Print a developer-portal catalog with severity counts, the next end-of-life date, and a report link per scanned path. Paths default to `.`. Also accepts `--no-cache`. |
| `--report-base-url <url>` | Base URL for the report links in the portal catalog. |

### `sbom`

```bash
offing sbom enrich <bom.json> [--data-version <version>]
```

Prints CycloneDX 1.3–1.7 JSON, SPDX 2.3 JSON, or SPDX 3.0 JSON-LD enriched with the [Ebb Lifecycle Format](https://velella.sh/ebb/spec/mapping/#sbom-lifecycle-profile). When available in the bundled data, advisory predictions use `ebb:lifecycle:prediction`. Offing detects the format and leaves the input file unchanged. An unreadable or invalid BOM exits `4`.

### `watch`

```bash
offing watch add|remove <path>
offing watch list [--json]
offing watch [run] [--weekly] [--json]
offing watch --board [--json]
```

`add` and `remove` maintain the list of watched projects, `list` prints it, and `run` (the default subcommand) re-scans them and prints only what changed. `--board` re-scans the same list and prints a ranked risk table: rank, project, findings by severity as small bars, the next deadline, and a trend arrow against the previous board (▲ worse, ▼ better, ● same). Older state files without summaries show ● for every project.

| Flag | What it does |
| --- | --- |
| `--weekly` | With `run`, build a weekly digest instead of the usual since-last-run changes. |
| `--board` | Rank every watched project by severity-weighted findings, with trend arrows since the last board. |
| `--json` | Print `list`, the digest, or the board as JSON. |

## `attest`

```sh
offing attest [path] --subject <file|sha256:...> [--sbom <file>] [--data-version <version>]
offing attest check <statement|bundle> [--subject <file|sha256:...>] [--today <YYYY-MM-DD>]
```

Generate an unsigned lifecycle statement for exact artifact bytes or a SHA-256 digest. Supply a local SBOM to record its components or a repository path to record its scan observations. Use `attest check` to validate a statement or Sigstore bundle payload and re-evaluate its recorded deadlines on a UTC day. See [Artifact lifecycle attestations](ATTESTATION.md) for signing and authentication commands.

## Setup and authoring

### `init`

```bash
offing init [path] [--file AGENTS.md|CLAUDE.md] [--fail-on <severity>] [--yes] [--dry-run]
offing init agent [path] [--file AGENTS.md|CLAUDE.md] [--dry-run]
offing init --agents [path] [--file AGENTS.md|CLAUDE.md] [--dry-run]
offing init --hooks [path] [--fail-on <severity>] [--dry-run]
offing init --personal [--fail-on <severity>] [--yes] [--dry-run]
```

The guided form with no flags detects the CI provider (GitHub Actions, GitLab CI/CD, Bitbucket Pipelines, Azure Pipelines, or Jenkins) and agent hosts, then writes the pinned GitHub Actions workflow or prints the matching pinned template for the other providers, applies the pre-push hook, and adds the agent section after one confirmation that defaults to yes.

| Flag | What it does |
| --- | --- |
| `agent` | Detect the agent host and write the matching instruction file, without asking. |
| `--agents` | Write only the Offing section in `AGENTS.md` or `CLAUDE.md`. |
| `--hooks` | Write only the Git pre-push hook that blocks a push at `--fail-on` or above. |
| `--personal` | Write a global config and pre-push hook for every repository. Takes no path and cannot be combined with `--agents` or `--hooks`. |
| `--file <AGENTS.md\|CLAUDE.md>` | Which instruction file to write, for the guided form, `init agent`, or `--agents`. |
| `--fail-on <severity>` | Severity that blocks a push. Default `high`. |
| `--yes`, `-y` | Confirm without a prompt for the guided form and `--personal`. Required when stdin is not a terminal, unless you pass `--dry-run`. |
| `--dry-run` | Print the planned changes and diffs; write nothing. |

### `setup`

```bash
offing setup [path] [--yes] [--dry-run]
```

Writes the Offing section to the instruction file of every detected agent host and offers the Skill for supported hosts.

| Flag | What it does |
| --- | --- |
| `--yes`, `-y` | Confirm the writes and install the Skill. The Skill install uses the network. |
| `--dry-run` | Print the plan and diffs; write and install nothing. |

### `new-detector`

```bash
offing new-detector <id> [--ecosystem <slug>]
```

Creates a detector skeleton. It is for contributors: run it from a checkout after `npm run build`, or it exits `2`.

### `new-fixtures`

```bash
offing new-fixtures <id> [--ecosystem <slug>]
```

Adds a rule and its match and clean fixtures to `registry/<ecosystem>.json`. It is for contributors and needs a checkout after `npm run build`.

### `rules`

```bash
offing rules test <id>
```

`test` runs one rule against `tests/fixtures/<id>/match` and `tests/fixtures/<id>/clean`. It exits `1` when a fixture fails.

## Reading findings

### `explain`

```bash
offing explain <finding-id> [path] [--json]
```

Prints one finding with its severity, location, replacement, deadline, and evidence.

| Flag | What it does |
| --- | --- |
| `--json` | Print the finding document, which conforms to [`schemas/finding.v1.schema.json`](../schemas/finding.v1.schema.json). |

### `context`

```bash
offing context <finding-id> [path] [--json]
```

Builds the migration packet for one finding: affected files and usages, constraints, pinned runtime versions, and verification commands. Offing suggests the commands; it never runs them.

| Flag | What it does |
| --- | --- |
| `--json` | Print the migration packet, which conforms to [`schemas/context.v1.schema.json`](../schemas/context.v1.schema.json). |

### `report-issue`

```bash
offing report-issue <finding-id> [path] [--output <file>]
```

Prints a ready-to-review issue report for one finding. It never opens an issue.

| Flag | What it does |
| --- | --- |
| `--output <file>` | Write the report to this file instead of stdout. |

### `doctor`

```bash
offing doctor [path] [--system] [--tests] [--json]
```

Checks the runtime, package, MCP, Skill, plugin, and CI setup around a repository.

| Flag | What it does |
| --- | --- |
| `--system` | Also check the runtimes and tools installed on this machine, such as Node.js, Python, Go, Java, .NET, and Terraform. |
| `--tests` | Show the [test and build plan](TEST_RUNNERS.md) from project markers without running project commands. |
| `--json` | Print the diagnosis document, which conforms to [`schemas/doctor.v1.schema.json`](../schemas/doctor.v1.schema.json). |

The command exits `1` when any check fails.

### `verify`

```bash
offing verify [path]
offing verify <offing-proof.json> [--repo <path>]
```

Given a proof file from an [Autopilot pull request](AUTOPILOT_ACTION.md#review-a-wave), `verify` checks it against local Git and log evidence, the same as `offing proof verify`.

Checks the installed Offing release against the release manifest the package ships (`dist/src/release-manifest.json`), then says plainly what it could not check. `path` is a package root, for checking an unpacked copy; it defaults to the package that is running.

The manifest lists every shipped file with its SHA-256 and size, so the command exits `1` when a file was changed, shortened, or removed. When the package also carries `dist/src/release-manifest.json.sigstore.json`, its Sigstore signature is verified offline against the trusted root bundled with the package. A missing manifest or signature is reported as "not checked", not as a failure: versions released before manifests existed keep working. It also reports which lifecycle data is active and whether that data carries a signer.

The command never uses the network. It cannot prove that the published tarball came from this repository, because that evidence lives outside the installed tree. The report names the exact commands that do check it:

- `npm audit signatures` verifies the registry signature and the npm provenance attestation for a package in a project's `node_modules`.
- `npm audit signatures --json` prints the same verification for a script.
- `gh attestation verify <file> --repo velella-sh/offing` verifies a binary's GitHub build attestation.

Exit codes: `0` when every checked file matches (or when the installation carries nothing this version can check), `1` when a file, the manifest, or the signature does not verify, and `2` for bad input.

### `capabilities`

```bash
offing capabilities [--json]
```

Prints the capability manifest (`offing.capabilities.v1`) that describes the surfaces, ecosystems, and capabilities available in this version. Its schema is [`schemas/capabilities.v1.schema.json`](../schemas/capabilities.v1.schema.json); see [Capability manifest](CAPABILITIES.md).

| Flag | What it does |
| --- | --- |
| `--json` | Print the manifest as JSON. |

### `completions`

```bash
offing completions <bash|zsh|fish>
```

Prints a shell completion script to stdout. For example, `source <(offing completions bash)`.

## Exit codes

Every failure belongs to one class, and the class decides the exit code. With `--json`, the same class is written to stdout as an `offing.error.v1` document, so a caller can branch without parsing messages.

| Class (`error.code`) | Exit code | Meaning |
| --- | --- | --- |
| *(none)* | `0` | The command succeeded. |
| `policy` | `1` | A gate you configured failed: `scan` or `check` found an affected dependency at or above `--fail-on`, `diff` introduced findings, `doctor` reported a failed check, `rules` found a problem, or `--on-expired fail` met an expired suppression. |
| `usage` | `2` | The command line is wrong: unknown command, flag, or value, or a missing argument. |
| `data` | `3` | The input is well formed but the data is not there: an unknown finding ID, an unavailable data version, or a refused data update. |
| `parse` | `4` | An input could not be parsed: an invalid Package URL, an unreadable baseline, a damaged `AGENTS.md` section, or an invalid SBOM. |
| `internal` | `5` | Offing failed unexpectedly. This is a bug; please report it. |

A `policy` failure is a verdict on a result that was already printed, so stdout stays that single result document and no error document is added. The message also goes to stderr in every mode, and `--debug` adds the stack trace for `internal` failures.

Each failure also carries one stable reason code, written as `error.reason` in the error document.

| Reason (`error.reason`) | Class | Raised when |
| --- | --- | --- |
| `policy-failed` | `policy` | A configured gate failed. No error document is written. |
| `invalid-argument` | `usage` | A flag, value, or operand is wrong or missing. |
| `invalid-config` | `usage` | The repository configuration file cannot be read or is invalid. |
| `invalid-data-version` | `usage` | `--data-version` is not a data version. |
| `unknown-command` | `usage` | The command name is not one Offing has. |
| `scaffold-failed` | `usage` | `new-fixtures` or `new-detector` could not create its files: an invalid id, a taken name, an existing file, or no contributor checkout. |
| `finding-not-found` | `data` | A finding ID matches no finding in the scan. |
| `finding-not-observed` | `data` | A finding ID was not observed earlier in this MCP session. |
| `data-unavailable` | `data` | A pinned data version or bundle is not available or does not verify. |
| `data-update-failed` | `data` | `offing data update` could not finish. |
| `invalid-purl` | `parse` | A Package URL is invalid. |
| `invalid-agent-file` | `parse` | An `AGENTS.md` section is damaged. |
| `invalid-sbom` | `parse` | An SBOM is not valid CycloneDX or SPDX. |
| `invalid-input` | `parse` | Another input could not be parsed. |
| `scan-memory-exceeded` | `internal` | The scan reached its heap limit. |
| `internal` | `internal` | Offing failed unexpectedly. |

Reason codes are stable: one is never renamed or moved to another class. The source is `ERROR_CODES` in `src/offing-error.ts`.

The classes and their exit codes are stable; a new class would get a new number rather than renumber an existing one. The same table is published in [Capability manifest](CAPABILITIES.md#exit-codes-and-error-codes), and its source is the `EXIT_CODES` constant in `src/offing-error.ts`.

## Organization dashboard

`offing org-dashboard <fleet.json> --out <dir> [--previous <forecast.json>]` exports the data and Mizzen source of an [organization dashboard](ORG_DASHBOARD.md) from a recording made with `fleet --json --forecast-input`.
