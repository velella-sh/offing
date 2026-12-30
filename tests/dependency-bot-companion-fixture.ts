import type { UpgradeOccurrence } from "../src/upgrade-completeness/scope.js";

export function occurrence(identity: string, declared: string, path: string): UpgradeOccurrence {
  return {
    identity,
    declared,
    location: { path, line: 7 },
    ecosystem: "actions",
    workspace: ".",
    slot: path,
    source: "workflow",
  };
}
