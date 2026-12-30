import { indirectLockOccurrences } from "../actions-lockfile/edges.js";
import type { ActionsLockfile } from "../actions-lockfile/reader.js";
import { resolveActionLock } from "../actions-lockfile/resolve.js";
import { actionOccurrences, localActionCalls } from "../upgrade-completeness/actions.js";
import type { WorkflowSnapshot } from "../upgrade-completeness/actions.js";
import type { UpgradeOccurrence } from "../upgrade-completeness/scope.js";

function compositeOwners(files: readonly WorkflowSnapshot[]): Map<string, string[][]> {
  const paths = new Set(files.map(({ path }) => path));
  const edges = new Map(files.map((file) => [file.path, localActionCalls(file, paths)]));
  const owners = new Map<string, string[][]>();
  for (const { path } of files.filter(({ path }) => path.startsWith(".github/workflows/"))) {
    const queue = [{ path, via: [path] }];
    const visited = new Set([path]);
    for (const current of queue) {
      if (current.via.length > 10) continue;
      for (const call of edges.get(current.path) ?? []) {
        // A reusable workflow scopes its own lockfile coverage.
        if (call.path.startsWith(".github/workflows/") || visited.has(call.path)) continue;
        visited.add(call.path);
        const via = [...current.via, call.ref];
        const list = owners.get(call.path) ?? [];
        list.push(via);
        owners.set(call.path, list);
        queue.push({ path: call.path, via });
      }
    }
  }
  return owners;
}

function resolveOwners(
  occurrence: UpgradeOccurrence,
  lock: ActionsLockfile,
  owners: readonly string[][] | undefined,
): UpgradeOccurrence {
  if (!owners?.length) return resolveActionLock(occurrence, lock);
  const candidates = owners.map((via) => resolveActionLock({ ...occurrence, via }, lock));
  const [first] = candidates;
  if (!first) return occurrence;
  if (
    candidates.some(({ effective, unresolved }) => effective !== first.effective || unresolved !== first.unresolved)
  ) {
    return { ...occurrence, unresolved: "missing-evidence" };
  }
  return first;
}

export function collectWorkflowRefs(files: readonly WorkflowSnapshot[], lock: ActionsLockfile): UpgradeOccurrence[] {
  const owners = compositeOwners(files);
  const found = new Map<string, UpgradeOccurrence>();
  for (const file of files) {
    for (const occurrence of actionOccurrences(file)) {
      const key = JSON.stringify([occurrence.location.path, occurrence.location.line, occurrence.identity]);
      if (!found.has(key)) found.set(key, resolveOwners(occurrence, lock, owners.get(file.path)));
    }
  }
  const direct = [...found.values()];
  return [...direct, ...indirectLockOccurrences(lock, direct)];
}
