# 0133: Declare self-hosted runner labels

Date: 2026-12-28

## Context

A self-hosted runner can carry any label, including a GitHub-hosted one such as `ubuntu-20.04`. Offing read such a label as a GitHub image and reported its retirement.

## Decision

`.offing.json` gains an optional `selfHostedLabels` array. A job whose `runs-on` always asks for one of these labels, or for `self-hosted`, is not judged: no finding and no unclassified entry. A matrix that only sometimes names one keeps its other labels. Labels match without regard to case, as GitHub matches them.

The declared labels filter findings after detection, as `kubeVersion` does, so a configuration change never meets a cached detector result.

## Consequences

The key is additive to `schemas/config.v1.schema.json`. A `self-hosted` job naming a retired label was unclassified before and is now absent. A fleet scan that checks out no `.offing.json` does not see the key.
