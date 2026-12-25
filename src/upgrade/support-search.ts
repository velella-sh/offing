// Enumerates compatible tuples within the state budget and ranks them.
import { at, compareText, rangeMatches } from "./engine-util.js";
import type { ComponentEntry } from "./support-components.js";
import type { SupportOptimizerTuple } from "./support-optimizer.js";
import { applicableRows, type CompiledRows } from "./support-rows.js";
import { activeInterval, diffDays, type Candidate, type Interval } from "./support-windows.js";

export interface SearchContext {
  readonly byPurl: ReadonlyMap<string, ComponentEntry>;
  readonly rows: CompiledRows;
  readonly asOf: string;
  readonly maxStates: number;
}

export interface SearchOutcome {
  readonly ranked: SupportOptimizerTuple[];
  readonly visitedStates: number;
  readonly exhausted: boolean;
}

function compatibleTuple(rows: CompiledRows, selections: readonly Candidate[]): boolean {
  const versionByPurl = new Map(selections.map((candidate) => [candidate.purl, candidate.version]));
  return selections.every((candidate) => {
    const applicable = applicableRows(rows.bySubject, candidate.purl, candidate.version);
    if (applicable.length === 0) return !rows.tableSubjects.has(candidate.purl);
    return applicable.some((row) =>
      row.requirements.every((requirement) => {
        const version = versionByPurl.get(requirement.purl);
        return version !== undefined && rangeMatches(requirement.range, version);
      }),
    );
  });
}

/** The joint window covering `asOf`, with the component that ends it first. */
function jointWindow(
  selections: readonly Candidate[],
  asOf: string,
): { window: Interval; limiting: Candidate } | undefined {
  const active: { candidate: Candidate; interval: Interval }[] = [];
  for (const candidate of selections) {
    const interval = activeInterval(candidate.windows, asOf);
    if (!interval) return undefined;
    active.push({ candidate, interval });
  }
  const start = active.map(({ interval }) => interval.start).reduce((a, b) => (b > a ? b : a));
  const end = active.map(({ interval }) => interval.end).reduce((a, b) => (b < a ? b : a));
  if (start >= end || asOf >= end) return undefined;
  const ending = active
    .filter((entry) => entry.interval.end === end)
    .map((entry) => entry.candidate)
    .sort((left, right) => compareText(left.purl, right.purl));
  return { window: { start, end }, limiting: at(ending, 0) };
}

function evaluate(context: SearchContext, selections: readonly Candidate[]): SupportOptimizerTuple | undefined {
  const joint = jointWindow(selections, context.asOf);
  if (!joint) return undefined;
  const { window, limiting } = joint;
  const ordered = [...selections].sort((left, right) => compareText(left.purl, right.purl));
  const changeCount = ordered.filter((candidate) => {
    const current = context.byPurl.get(candidate.purl)?.component.current;
    return current !== undefined && current !== candidate.version;
  }).length;
  return {
    rank: 0,
    identity: ordered.map((candidate) => `${candidate.purl}@${candidate.version}`).join(","),
    versions: ordered.map(({ purl, version }) => ({ purl, version })),
    guaranteedDays: diffDays(context.asOf, window.end),
    window,
    limitingComponent: { purl: limiting.purl, version: limiting.version, end: window.end },
    ltsCount: ordered.filter((candidate) => candidate.lts).length,
    changeCount,
  };
}

function compareTuples(left: SupportOptimizerTuple, right: SupportOptimizerTuple): number {
  return (
    right.guaranteedDays - left.guaranteedDays ||
    right.ltsCount - left.ltsCount ||
    left.changeCount - right.changeCount ||
    compareText(left.identity, right.identity)
  );
}

export function searchTuples(context: SearchContext): SearchOutcome {
  // Narrowest domain first keeps the search small.
  const entries = [...context.byPurl.values()].sort(
    (left, right) => left.domain.length - right.domain.length || compareText(left.purl, right.purl),
  );
  const tuples: SupportOptimizerTuple[] = [];
  const chosen: Candidate[] = [];
  let visitedStates = 0;
  let exhausted = false;

  const search = (index: number): void => {
    if (exhausted) return;
    if (visitedStates >= context.maxStates) {
      exhausted = true;
      return;
    }
    visitedStates++;
    if (index === entries.length) {
      const tuple = compatibleTuple(context.rows, chosen) ? evaluate(context, chosen) : undefined;
      if (tuple) tuples.push(tuple);
      return;
    }
    for (const candidate of at(entries, index).domain) {
      chosen[index] = candidate;
      search(index + 1);
      if (exhausted) return;
    }
  };

  if (entries.every((entry) => entry.domain.length > 0)) search(0);
  const ranked = tuples.sort(compareTuples).map((tuple, index) => ({ ...tuple, rank: index + 1 }));
  return { ranked, visitedStates, exhausted };
}
