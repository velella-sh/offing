# 0109 Use the Ebb Lifecycle Format for SBOM enrichment

Status: Accepted

## Context

Ebb 0.2.2 exports an offline SBOM enrichment API for the formats Offing supports. Offing previously produced its own lifecycle evidence profile under decision 0051 and added advisory predictions under decision 0094.

## Decision

Use Ebb for all `offing sbom enrich` output. This supersedes decision 0051 for new output and the SBOM producer portion of decision 0094. Keep the command, data pin, input formats, and stdout behavior. Build a scoped Ebb instance from Offing's verified and normalized historical data when the current Ebb reader cannot load that registry.

The [Ebb Lifecycle Format](https://velella.sh/ebb/spec/mapping/#sbom-lifecycle-profile) defines lifecycle evidence and when to write a milestone. Consumers of the original Offing profile can use its historical documentation and checker. Ebb preserves existing advisory annotations. Offing continues to produce SARIF predictions and the release gate still reads supplied predictions.

## Checks

The packaged CLI must produce the same CycloneDX and SPDX documents as Ebb and preserve the input file. A historical pin test verifies that enrichment uses the pinned evidence.
