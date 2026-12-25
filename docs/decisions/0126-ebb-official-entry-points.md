# 0126: Import Ebb only from its official entry points

## Context

Ebb 0.3.1 closes its `./*` export. The detector SDK (`src/sdk.ts`) re-exports registry guards from a subpath that
no longer resolves.

## Decision

Offing imports only the entry points Ebb documents. The SDK re-exports the same names from
`@velella/ebb/registry`. `check-ebb-duplication` rejects every other Ebb subpath.

## Consequences

The SDK exports the same names, so detectors need no change. The guards and types now come from Ebb 0.3.1.
