# 0091 Surface Ebb estimates in forecast horizons

Status: Accepted

## Context

Decision 0073 added a Forecast v1 prediction representation for numerical
confidence. The released Ebb prediction API supplies empirical confidence
labels and can supply estimates on runtime lines without a current scan finding.

## Decision

Use repository runtime declarations to query Ebb's installed prediction API.
Preserve the model's confidence labels, dates, evidence URLs and version.
Forecast v1 accepts those labels alongside its existing numeric confidence
form. The producer emits a prediction in the top-level list and in the
optional list for the corresponding horizon, based on the modeled date.
Announced event arrays and counts retain their current meaning. Omit empty
prediction lists and exclude models published after the forecast reference
date. CLI text and timeline display the estimate, range and confidence.

The existing SBOM interchange and release-gate contracts retain their
numeric confidence representation.

## Checks

A forecast over versioned runtime declarations exercises the installed Ebb
model, validates the CLI JSON against Forecast v1 and checks text and
timeline output. Existing Forecast v1 vectors still validate numeric confidence.
