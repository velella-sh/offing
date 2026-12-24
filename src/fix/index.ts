import { cooldownDays, cooldownNote } from "../cooldown.js";
import type { ScanResult } from "../domain.js";
import { composePatches, labelPatch } from "./codemods/shared/edits.js";
import { fixers } from "./registry.generated.js";
import type { FilePatch, FixPlan, Fixer, FixerPatch, FixRefusal, Refuse } from "./types.js";

export type { FilePatch, FixPlan, FixRefusal, Fixer, FixerPatch } from "./types.js";
export * from "./registry.generated.js";
export { renderPatches } from "./render-patches.js";

/**
 * Plans every fixer and returns its patches and refusals in file order. Compatible edits can share one patch labeled
 * with the first contributing fixer. Both lists are deterministic.
 */
export async function planFixReport(result: ScanResult, available: Fixer[] = fixers): Promise<FixPlan> {
  const patches: FixerPatch[] = [];
  const refusals: FixRefusal[] = [];
  for (const fixer of available) {
    const refuse: Refuse = (finding, reason) => {
      refusals.push({
        fixer: fixer.id,
        findingId: finding.id,
        ruleId: finding.ruleId,
        path: finding.location.path,
        ...(finding.location.line === undefined ? {} : { line: finding.location.line }),
        reason,
      });
    };
    for (const patch of await fixer.plan(result, refuse)) patches.push(labelPatch(patch, fixer.id));
  }
  patches.sort((a, b) => a.path.localeCompare(b.path));
  refusals.sort(
    (a, b) =>
      a.path.localeCompare(b.path) ||
      (a.line ?? 0) - (b.line ?? 0) ||
      a.findingId.localeCompare(b.findingId) ||
      a.fixer.localeCompare(b.fixer) ||
      a.reason.localeCompare(b.reason),
  );
  const days = await cooldownDays(result.root);
  const day = result.asOf ?? result.scannedAt.slice(0, 10);
  return { patches: composePatches(patches), refusals, ...(days === 0 ? {} : { note: cooldownNote(days, day) }) };
}

/** Plans every fixer over a scan and returns the patches ordered by file, then fixer. */
export async function planFixes(result: ScanResult, available: Fixer[] = fixers): Promise<FilePatch[]> {
  return (await planFixReport(result, available)).patches.map(({ path, diff }) => ({ path, diff }));
}
