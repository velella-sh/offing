import type { UpgradeOccurrence } from "../upgrade-completeness/scope.js";
import { reviewUpgrades } from "../upgrade-completeness/review.js";
import { destinationOnly } from "./trees.js";
import type { VerifiedResult } from "./trees.js";

export type ReadOccurrences = (sha: string) => Promise<readonly UpgradeOccurrence[]>;

export async function reviewMergeResult(verified: VerifiedResult, read: ReadOccurrences) {
  if (verified.status === "unknown") return verified;
  const { refs } = verified;
  const [destination, result] = await Promise.all([read(refs.destination), read(refs.result)]);
  const groups = reviewUpgrades(destination, result);
  if (refs.kind === "merge-group") {
    return { status: "reviewed" as const, refs, attribution: "group" as const, groups, destinationOnly: [] };
  }
  const [original, head] = await Promise.all([read(refs.source.base), read(refs.source.head)]);
  return {
    status: "reviewed" as const,
    refs,
    attribution: "pull-request" as const,
    original: reviewUpgrades(original, head),
    groups,
    destinationOnly: destinationOnly(original, destination, result),
  };
}
