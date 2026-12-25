// Removes candidates no compatibility row can admit, before the tuple search.
import { rangeMatches } from "./engine-util.js";
import type { ComponentEntry } from "./support-components.js";
import type { SupportOptimizerConflict, SupportOptimizerUnknown } from "./support-optimizer.js";
import { applicableRows, type ActiveRow, type CompiledRequirement, type CompiledRows } from "./support-rows.js";
import type { Candidate } from "./support-windows.js";

export interface PruneContext {
  readonly byPurl: ReadonlyMap<string, ComponentEntry>;
  readonly rows: CompiledRows;
  readonly unknown: SupportOptimizerUnknown[];
  readonly conflicts: SupportOptimizerConflict[];
}

interface RequirementIssue {
  readonly kind: "missing-counterpart" | "contradictory-row";
  readonly relatedPurl: string;
  readonly detail: string;
}

/** Drop subject versions that have table rows for the package but no active covering row. */
function dropUncovered(context: PruneContext, entry: ComponentEntry): void {
  if (!context.rows.tableSubjects.has(entry.purl)) return;
  const remaining = entry.domain.filter((candidate) => {
    if (applicableRows(context.rows.bySubject, entry.purl, candidate.version).length > 0) return true;
    const detail = `No active compatibility row covers ${entry.purl}@${candidate.version}.`;
    context.unknown.push({ purl: entry.purl, version: candidate.version, reason: "missing-row", detail });
    context.conflicts.push({
      purl: entry.purl,
      version: candidate.version,
      kind: "missing-row",
      relatedPurl: null,
      detail,
    });
    return false;
  });
  entry.domain.splice(0, entry.domain.length, ...remaining);
}

function requirementIssue(
  context: PruneContext,
  row: ActiveRow,
  requirement: CompiledRequirement,
): RequirementIssue | undefined {
  const relatedPurl = requirement.purl;
  const needs = `Row ${row.id} requires ${requirement.purl} ${requirement.vers}`;
  const target = context.byPurl.get(requirement.purl);
  if (!target) {
    const detail = `${needs}, which is not in the supplied component domain.`;
    return { kind: "missing-counterpart", relatedPurl, detail };
  }
  if (target.domain.some((candidate) => rangeMatches(requirement.range, candidate.version))) return undefined;
  return { kind: "contradictory-row", relatedPurl, detail: `${needs}, but no remaining candidate satisfies it.` };
}

/** A candidate survives when it has no rows, or some row alternative has admissible counterparts. */
function survives(context: PruneContext, candidate: Candidate): boolean {
  const { purl, version } = candidate;
  const rows = applicableRows(context.rows.bySubject, purl, version);
  if (rows.length === 0) return true;
  const issues = rows.map((row) =>
    row.requirements
      .map((requirement) => requirementIssue(context, row, requirement))
      .filter((issue): issue is RequirementIssue => issue !== undefined),
  );
  for (const issue of issues.flat()) context.conflicts.push({ purl, version, ...issue });
  if (issues.some((list) => list.length === 0)) return true;
  context.unknown.push({
    purl,
    version,
    reason: "no-admissible-counterpart",
    detail: `No compatibility row alternative admits an admissible counterpart for ${purl}@${version}.`,
  });
  return false;
}

/** One fixed-point pass; reports whether any candidate was removed. */
function prunePass(context: PruneContext): boolean {
  let changed = false;
  for (const entry of context.byPurl.values()) {
    const remaining = entry.domain.filter((candidate) => survives(context, candidate));
    changed ||= remaining.length !== entry.domain.length;
    entry.domain.splice(0, entry.domain.length, ...remaining);
  }
  return changed;
}

export function pruneCandidates(context: PruneContext): void {
  for (const entry of context.byPurl.values()) dropUncovered(context, entry);
  while (prunePass(context));
}
