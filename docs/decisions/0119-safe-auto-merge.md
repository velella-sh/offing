# 0119: Auto-merge only through GitHub, only for verified fix pull requests

## Context

The fix pull request carries a before and after receipt, but nothing acts on it. Users want safe changes merged
without a click. `.offing.json` and the Action input are public contracts.

## Decision

`autoMerge` in `.offing.json` and the `auto-merge` input hold an allow list of fixer ids. Both default to off.
Offing turns on GitHub's auto-merge and never calls the merge endpoint. It does so only when all of these hold:

- the receipt this run built names both commits, resolves a finding and has the verdict `passed`;
- every fixer behind the change is in the list;
- the base branch requires at least one status check, which is how "green tests" is enforced;
- the run is inside `pullRequests.window`, when one is set;
- GitHub accepts the request for exactly the pushed commit.

Auto-merge that is already on is turned off before the branch is replaced. Any missing answer leaves it off.

## Consequences

The schema change is additive. Older releases reject a config that uses the new key. Offing does not run the
tests itself; a check that is not required does not stop a merge.
