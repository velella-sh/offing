# 0145: Upgrade review in ref-range diffs

- Status: accepted
- Date: 2026-12-30

## Context

A lifecycle diff alone cannot identify a reference left behind when several occurrences move to another ref. The same transition can appear in workflow YAML, immutable lockfile commits, or scoped runtime declarations. A pull request's current merge result can include occurrences added after the original comparison.

## Decision

`offing diff <base>..<head> --upgrades` adds advisory upgrade evidence to the ordinary diff. With `--json`, validate its `upgradeReview` property against [offing.upgrade-review.v1](../../schemas/upgrade-review.v1.schema.json). The property identifies the immutable commits reviewed. The arguments remain visible in the ordinary diff fields. Group counters partition the result occurrences included in review into updated, remaining and unresolved. Removed and explicitly excepted occurrences are outside the denominator.

Workflow references match on Action identity, including its subpath, and a stable workflow/job/step identity. An inline `# offing: upgrade-exception` on a `uses` declaration excludes that occurrence. Use it when that particular ref is deliberately held back. A matrix exercising multiple literal runtime versions is treated as an intentional split. Node and Python workspace declarations and statically resolved setup inputs are scoped separately per workspace. Ranges and expressions that the parsers cannot resolve stay unknown.

The Actions lockfile provider uses declared YAML and enrolled commit evidence. The workflow consistency report labels reviewable divergence touching the requested comparison, with no lifecycle inference. Read [the lockfile guide](../actions-lockfile.md) for regeneration.

Add `--merge-result` in GitHub Actions to request review of the provider result. On a pull request, pass the original merge-base and PR head as the range. On a merge group, pass the event base and result as the range. Offing checks the provider SHAs against local Git objects and validates their relationship. A merge group is attributed to the group as a whole. Missing or inconsistent evidence returns an unknown result.

## Consequences

The extra review reads local objects and runs without network access. The ordinary diff remains compatible, and policy exits continue to come from introduced lifecycle findings. Ref changes are review evidence even when a release ordering cannot be established.
See [decision 0148](0148-upgrade-verification-evidence.md) for the optional
migration and support verification evidence.
