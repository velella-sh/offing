# Portable CI gate v1

The CI gate compares committed repository snapshots using the same evaluator
in local CI, GitHub Actions, and GitLab CI. It uses the checked commit's
`.offing.json`, any configured baseline, and the active Ebb data version.
The [decision schema](../../../../schemas/ci-decision.v1.schema.json) records
the policy mode and threshold, coverage, policy digest, commit scope, Ebb
data version, and stable finding fingerprints.

## Generic CI

Pass full commit IDs. Check out the repository with both commits available and
run from its root. The same command works from Azure Pipelines, Jenkins,
CircleCI, Bitbucket Pipelines and Buildkite.

```sh
offing scan . --ci --json --base "$BASE_SHA" --head "$HEAD_SHA"
```

Flags include `--ci-mode observe|protect|enforce`, `--fail-on <severity>`,
`--today <YYYY-MM-DD>`, `--data-version <version>`, and
`--code-quality-report <file>`. The gate rejects classic scan inputs such as
`--image`, `--sbom`, and `--package`. Use a separate classic scan for those
subjects. For a full committed snapshot, use `--ci-full` without `--base`.
Protect still requires a base.

`--ci-incremental` is an opt-in CLI flag that scans only what a change reaches
in the GitHub Actions graph, and otherwise evaluates in full and says why in the
decision's `incremental` property. See
[decision 0147](../../../decisions/0147-incremental-ci-evaluation.md).

## GitHub Actions and GitLab CI

Set `mode: ci` and optionally `ci-mode: observe|protect|enforce` on a GitHub
Action version that includes the gate. Subscribe to `pull_request`,
`merge_group` and `push` as applicable. Give the job read access to contents
and make both commits available during checkout. The Action writes a job
summary, exposes `ci-decision-path`, and uploads the decision even on policy
failure.

Set `ci_mode: protect` (or `observe` or `enforce`) on the
[GitLab Component](../../../../templates/offing.yml) and pin its `version` to an
Offing package that includes the gate. Set `git_depth: "0"` when full history is
needed. The component retains the decision and uploads Code Quality from the
same evaluation. Enable merge request pipelines in the consumer repository's
root workflow rules for those events.

| Event | Base | Head |
| --- | --- | --- |
| GitHub pull request or fork | Event base SHA | Event head SHA |
| GitHub merge group | Group base SHA | Group head SHA |
| GitHub push | Before SHA | After SHA |
| GitLab detached MR | MR diff base SHA | Pipeline commit SHA |
| GitLab merged result | Pipeline base SHA, or target branch SHA when unavailable | Synthetic merge commit SHA |
| GitLab merge train | Target branch SHA | Combined merge train commit SHA |
| GitLab push | Before SHA | Pipeline commit SHA |

Merge groups and trains cover the combined changes. Pushes compare the two
event snapshots even when the update was forced. A deleted ref or missing,
zero or unavailable commit has an explicit reason. A conflicting explicit
and provider ref is an error. For bounded origin fetches, opt in with
`--ci-fetch-depth <1–100>`, GitHub input `ci-fetch-depth`, or GitLab input
`ci_fetch_depth`. The gate requests only missing commit IDs and applies a
15-second timeout to each request.

## Status and exit

| Result | Exit | Meaning |
| --- | --- | --- |
| `pass` | 0 | Protect or Enforce found no blocking result in scope. |
| `report-only` | 0 | Observe evaluated the inputs and reported the result. |
| `policy-fail` | 1 | Protect found a qualifying new finding or Enforce found a qualifying violation. |
| `inconclusive` | 3 | The requested comparison could not be established or coverage could not establish a result. |
| `error` | 5 | The gate could not evaluate valid inputs. |

Protect is the default. It evaluates findings introduced by the comparison.
Enforce also checks existing findings. Observe reports the evaluation without
blocking on findings. A missing comparison still returns an inconclusive
decision in all three modes. The default severity threshold is high, overridden
by the committed config or an explicit severity input. Enforce accepts
`--fail-on none` to apply configured rules without a severity threshold.

Run the [conformance procedure](conformance.md) to verify an installed package.
