import { DiffError, git } from "../diff.js";
import type { UpgradeOccurrence } from "../upgrade-completeness/scope.js";
import { evidenceRef, scopeKey } from "../upgrade-completeness/scope.js";
import { immutableCommit } from "./refs.js";
import type { MergeRefs } from "./refs.js";

type ClaimedRefs = Exclude<MergeRefs, { kind: "unknown" }>;

export type VerifiedResult = { status: "verified"; refs: ClaimedRefs } | { status: "unknown"; reason: string };

export function resolveComparisonCommit(root: string, ref: string): string {
  return git(root, ["rev-parse", "--verify", "--end-of-options", `${ref}^{commit}`])
    .toString()
    .trim();
}

function validRelationships(root: string, refs: ClaimedRefs): boolean {
  if (refs.kind === "merge-group") {
    if (refs.destination === refs.result) return false;
    git(root, ["merge-base", "--is-ancestor", refs.destination, refs.result]);
    return true;
  }
  const parents = git(root, ["show", "-s", "--format=%P", refs.result, "--"]).toString().trim().split(" ");
  if (parents.length !== 2 || parents[0] !== refs.destination || parents[1] !== refs.source.head) return false;
  const bases = git(root, ["merge-base", "--all", refs.destination, refs.source.head]).toString().trim();
  return bases === refs.source.base;
}

export function verifyResultTree(root: string, refs: MergeRefs): VerifiedResult {
  if (refs.kind === "unknown") return { status: "unknown", reason: refs.reason };
  const objects = [
    refs.destination,
    refs.result,
    ...(refs.kind === "pull-request" ? [refs.source.base, refs.source.head] : []),
  ];
  try {
    for (const sha of objects) {
      if (!immutableCommit(sha) || resolveComparisonCommit(root, sha) !== sha) {
        return { status: "unknown", reason: "invalid-result-object" };
      }
    }
  } catch (error) {
    if (error instanceof DiffError) return { status: "unknown", reason: "result-object-unavailable" };
    throw error;
  }
  try {
    if (validRelationships(root, refs)) return { status: "verified", refs };
  } catch (error) {
    if (!(error instanceof DiffError)) throw error;
  }
  return { status: "unknown", reason: "unverified-result-relationship" };
}

function signature(occurrence: UpgradeOccurrence): string {
  return JSON.stringify([scopeKey(occurrence), occurrence.slot, occurrence.declared, evidenceRef(occurrence)]);
}

export function destinationOnly(
  original: readonly UpgradeOccurrence[],
  destination: readonly UpgradeOccurrence[],
  result: readonly UpgradeOccurrence[],
): UpgradeOccurrence[] {
  const before = new Set(original.map(signature));
  const upstream = new Set(destination.map(signature));
  const seen = new Set<string>();
  return result.filter((occurrence) => {
    const key = signature(occurrence);
    if (!upstream.has(key) || before.has(key) || seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}
