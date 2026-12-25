// Breadth-first search over version tuples, and the routes it leads to.
import { at } from "./engine-util.js";
import { identityOf, type Domain } from "./paths-domains.js";
import type { Block } from "./paths-support.js";
import type {
  UpgradePath,
  UpgradePathEvidence,
  UpgradePathSelection,
  UpgradePathSimultaneousChange,
  UpgradePathSource,
  UpgradePathStep,
} from "./upgrade-paths.js";

// Same pre-release shape compat.ts treats as unstable.
const PRERELEASE = /(?:\d[-.]?(?:alpha|beta|preview|pre|dev|rc|a|b)\d*)(?:[-.+]|$)|\d-[A-Za-z]/i;

interface Edge {
  readonly tuple: readonly string[];
  readonly changed: readonly number[];
  readonly permission?: UpgradePathSource;
}

export interface State {
  readonly tuple: readonly string[];
  readonly touched: ReadonlySet<number>;
  readonly parent?: State;
  readonly edge?: Edge;
}

export interface Joint {
  readonly source: UpgradePathSource;
  readonly indexes: readonly number[];
}

export interface SearchContext {
  readonly domains: readonly Domain[];
  readonly joint: readonly Joint[];
  readonly maxStates: number;
  readonly block: Block;
  readonly supportAllows: (tuple: readonly string[]) => boolean;
  readonly compatible: (tuple: readonly string[]) => UpgradePathEvidence[] | null;
}

export function jointChanges(
  domains: readonly Domain[],
  simultaneous: readonly UpgradePathSimultaneousChange[],
): Joint[] {
  return simultaneous.map((change) => ({
    source: change.source,
    indexes: change.purls.map((purl) => {
      const index = domains.findIndex((domain) => domain.purl === identityOf(purl));
      if (index < 0) throw new TypeError(`Simultaneous change names unknown component ${purl}.`);
      return index;
    }),
  }));
}

function releaseLine(version: string, segment: "major" | "minor"): string {
  return version
    .replace(/^v/i, "")
    .split(/[^0-9]+/)
    .slice(0, segment === "major" ? 1 : 2)
    .join(".");
}

/** A published line the step would jump over, when the vendor forbids that. */
function skippedRelease(domain: Domain, current: string, version: string): string | undefined {
  const rule = domain.component.noSkip;
  if (!rule) return undefined;
  const ends = [releaseLine(current, rule.segment), releaseLine(version, rule.segment)];
  return domain.versions.find(
    (other) =>
      !PRERELEASE.test(other) &&
      domain.compare(other, current) > 0 &&
      domain.compare(other, version) < 0 &&
      !ends.includes(releaseLine(other, rule.segment)),
  );
}

function movesForward(domain: Domain, current: string, version: string): boolean {
  if (domain.compare(version, current) <= 0) return false;
  if (domain.target !== undefined && domain.compare(version, domain.target) > 0) return false;
  return version === domain.target || !PRERELEASE.test(version);
}

function forward(context: SearchContext, index: number, tuple: readonly string[]): string[] {
  const domain = at(context.domains, index);
  const current = at(tuple, index);
  return domain.versions.filter((version) => {
    if (!movesForward(domain, current, version)) return false;
    const rule = domain.component.noSkip;
    const skipped = skippedRelease(domain, current, version);
    if (!rule || skipped === undefined) return true;
    context.block({
      reason: "jump-restricted",
      pair: [
        { purl: domain.purl, version: current },
        { purl: domain.purl, version },
      ],
      detail: `${domain.purl} may not skip a ${rule.segment} release; ${version} skips ${skipped}.`,
      sources: [rule.source],
    });
    return false;
  });
}

function replaceAt(tuple: readonly string[], index: number, version: string): string[] {
  const next = [...tuple];
  next[index] = version;
  return next;
}

function* neighbors(context: SearchContext, tuple: readonly string[]): Generator<Edge> {
  for (let index = 0; index < context.domains.length; index++) {
    for (const version of forward(context, index, tuple)) {
      yield { tuple: replaceAt(tuple, index, version), changed: [index] };
    }
  }
  for (const change of context.joint) {
    let partial: (readonly string[])[] = [tuple];
    for (const index of change.indexes) {
      const versions = forward(context, index, tuple);
      partial = partial.flatMap((next) => versions.map((version) => replaceAt(next, index, version)));
    }
    for (const next of partial) yield { tuple: next, changed: change.indexes, permission: change.source };
  }
}

/** Records targets that no route can reach; returns false when one is not a published version. */
export function checkTargets(domains: readonly Domain[], block: Block): boolean {
  let published = true;
  for (const domain of domains) {
    if (domain.target === undefined) continue;
    const pair = [{ purl: domain.purl, version: domain.target }];
    if (!domain.component.versions.includes(domain.target)) {
      published = false;
      const detail = `${domain.target} is not in the supplied published versions of ${domain.purl}.`;
      block({ reason: "unpublished-target", pair, detail, sources: [] });
    } else if (domain.compare(domain.target, domain.start) < 0) {
      const detail = `Upgrade paths only move forward from ${domain.start}.`;
      block({ reason: "downgrade", pair, detail, sources: [] });
    }
  }
  return published;
}

