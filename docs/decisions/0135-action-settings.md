---
title: Move most Action inputs to `.offing.json`
---

# 0135. Move most Action inputs to `.offing.json`

The Action keeps 19 inputs for what a run scans, how it gates, which jobs write,
and the token. Other settings are keys of a new optional `action` object in
`offing.config.v1`, named as the former inputs. Unknown keys are rejected.

`kube-version`, `auto-merge` and `policy` use the existing `kubeVersion`,
`autoMerge` and `policy`/`extends` keys. `image-pull`, `sarif`, `upload-report`,
`report-name`, `why-red-log`, `attribution` and the four `autopilot-*` caps are
removed. There is no deprecation period because the Action has no external users.

A pull request runs with its own copy of the file. Settings that open pull
requests therefore still need an input (`fix-pr`, `autopilot`, `actions-rescue`)
or a workflow that does not run on pull request code.
