import type { ReviewedUpgrade, UpgradeEvidence } from "../upgrade-completeness/review.js";
import { scopeKey, type UpgradeGroup } from "../upgrade-completeness/scope.js";

/** Only a caller that already has trusted host metadata supplies related proposals. */
export interface RelatedProposal {
  number: number;
  upgrade: UpgradeGroup;
  paths: readonly string[];
}

interface CompanionGroup {
  upgrade: ReviewedUpgrade;
  paths: readonly string[];
  overlap: readonly number[];
  exceptions: readonly string[];
}

function transitionKey(group: UpgradeGroup): string {
  return JSON.stringify([scopeKey(group), group.basis, group.from, group.to]);
}

function unique<T>(values: readonly T[], compare?: (a: T, b: T) => number): T[] {
  return [...new Set(values)].sort(compare);
}

export function companionGroups(
  upgrades: readonly ReviewedUpgrade[],
  proposals: readonly RelatedProposal[] = [],
  exceptions: readonly UpgradeEvidence["head"][] = [],
): CompanionGroup[] {
  return upgrades.map((upgrade) => {
    const paths = unique(upgrade.evidence.map(({ head }) => head.location.path));
    const key = transitionKey(upgrade);
    const overlap = proposals
      .filter(
        (proposal) =>
          Number.isSafeInteger(proposal.number) &&
          proposal.number > 0 &&
          transitionKey(proposal.upgrade) === key &&
          proposal.paths.some((path) => paths.includes(path)),
      )
      .map(({ number }) => number);
    const excluded = exceptions
      .filter((entry) => entry.exception && scopeKey(entry) === scopeKey(upgrade))
      .map(({ location, exception }) => `${location.path}:${location.line} (${exception})`);
    return { upgrade, paths, overlap: unique(overlap, (a, b) => a - b), exceptions: unique(excluded) };
  });
}
