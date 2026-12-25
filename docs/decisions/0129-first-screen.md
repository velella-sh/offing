# 0129. Put `scan`, `fix` and `guard` on the first screen

Status: Accepted.

`offing --help` and the top of the README show `scan`, `fix` and `guard`. `offing --help --all`, and `--help` after a command name, print the full list. `countdown`, `glance`, `status-card`, `timelapse` and `wrapped` are removed with no deprecation period: they present findings that `forecast` and `scan` already report, no integration calls them, and the maintainer confirmed that Offing has no external users. The pull request countdown of the GitHub Action is a separate feature and stays.

## Command review

57 commands as they stood before the removal. "Called by" lists files in this repository other than tests and documentation that name the command; the last two columns count test and documentation files that name it. The counts come from a text search, so they show where to look, not proof of use.

| Command | Decision | Called by | Test files | Doc files |
| --- | --- | --- | --- | --- |
| `attest` | Keep | `.github/scripts`, `.github/workflows`, `templates/workflows` | 2 | 4 |
| `autopilot` | Keep | `.github/scripts`, `src/onboarding` | 9 | 7 |
| `badge` | Keep | CLI only | 4 | 1 |
| `baseline` | Keep | CLI only | 12 | 11 |
| `campaign` | Keep | `.github/scripts`, `src/mcp`, `templates/workflows` | 4 | 4 |
| `campaign-board` | Keep | `templates/campaign-board` | 3 | 3 |
| `capabilities` | Keep | CLI only | 5 | 4 |
| `check-snippet` | Keep | `.github/scripts`, `src/mcp` | 12 | 3 |
| `codemod` | Keep | CLI only | 2 | 4 |
| `completions` | Keep | CLI only | 6 | 1 |
| `config` | Keep | `.pre-commit-hooks.yaml` | 20 | 5 |
| `context` | Keep | `plugins/claude`, `plugins/codex`, `skills/offing`, `src/mcp` | 9 | 15 |
| `countdown` | Remove | CLI only | 3 | 2 |
| `data` | Keep | CLI only | 27 | 25 |
| `dependabot-config` | Keep | CLI only | 3 | 5 |
| `diff` | Keep | CLI only | 4 | 5 |
| `doctor` | Keep | CLI only | 8 | 10 |
| `drift` | Keep | `src/mcp` | 14 | 7 |
| `drivers` | Keep | CLI only | 2 | 1 |
| `explain` | Keep | `action.yml`, `plugins/claude`, `plugins/codex`, `skills/offing` and 2 more | 22 | 13 |
| `export` | Keep | `integrations/backstage`, `integrations/grafana`, `integrations/port` | 3 | 8 |
| `fix` | Keep | `.github/scripts`, `.github/workflows`, `src/actions-rescue.ts`, `src/github-action` | 16 | 28 |
| `fleet` | Keep | `.github/scripts`, `.github/workflows`, `src/actions-rescue.ts`, `templates/workflows` | 4 | 12 |
| `glance` | Remove | CLI only | 3 | 2 |
| `guard` | Keep | `.github/scripts`, `integrations/claude-code`, `integrations/dependency-guard`, `plugins/claude` and 1 more | 8 | 12 |
| `hook` | Keep | `.github/scripts`, `src/agent-hooks` | 12 | 10 |
| `init` | Keep | `.github/scripts`, `src/agent-hooks`, `src/agent-instructions.ts`, `src/onboarding` | 65 | 26 |
| `inventory` | Keep | CLI only | 8 | 5 |
| `lineage` | Keep | `src/mcp` | 3 | 3 |
| `lsp` | Keep | CLI only | 1 | 2 |
| `mcp` | Keep | `skills/offing` | 4 | 17 |
| `migrate` | Keep | CLI only | 3 | 3 |
| `new-detector` | Keep | CLI only | 3 | 3 |
| `new-fixtures` | Keep | CLI only | 2 | 4 |
| `org-dashboard` | Keep | `.github/workflows`, `templates/workflows` | 2 | 4 |
| `plan` | Keep | `src/mcp` | 7 | 3 |
| `policy` | Keep | CLI only | 2 | 3 |
| `prompt` | Keep | CLI only | 2 | 4 |
| `proof` | Keep | CLI only | 3 | 6 |
| `receipt` | Keep | `plugins/claude`, `plugins/codex`, `skills/offing` | 8 | 5 |
| `release-gate` | Keep | `.github/scripts` | 4 | 2 |
| `renovate-preset` | Keep | CLI only | 3 | 4 |
| `report-issue` | Keep | CLI only | 5 | 4 |
| `rollback-readiness` | Keep | CLI only | 3 | 1 |
| `rollup` | Keep | `.github/workflows`, `templates/rollup` | 6 | 5 |
| `rules` | Keep | CLI only | 5 | 4 |
| `sbom` | Keep | `.github/workflows` | 3 | 3 |
| `scan` | Keep | `.github/scripts`, `.github/workflows`, `.pre-commit-hooks.yaml`, `extensions/vscode` and 11 more | 85 | 77 |
| `setup` | Keep | CLI only | 4 | 7 |
| `status-card` | Remove | CLI only | 2 | 1 |
| `timelapse` | Remove | CLI only | 2 | 3 |
| `upgrade` | Keep | `action.yml`, `src/action-commands.ts`, `src/action-upgrade.ts`, `templates/workflows` | 3 | 7 |
| `upgrade-check` | Keep | `src/mcp` | 9 | 3 |
| `usage` | Keep | CLI only | 2 | 3 |
| `verify` | Keep | `src/action-autopilot.ts` | 4 | 6 |
| `watch` | Keep | CLI only | 3 | 7 |
| `wrapped` | Remove | CLI only | 2 | 3 |
