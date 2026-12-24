# 0120. Merge confidence signals on fix pull requests

## Context

A reviewer of a fix pull request sees the evidence and the verification, but not how old or widely used the target
version is, or how often the same migration worked elsewhere ([#1527](https://github.com/velella-sh/offing/issues/1527)).

## Decision

The body and workflow artifact carry a new `offing.merge-confidence.v1` document
([specification](../spec/merge-confidence/v1.md)). Age and adoption come from the release table in the bundled Ebb
package, so publication stays offline. The success rate counts only the reviewed public receipts in
`src/public-receipts.ts`, and no rate is given below 5 receipts. The signals never gate a merge.

## Consequences

Ebb's table covers few packages and no receipt is published yet, so most signals read "not enough data". Coverage
grows with Ebb releases and reviewed receipt entries. No existing schema changes.
