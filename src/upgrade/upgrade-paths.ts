import { isNonEmptyList } from "./engine-util.js";
import type { CompatibilityTable } from "@velella/ebb/compat";
import { buildDomains, byIdentity, type Domain } from "./paths-domains.js";
import { checkTargets, jointChanges, rankPaths, search, selectionsOf } from "./paths-search.js";
import { classifySupport, compatibilityChecker, supportAllows, type TupleContext } from "./paths-support.js";
import type { SupportOptimizerUnknown, SupportOptimizerWindow } from "./support-optimizer.js";

export type * from "./paths-types.js";
import type { UpgradePathsOptions, UpgradePath, UpgradePathBlocker, UpgradePathsResult } from "./paths-types.js";

const DEFAULT_MAX_STATES = 10_000;

/** Applies the defaults and rejects a query with no components or no state budget. */
function resolveQuery(options: UpgradePathsOptions) {
  if (!options || typeof options !== "object") throw new TypeError("upgradePaths requires an options object.");
  if (!isNonEmptyList(options.components)) {
    throw new TypeError("upgradePaths requires at least one component in options.components.");
  }
  const maxStates = options.maxStates ?? DEFAULT_MAX_STATES;
  if (!Number.isSafeInteger(maxStates) || maxStates < 1) {
    throw new RangeError("options.maxStates must be a positive integer.");
  }
  return {
    asOf: options.asOf ?? new Date().toISOString().slice(0, 10),
    allowUnsupportedIntermediates: options.allowUnsupportedIntermediates === true,
    maxStates,
    evidence: options.evidence ?? "all",
    scope: options.scope ?? "runtime",
    observedAt: options.observedAt ?? null,
  };
}

/** Blocked transitions, one per reason and pair, in a stable order. */
function blockerLog() {
  const blockers = new Map<string, UpgradePathBlocker>();
  return {
    block: (blocker: UpgradePathBlocker): void => {
      const pair = blocker.pair.map((s) => `${s.purl}@${s.version}`).join("|");
      blockers.set(`${blocker.reason}|${pair}`, blocker);
    },
    sorted: (): UpgradePathBlocker[] =>
      [...blockers.entries()].sort(([a], [b]) => (a < b ? -1 : 1)).map(([, value]) => value),
  };
}

function statusOf(found: boolean, exhausted: boolean, gaps: boolean): UpgradePathsResult["status"] {
  if (found) return "found";
  if (exhausted) return "budget-exhausted";
  return gaps ? "insufficient-evidence" : "no-route";
}

function reasonOf(status: UpgradePathsResult["status"], paths: readonly UpgradePath[], maxStates: number): string {
  return {
    found: `Found a route in ${paths[0]?.stepCount} step(s).`,
    "no-route": "No permitted sequence of documented transitions reaches the target.",
    "insufficient-evidence": "No evidenced route reaches the target; missing evidence could hide one.",
    "budget-exhausted": `Search stopped at the budget of ${maxStates} states before reaching the target.`,
  }[status];
}

function startSupportOf(
  domains: readonly Domain[],
  unsupported: ReadonlyMap<string, SupportOptimizerUnknown>,
): UpgradePathsResult["startSupport"] {
  return domains.map(({ purl, start: version }) => {
    const entry = unsupported.get(`${purl}@${version}`);
    if (!entry) return { purl, version, support: "supported" };
    return { purl, version, support: entry.reason === "support-ended" ? "expired" : "unknown" };
  });
}

function tupleContext(
  options: UpgradePathsOptions,
  { asOf, evidence, scope, observedAt, allowUnsupportedIntermediates }: ReturnType<typeof resolveQuery>,
  domains: readonly Domain[],
  tables: readonly CompatibilityTable[],
  block: TupleContext["block"],
): TupleContext {
  const shared: TupleContext["shared"] = {
    asOf,
    evidence,
    scope,
    ...(observedAt === null ? {} : { observedAt }),
    ...(options.rules === undefined ? {} : { rules: options.rules }),
  };
  const unsupported = classifySupport(domains, shared);
  return { domains, shared, tables, unsupported, allowUnsupported: allowUnsupportedIntermediates, block };
}

/**
 * Derives a sequence of compatible intermediate tuples from an explicit start to a target.
 * Each step changes one component unless a cited joint change allows more, moves forward only,
 * and is checked with {@link optimizeSupport}. Compatibility does not guarantee application
 * behavior. Queries stay offline and never edit a repository.
 */
export function upgradePaths(options: UpgradePathsOptions): UpgradePathsResult {
  const query = resolveQuery(options);
  const { maxStates } = query;
  const start = byIdentity(options.start, "start");
  const target = byIdentity(options.target, "target");
  const { domains, tables } = buildDomains(options.components, start, target, options.tables);
  const log = blockerLog();
  const tuples = tupleContext(options, query, domains, tables, log.block);
  const context = {
    domains,
    maxStates,
    block: log.block,
    supportAllows: (tuple: readonly string[]) => supportAllows(tuples, tuple),
    compatible: compatibilityChecker(tuples),
    joint: jointChanges(domains, options.simultaneous ?? []),
  };
  const published = checkTargets(domains, log.block);
  const origin = { tuple: domains.map((domain) => domain.start), touched: new Set<number>() };
  const { goals, visitedStates, exhausted } = search(context, origin, published);
  const paths = rankPaths(context, goals);

  const blockers = log.sorted();
  const gaps = blockers.some((entry) =>
    ["missing-evidence", "unknown-support", "unpublished-target"].includes(entry.reason),
  );
  const status = statusOf(paths.length > 0, exhausted, gaps);
  return {
    schemaVersion: "offing.upgrade-paths.v1",
    query: {
      ...query,
      start: selectionsOf(domains, origin.tuple),
      target: domains.flatMap(({ purl, target: version }) => (version === undefined ? [] : [{ purl, version }])),
    },
    status,
    reason: reasonOf(status, paths, maxStates),
    complete: !exhausted && !gaps,
    startSupport: startSupportOf(domains, tuples.unsupported),
    paths,
    blockers,
    visitedStates,
  };
}
