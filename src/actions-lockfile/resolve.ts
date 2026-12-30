import { SHA_PATTERN } from "../detectors/github-actions-reference.js";
import type { UpgradeOccurrence } from "../upgrade-completeness/scope.js";
import { canonicalPin, lockfilePath } from "./reader.js";
import type { ActionsLockfile } from "./reader.js";

export function resolveActionLock(occurrence: UpgradeOccurrence, lock: ActionsLockfile): UpgradeOccurrence {
  if (occurrence.ecosystem !== "actions") return occurrence;
  const { declared, identity, location, via } = occurrence;
  const fullPin = SHA_PATTERN.test(declared);
  const literal = occurrence;
  // Called reusable workflows own their dependency coverage, as do mutable local ./ composites.
  if (identity.includes("/.github/workflows/")) return literal;
  if (via?.some((part) => part.startsWith("./"))) return literal;
  if (lock.status === "missing") return literal;
  if (lock.status !== "parsed") return fullPin ? literal : { ...occurrence, unresolved: "missing-evidence" };
  const workflow = via?.[0] ?? location.path;
  const enrollment = lock.workflows.get(workflow);
  if (!enrollment) return literal;
  const repository = identity.split("/").slice(0, 2).join("/");
  const pin = canonicalPin(`${repository}@${declared}`);
  const entry = pin && enrollment.has(pin) ? lock.dependencies.get(pin) : undefined;
  if (!entry || (fullPin && entry.commit !== declared.toLowerCase())) {
    return { ...occurrence, unresolved: "missing-evidence" };
  }
  return {
    ...occurrence,
    effective: entry.commit,
    lock: { path: lockfilePath, line: entry.line, workflow, edge: via ? "indirect" : "direct" },
  };
}
