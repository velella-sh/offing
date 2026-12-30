# 0151: Declare purchased support in .offing.json

Date: 2026-12-30

## Context

Paid support such as Ubuntu Pro moves a package's end date, but only for those who bought it.

## Decision

`.offing.json` gains an optional `support` array. Each entry has a `provider`, an `entitlement` (`active`, `inactive`, `unknown`), and optionally `plan`, `distribution` and `release`: the fields of Ebb's SupportContext that a user decides. The rest of the context is read from the repository. Only an `active` entry changes a result, and the finding then carries `support`.

It applies after detection, as `kubeVersion` does, so a changed declaration never meets a cached result. Package coverage comes from Ebb's `managed-service` and `commercial` claims. Image coverage comes from the `end-of-extended-support` rule of the release: `ubuntu-pro` with plan `esm-legacy`, or `debian-elts`. Debian LTS needs no declaration, because Ebb's Debian dates already include it.

## Consequences

The key is additive to `schemas/config.v1.schema.json`, and `support` is additive to the finding and scan schemas. A scan of an image or an SBOM outside a repository has no `.offing.json` and applies none.