const ascending = (values: ReadonlySet<number>): number[] => [...values].sort((a, b) => a - b);

export interface SearchOutcome {
  readonly goals: readonly State[];
  readonly visitedStates: number;
  readonly exhausted: boolean;
}

interface Frontier {
  readonly seen: Set<string>;
  readonly queue: State[];
}

/** Queues the unseen, allowed neighbors of a state; returns false when the state budget is spent. */
function expand(context: SearchContext, state: State, frontier: Frontier): boolean {
  for (const edge of neighbors(context, state.tuple)) {
    const touched = new Set([...state.touched, ...edge.changed]);
    const key = `${edge.tuple.join("\u0000")}|${ascending(touched).join(",")}`;
    if (frontier.seen.has(key)) continue;
    // Evaluate both checks so every failure of a rejected transition is explained.
    const supported = context.supportAllows(edge.tuple);
    if (context.compatible(edge.tuple) === null || !supported) continue;
    if (frontier.seen.size >= context.maxStates) return false;
    frontier.seen.add(key);
    frontier.queue.push({ tuple: edge.tuple, touched, parent: state, edge });
  }
  return true;
}

/** Breadth-first over (tuple, touched components): the first goal per touched set is its shortest route. */
export function search(context: SearchContext, origin: State, published: boolean): SearchOutcome {
  const reached = ({ tuple }: State) =>
    context.domains.every((domain, index) => domain.target === undefined || tuple[index] === domain.target);
  const frontier: Frontier = { seen: new Set([`${origin.tuple.join("\u0000")}|`]), queue: [origin] };
  const goals: State[] = [];
  let visitedStates = 0;
  let exhausted = false;
  for (let head = 0; head < frontier.queue.length && !exhausted; head++) {
    const state = at(frontier.queue, head);
    visitedStates++;
    if (reached(state)) goals.push(state);
    else if (!published) break;
    else exhausted = !expand(context, state, frontier);
  }
  // Goals already queued when the budget ran out are still valid routes.
  if (exhausted) goals.push(...frontier.queue.slice(visitedStates).filter(reached));
  return { goals, visitedStates, exhausted };
}

export function selectionsOf(domains: readonly Domain[], tuple: readonly string[]): UpgradePathSelection[] {
  return domains.map((domain, index) => ({ purl: domain.purl, version: at(tuple, index) }));
}

function stepOf(context: SearchContext, from: readonly string[], to: readonly string[], edge: Edge): UpgradePathStep {
  const { domains } = context;
  const jumps = edge.changed.flatMap((index) => {
    const { purl, component } = at(domains, index);
    const rule = component.noSkip;
    return rule ? [{ detail: `${purl} skips no ${rule.segment} release.`, source: rule.source }] : [];
  });
  const joint = edge.permission ? [{ detail: "Documented joint change.", source: edge.permission }] : [];
  return {
    from: selectionsOf(domains, from),
    to: selectionsOf(domains, to),
    changes: edge.changed.map((index) => ({ purl: at(domains, index).purl, from: at(from, index), to: at(to, index) })),
    evidence: [...(context.compatible(to) ?? []), ...jumps, ...joint],
  };
}

function toPath(context: SearchContext, goal: State): Omit<UpgradePath, "objectives"> {
  const steps: UpgradePathStep[] = [];
  for (let state = goal; state.parent && state.edge; state = state.parent) {
    steps.unshift(stepOf(context, state.parent.tuple, state.tuple, state.edge));
  }
  return {
    stepCount: steps.length,
    changedComponents: ascending(goal.touched).map((index) => at(context.domains, index).purl),
    steps,
  };
}

const depth = (state: State): number => (state.parent ? 1 + depth(state.parent) : 0);
const size = (state: State): number => state.touched.size;

/**
 * The best route per objective. Goals are in breadth-first, canonical neighbor order, so stable sorting keeps ties
 * deterministic.
 */
export function rankPaths(context: SearchContext, goals: readonly State[]): UpgradePath[] {
  if (goals.length === 0) return [];
  const best = (first: (state: State) => number, then: (state: State) => number) =>
    at(
      [...goals].sort((a, b) => first(a) - first(b) || then(a) - then(b)),
      0,
    );
  const quickest = best(depth, size);
  const narrowest = best(size, depth);
  if (quickest === narrowest) return [{ objectives: ["shortest", "fewest-changes"], ...toPath(context, quickest) }];
  return [
    { objectives: ["shortest"], ...toPath(context, quickest) },
    { objectives: ["fewest-changes"], ...toPath(context, narrowest) },
  ];
}
