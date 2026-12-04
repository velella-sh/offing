# 0094 Exchange advisory Ebb predictions

Status: Accepted

## Context

Decision 0091 preserves Ebb's empirical confidence labels in Forecast v1.
Decision 0085 defines independent release-gate warnings for prediction
annotations with numeric confidence. The predicted EOL v1 profile specifies
additive properties for SARIF and lifecycle SBOMs.

## Decision

Use the reviewed Ebb estimates for repository SARIF and release decisions.
The SARIF run property holds predictions separately from scan results.
CycloneDX and SPDX enrichment label the same evidence with the exact
component PURL and keep lifecycle milestones separate. The SPDX annotations
record their actual creation time. Existing identical annotations are reused.

The release-gate schema accepts Ebb's categorical confidence alongside
numeric scores. Repository decisions and annotated CycloneDX and SPDX 2.3
inputs treat estimates as advisory warnings, including in strict no-data
mode. Independently missing evidence and announced deadlines retain their
existing gate rules. Historical signed bundles cannot add estimates from a
later date.

## Checks

A real released Ebb estimate flows through the CLI into SARIF, all
three SBOM formats and release-gate warnings. Existing profile vectors
continue to check the numeric confidence form and announced milestones.
