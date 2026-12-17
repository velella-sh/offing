# 0110 Version the SARIF lifecycle consumer contract

Status: Accepted

## Context

The lifecycle profile in decision 0042 defines evidence and fingerprints. GitHub code scanning additionally uses rule severity and run categories. Removing baseline findings from SARIF also made it impossible to tell an accepted finding from a resolved one in the report.

## Decision

Extend [SARIF profile v1](../spec/sarif/v1.md) additively and identify it as `offing.sarif.v1` under the [stability policy](../STABILITY.md). Map lifecycle severity to GitHub severity bands without changing SARIF levels, rule IDs, or fingerprints. Use stable categories for different scan scopes. Carry accepted findings with external suppressions and leave gate decisions and scan JSON unchanged. Older v1 logs remain valid without the new fields. GitHub ingests accepted suppressions as open alerts, so the Action uploads a separate active-results report; its existing `sarif-path` output retains the complete log.

## Checks

Validate the base SARIF and the standalone lifecycle profile, then compare the emitted severity, categories, and suppressions with GitHub code scanning in a synthetic fixture repository.
