# 0112. Use the scan result for image inventory and lifecycle findings

Status: Accepted

Add optional `image` metadata to `offing.scan.v1`: the input target and its observed OS, runtimes, and package versions, with their locations and Ebb statuses. Existing scan fields, Ebb data provenance, reporters, and severity gates still apply. The inventory records raw Ebb answers for the observed versions; selections, date projection and suppressions operate on findings.

The MCP tools advertising the shared scan schema also advertise this optional field. Their existing repository and SBOM results omit it.

Docker is used only to acquire a `docker image save` archive from a reference. A pull requires explicit opt-in. The archive reader inventories the layered filesystem without extracting it to the host or executing contents. OS identity comes from the saved filesystem instead of a tag-based lineage inference; both image scan and lineage use the shared image-reference parser and Ebb lifecycle data.

Action findings use image-relative locations, so repository file annotations are suppressed. SARIF uses `offing-image` to keep image findings separate from repository scans.
