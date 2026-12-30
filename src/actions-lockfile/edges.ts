import type { UpgradeOccurrence } from "../upgrade-completeness/scope.js";
import { canonicalPin, lockfilePath } from "./reader.js";
import type { ActionsLockfile } from "./reader.js";

/** Only walk graph roots independently observed in the workflow or a ref-bound local composite. */
function pinRoots(occurrences: readonly UpgradeOccurrence[]): Map<string, Set<string>> {
  const roots = new Map<string, Set<string>>();
  for (const occurrence of occurrences) {
    if (!occurrence.lock) continue;
    const workflow = occurrence.lock.workflow;
    const repo = occurrence.identity.split("/").slice(0, 2).join("/");
    const key = canonicalPin(`${repo}@${occurrence.declared}`);
    if (!key) continue;
    const pins = roots.get(workflow) ?? new Set<string>();
    pins.add(key);
    roots.set(workflow, pins);
  }
  return roots;
}

function occurrenceFor(
  workflow: string,
  key: string,
  parents: readonly string[],
  commit: string,
  line: number,
): UpgradeOccurrence {
  const separator = key.indexOf("@");
  return {
    ecosystem: "actions",
    identity: key.slice(0, separator),
    workspace: ".",
    slot: JSON.stringify([workflow, "locked-transitive", key]),
    declared: key.slice(separator + 1),
    effective: commit,
    location: { path: lockfilePath, line },
    source: "lockfile",
    via: [workflow, ...parents],
    lock: { path: lockfilePath, line, workflow, edge: "indirect" },
  };
}

export function indirectLockOccurrences(
  lock: ActionsLockfile,
  direct: readonly UpgradeOccurrence[],
): UpgradeOccurrence[] {
  if (lock.status !== "parsed") return [];
  const output: UpgradeOccurrence[] = [];
  for (const [workflow, roots] of pinRoots(direct)) {
    const enrolled = lock.workflows.get(workflow);
    if (!enrolled) continue;
    const queue = [...roots].sort().map((key) => ({ key, parents: [] as string[] }));
    const seen = new Set(roots);
    for (const { key, parents } of queue) {
      const entry = lock.dependencies.get(key);
      if (!entry || !enrolled.has(key)) continue;
      if (parents.length) output.push(occurrenceFor(workflow, key, parents, entry.commit, entry.line));
      if (parents.length >= 10) continue;
      for (const child of entry.uses) {
        if (seen.has(child)) continue;
        seen.add(child);
        queue.push({ key: child, parents: [...parents, key] });
      }
    }
  }
  return output;
}
