---
title: Version production drift
---

# 0124. Version production drift

`offing drift --inventory <file> --json` and the read-only `production_drift` MCP tool return
`offing.production-drift.v1`: for each service an inventory export names, the version the repository states, the
version running, the gap, the evidence on both sides, and the lifecycle check of the running version. It is a new
document, so `offing.drift.v1` and `offing.inventory.v1` are unchanged.

A service is paired with a repository value only by name: a literal Terraform or CloudFormation declaration, a
Kubernetes manifest with the same kind, name, namespace and image, or, for a Lambda function no source declares,
the one directory named after it. Disagreeing sources and non-literal values are `unknown` with a reason. A wrong
pair is worse than none, because an agent would report an upgrade as deployed or missing when it is not.

The export is untrusted: it is size-bounded, only the importers' known fields are read, and control characters are
removed from names. Nothing calls a cloud or cluster; the user or their workflow produces the export.
