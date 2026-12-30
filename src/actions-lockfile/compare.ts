import type { UpgradeOccurrence } from "../upgrade-completeness/scope.js";
import type { ActionsLockfile } from "./reader.js";

export interface LockChange {
  kind: "commit-changed" | "coverage-added" | "coverage-removed";
  workflow: string;
  pin: string;
  base?: UpgradeOccurrence;
  head?: UpgradeOccurrence;
}

function key(entry: UpgradeOccurrence): string {
  return JSON.stringify([entry.workspace, entry.identity, entry.slot, entry.declared]);
}

function actionSlots(input: readonly UpgradeOccurrence[]): Map<string, UpgradeOccurrence[]> {
  const slots = new Map<string, UpgradeOccurrence[]>();
  for (const entry of input) {
    if (entry.ecosystem !== "actions") continue;
    const slot = key(entry);
    const found = slots.get(slot);
    if (found) found.push(entry);
    else slots.set(slot, [entry]);
  }
  return slots;
}

export function compareActionLocks(
  base: readonly UpgradeOccurrence[],
  head: readonly UpgradeOccurrence[],
  locks: { base: ActionsLockfile["status"]; head: ActionsLockfile["status"] },
): LockChange[] {
  if ([locks.base, locks.head].some((status) => status === "invalid" || status === "unsupported")) return [];
  const previous = actionSlots(base);
  const current = actionSlots(head);
  const changes = new Map<string, LockChange>();
  for (const slot of [...current.keys()].sort()) {
    const prior = previous.get(slot);
    const [before] = prior ?? [];
    const entries = current.get(slot) ?? [];
    const [after] = entries;
    if (prior?.length !== 1 || entries.length !== 1 || !before || !after) continue;
    const workflow = after.lock?.workflow ?? before.lock?.workflow;
    if (!workflow) continue;
    const kind = !before.lock
      ? "coverage-added"
      : !after.lock
        ? "coverage-removed"
        : before.effective !== after.effective
          ? "commit-changed"
          : undefined;
    const pin = `${after.identity}@${after.declared}`;
    if (kind) changes.set(JSON.stringify([workflow, pin, kind]), { kind, workflow, pin, base: before, head: after });
  }
  return [...changes.values()];
}
