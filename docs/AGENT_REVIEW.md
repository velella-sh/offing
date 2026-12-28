---
title: Inline lifecycle reviews for coding agents
---

# Inline lifecycle reviews for coding agents

Copy the [same-repository review workflow](https://github.com/velella-sh/offing/blob/main/templates/workflows/offing-agent-review.yml) into `.github/workflows/` and pin a released Offing Action commit that supports `agent-review`, and add `{"action": {"agent-review": true}}` to `.offing.json`. The workflow runs in diff mode and grants `contents: read` and `pull-requests: write` for non-draft pull requests from the same repository. Offing checks the PR's agent provenance before posting on added or changed lines. [Action inputs and permissions](spec/action/v1.md)

The default `review-event` setting, `comment`, gives an informational GitHub review. Set `pr-comment: true` to also post a separate summary. The summary counts the findings and points to any inline entries without repeating their details. With `review-event: request-changes`, the review can request changes. [Fork review setup](GITHUB_ACTION.md#reviews-for-fork-pull-requests)

## Hosted example

A sandbox pull request with a Codex-authored change added `request@2.88.2` to `package.json`. Offing recognized the same-repository `codex/` branch prefix. The hosted `acc-ai-pr-review` workflow built the Action from Offing commit `4a7f627c65ba4c420ab54bbafd4426a1e0998b7f` and ran it against the sandbox PR. GitHub recorded one informational review from `github-actions[bot]`. Its inline comment on the added line 5 named the deprecation, recommended native `fetch` or a maintained HTTP client, and linked the npm evidence. The separate summary counted one introduced finding and pointed to the inline review. [Offing source commit](https://github.com/velella-sh/offing/commit/4a7f627c65ba4c420ab54bbafd4426a1e0998b7f)

![GitHub Actions bot explaining the request deprecation on the added line 5 in package.json](assets/agent-review/hosted-inline-review.png)

The sandbox example and run require repository access. This check covered the pinned source build. Published-Action acceptance is tracked in the review epic. [Sandbox pull request](https://github.com/velella-sh/offing-review-sandbox/pull/1) · [Hosted run](https://github.com/velella-sh/offing-review-sandbox/actions/runs/47512985290) · [Release acceptance](https://github.com/velella-sh/offing/issues/384)
