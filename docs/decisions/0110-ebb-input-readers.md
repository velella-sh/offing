# 0110 — Read SBOMs and installed lifecycle declarations with Ebb

Status: accepted

## Decision

Use Ebb 0.2.4 to discover CycloneDX and SPDX components and their JSON Pointers. Add SPDX 3.0 JSON-LD to the existing scan, release-gate and attestation paths. Keep Syft JSON and SPDX 2.3 compatibility, including multiple PURL references in old documents.

Delegate matching of installed `cle.json` and `openeox.json` declarations to Ebb. Offing keeps the local evidence URLs, existing CLE finding identity and severity, and the installed-package traversal. The OpenEoX input is a local, PURL-identified and VERS-scoped Ebb envelope; this supersedes the prohibition on local OpenEoX reads in [decision 0017](0017-openeox-ingestion.md). It does not introduce an importer, network access, or inference from vendor product names.

Enrichment writes Ebb predictions. The release gate treats predictions as advisory and accepts the old labels during the 0.1.3 transition; a valid Ebb prediction takes precedence over a legacy property. Attestation stays tied to checked rules from the active data snapshot.

## Verification

The packaged release-gate conformance runner checks all three SBOM formats for pointer fidelity, Ebb enrichment, attestation and advisory gate decisions, plus a local CLE scan. Focused tests cover preserved legacy reads and installed OpenEoX matching.
