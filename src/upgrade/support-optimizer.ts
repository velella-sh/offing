import { bundledCompatibilityTables } from "@velella/ebb/compat";

import { isNonEmptyList } from "./engine-util.js";
import { buildComponents } from "./support-components.js";
import { pruneCandidates } from "./support-prune.js";
import { evidenceIncomplete, reasonOf, sortConflicts, sortUnknown, statusOf } from "./support-report.js";
import { compileRows } from "./support-rows.js";
import { searchTuples } from "./support-search.js";
import { requireDate } from "./support-windows.js";

export type * from "./support-types.js";
import type {
  SupportOptimizerOptions,
  SupportOptimizerUnknown,
  SupportOptimizerConflict,
  SupportOptimizerResult,
} from "./support-types.js";

const DEFAULT_MAX_STATES = 10_000;

function requireQuery(options: SupportOptimizerOptions): void {
  if (!options || typeof options !== "object") throw new TypeError("optimizeSupport requires an options object.");
  if (!isNonEmptyList(options.components)) {
    throw new TypeError("optimizeSupport requires at least one component in options.components.");
  }
  if (!Number.isSafeInteger(options.minDays) || options.minDays < 0) {
    throw new RangeError("options.minDays must be a non-negative integer.");
  }
}

/** Applies the defaults and rejects values outside the documented domain. */
function resolveQuery(options: SupportOptimizerOptions) {
  requireQuery(options);
  const maxStates = options.maxStates ?? DEFAULT_MAX_STATES;
  if (!Number.isSafeInteger(maxStates) || maxStates < 1) {
    throw new RangeError("options.maxStates must be a positive integer.");
  }
  const asOf = options.asOf ?? new Date().toISOString().slice(0, 10);
  requireDate(asOf, "options.asOf");
  const observedAt = options.observedAt ?? null;
  if (observedAt !== null) requireDate(observedAt, "options.observedAt");
  const evidence = options.evidence ?? "all";
  if (!["all", "documented", "declared"].includes(evidence)) {
    throw new TypeError('options.evidence must be "all", "documented" or "declared".');
  }
  const scope = options.scope ?? "runtime";
  if (typeof scope !== "string" || scope.trim() === "") {
    throw new TypeError("options.scope must be a non-empty string.");
  }
  const ltsOnly = options.ltsOnly === true;
  return { asOf, minDays: options.minDays, ltsOnly, maxStates, evidence, scope, observedAt };
}

/**
 * Ranks compatible version tuples from the supplied published-version domain by guaranteed
 * continuous documented support from `asOf`. Candidate support comes from explicit inclusive
 * windows or `pick-version` release lines; compatibility comes from `compat` rows with AND inside
 * a row and OR across alternatives. Incomplete evidence or an exhausted state budget returns
 * `complete: false`. Queries stay offline and never read the network.
 */
export function optimizeSupport(options: SupportOptimizerOptions): SupportOptimizerResult {
  const query = resolveQuery(options);
  const rows = compileRows(options.tables ?? bundledCompatibilityTables(), query);
  const unknown: SupportOptimizerUnknown[] = [];
  const conflicts: SupportOptimizerConflict[] = [];
  const { byPurl, normalized } = buildComponents(options.components, {
    ...query,
    rules: options.rules,
    bySubject: rows.bySubject,
    unknown,
  });
  pruneCandidates({ byPurl, rows, unknown, conflicts });
  const { ranked, visitedStates, exhausted } = searchTuples({ byPurl, rows, ...query });

  const top = ranked[0];
  const best = top && top.guaranteedDays >= query.minDays ? top : null;
  const sortedUnknown = sortUnknown(unknown);
  const sortedConflicts = sortConflicts(conflicts);
  const incomplete = evidenceIncomplete(sortedUnknown, sortedConflicts);
  const verdict = { ...query, best, top, exhausted, incomplete };
  return {
    schemaVersion: "offing.support-optimizer.v1",
    query: { ...query, components: normalized },
    status: statusOf(verdict),
    reason: reasonOf(verdict),
    complete: !exhausted && !incomplete,
    best,
    ranked,
    unknown: sortedUnknown,
    conflicts: sortedConflicts,
    visitedStates,
  };
}
