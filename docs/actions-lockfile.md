---
title: Review GitHub Actions lockfile changes
description: See which workflow references change when GitHub Actions locks them to a commit.
---

# Review GitHub Actions lockfile changes

Run `offing diff <base>..<head> --upgrades` to review changes to declared refs and GitHub's `.github/workflows/actions.lock` pins. Add `--json` for the YAML and lockfile source locations. A changed commit is evidence of a changed pin. It does not imply a version or lifecycle status.

The review reads v0.0.3 lockfiles and checks enrollment for each workflow. External reusable workflow dependencies belong to the callee's repository. Missing entries in an enrolled workflow are unknown.

Use the official CLI extension to regenerate changes. Install it with `gh extension install github/gh-actions-lock` and run `gh actions-lock` from the repository root. Review the resulting workflow and lockfile diff together. See [GitHub's lockfile instructions](https://docs.github.com/en/actions/how-tos/secure-your-work/lock-workflow-dependencies).
