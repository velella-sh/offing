# 0121: Limit when and how many pull requests open

## Context

Scheduling was only the workflow cron. Nothing capped or grouped the pull requests Offing opens. `.offing.json` is a
published contract.

## Decision

An optional `pullRequests` object holds `window`, `maxOpen` and `groupBy`. The fix pull request, Autopilot and
`offing upgrade` read it from the checkout.

- A limit stops opening or reopening a pull request, before anything is pushed. It never stops a refresh or a close.
- The cap counts the repository's own open pull requests from `offing/` branches. Forks never count.
- The window is checked at publication time and does not cross midnight.
- An ecosystem is a detector id. Splitting runs Autopilot once per detector, so each wave branch keeps a proof of
  exactly its own edits.

## Consequences

The schema change is additive, and behavior without the block is unchanged. Older releases reject a config that uses
the new key. A split Autopilot wave spends its run budget once per ecosystem. Two concurrent jobs can each see room
under the cap and exceed it by one.
