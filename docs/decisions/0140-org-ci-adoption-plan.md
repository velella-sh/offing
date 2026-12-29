# 0139. Stage GitHub CI adoption against immutable repository bases

Status: accepted

Use the [adoption plan v1](../../schemas/adoption-plan.v1.schema.json) for the read-only Fleet inventory and rollout plan. Each ready proposal carries its repository base and a managed workflow change. Callers refer to a reusable workflow at a full commit SHA. A tag or branch observed while inventorying is resolved once for the scan, and the installation is marked divergent if it relies on a moving reusable reference.

Coverage divides known installations by eligible repositories with known state. Excluded repositories and incomplete topology do not enter that denominator. The blast radius lists observed callers once per template revision.

Execution requires an explicit checkout map and a journal bound to the reviewed plan and that map. The journal stores base and file hashes and records pending writes before applying them. A wave stops when a base moves. Repeating apply with the same journal resumes pending work. Rollback reverses only recorded workflow content that still matches the managed hash. Publishing a template or opening an external pull request requires a separate maintainer action.

The single-repository proposal keeps matching source, Ebb and engine provenance in its evidence. Validation runs against a disposable copy using static checks. A hosted run remains unverified until the provider executes it.

The cross-feature fixture checks the [answer report](../../schemas/answer-check.v1.schema.json) and [session report](../../schemas/session-usage.v1.schema.json). Answer examples are inert scanner input and keep original source lines. Session evidence is opt-in and stores only rule identifiers and the Ebb data version against hashed attribution identifiers inside the local Git directory. Repeated deliveries deduplicate and stale evidence does not count towards current suggestions.
