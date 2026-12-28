# 0130. Scan output lists CI jobs with their break date

Status: accepted
Date: 2026-12-28

## Context

Findings carry deadlines, but they are not grouped by CI job, so a reader cannot say which job breaks first.

## Decision

`offing scan` adds an optional `jobs` array to its report (`offing.scan.v1`, additive): one entry per GitHub Actions
job with `path`, `job`, `line`, `state` (`broken`, `dated`, or `undated`), `date`, `reason`, `source`, and the
`cause` finding. A job takes the earliest deadline among the findings on its own lines and on the workflow `env`
values it names. Text and HTML draw the same list as a timeline.

The list is left out under `--only` and `--exclude`, which would make a job look undated. It is built in the CLI, not
in the engine, so other hosts of the scan result are unchanged.
