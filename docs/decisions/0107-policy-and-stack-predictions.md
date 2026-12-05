# 0107 Use labeled predictions in policy and stack context

Status: Accepted

## Context

Ebb models end dates for some observed runtime lines. Forecast v1 and
Release Gate already communicate these estimates separately from announced dates.

## Decision

An ordinary repository policy rule can include estimates with
`minimum-prediction-confidence`. Existing date and scope filters and exceptions
apply. Estimates lack severity, so severity thresholds retain their reviewed
evidence semantics. The scan reports a qualifying estimate as a labeled policy
violation and omits it from lifecycle findings. Release Gate remains advisory
for predictions.

Stack context attaches an optional `predicted` date, interval, and confidence
to an otherwise undated runtime pin when the evidence fits its existing
budget. The startup summary labels the estimate, and reviewed status, end
dates and supported lines retain their existing meaning. Historical data
pins omit estimates that were unavailable on the reference day.

## Checks

Tests exercise the bundled Go estimate at several confidence thresholds, with
path scopes, exceptions and a date before publication. Stack context tests
check the announced fields, model interval and token budget.
