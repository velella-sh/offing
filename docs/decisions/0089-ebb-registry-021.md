# 0089. Accept Ebb 0.2.1 registry metadata

Status: Accepted

Ebb 0.2.1 adds archive and pointer metadata to evidence, distinguishes active
and extended support milestones, and exposes optional cache and rollback
details. Preserve those fields in Offing's existing v1 JSON reports. The
existing fields and failure reason codes retain their meanings. Published
report categories use the existing end-of-support value for either phase.
Rule reference pages and the data API keep the more specific Ebb event.

Use canonical Package URLs to identify declared npm and Python dependencies.
Keep source-only rules out of manifest matching. For bundled GitHub Actions
SHA resolution, use Ebb's map from the v0.2.1 tag when the npm archive omits it.
Verified data downloads continue to supply their own map.

The fallback map is from [Velella Ebb v0.2.1](https://github.com/velella-sh/ebb/blob/v0.2.1/registry/github-actions-shas.json),
licensed under [CC BY 4.0](https://github.com/velella-sh/ebb/blob/v0.2.1/LICENSE-DATA).
The unchanged file has SHA-256 `0da9ef688994625ae03c0e20c0ad2b86d049a1704133be3b90fe26719a92d7ea`.

For historical signed bundles rejected by the new registry validator, use
Ebb 0.2.0 to verify the original signature, manifest and data. Fill missing
provenance metadata only in the in-memory view of that verified bundle.
The original on-disk bytes, digest, signing identity and selected release
stay intact. Explicit version downloads can use the same historical verifier.
