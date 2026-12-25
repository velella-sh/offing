import { versionScheme } from "@velella/ebb/purl";
import { validateRegistryV2 } from "@velella/ebb/registry";

import { loadDataFile } from "./ebb-data.js";
import type { PlanUpgrade } from "./plan.js";
import { DEFAULT_MINIMUM_SUPPORT_DAYS } from "./recommend.js";
import { runtimeSchedule } from "./runtime-lines.js";
import { optimizeSupport } from "./upgrade/support-optimizer.js";
import type { RuntimePin } from "./upgrade/target-lifecycle.js";
import { upgradePaths } from "./upgrade/upgrade-paths.js";

// shortcut: Node.js and Python only, the runtimes with release-line start dates; add others when Ebb has them.
const RUNTIMES = [
  { runtime: "nodejs", key: "node", purl: "pkg:generic/nodejs", registry: "registry/nodejs.json", parts: 1 },
  { runtime: "python", key: "python", purl: "pkg:generic/python", registry: "registry/python.json", parts: 2 },
] as const;

const full = (version: string): string => [...version.split("."), "0", "0"].slice(0, 3).join(".");

type Runtime = (typeof RUNTIMES)[number];
type Line = Awaited<ReturnType<typeof runtimeSchedule>>["lines"][number];

const compareIn = (runtime: string) => {
  const scheme = versionScheme(runtime === "python" ? "pypi" : "semver");
  return (left: string, right: string) => scheme.compare(left, right);
};

/** The lowest exact pin of a runtime: it is the one whose support ends first. */
function lowestPin(pins: readonly RuntimePin[], { runtime, parts }: Runtime) {
  const compare = compareIn(runtime);
  return pins
    .filter((entry) => entry.runtime === runtime && !entry.ambiguous)
    .map((entry) => ({ path: entry.path, version: entry.normalized.replace(/^v/u, "") }))
    .filter(({ version }) => /^\d+(\.\d+){0,2}$/u.test(version) && version.split(".").length >= parts)
    .sort((left, right) => compare(full(left.version), full(right.version)))[0];
}

/** Ranks the releases from the current one on, then routes to the best of them. */
function route(purl: string, current: string, versions: readonly string[], asOf: string) {
  const support = optimizeSupport({
    asOf,
    minDays: DEFAULT_MINIMUM_SUPPORT_DAYS,
    components: [{ purl, versions, current }],
  });
  const target = support.best?.versions[0]?.version;
  if (target === undefined) return { target, path: [], complete: false, reason: support.reason };
  const found = upgradePaths({
    asOf,
    components: [{ purl, versions }],
    start: { [purl]: current },
    target: { [purl]: target },
  });
  const path = found.paths[0]?.steps.flatMap((step) => step.to.map(({ version }) => version)) ?? [];
  return {
    target,
    supportedUntil: support.best?.window.end,
    path,
    complete: support.complete && found.complete,
    reason: path.length > 0 ? support.reason : found.reason,
  };
}

async function sourceUrls(registry: string, ruleIds: readonly string[]): Promise<string[]> {
  const { rules } = validateRegistryV2(await loadDataFile(registry));
  const sources = ruleIds.flatMap((id) => rules.find((rule) => rule.id === id)?.sources ?? []);
  return [...new Set(sources.map(({ url }) => url))];
}

async function upgradeFor(entry: Runtime, pins: readonly RuntimePin[], asOf: string): Promise<PlanUpgrade | undefined> {
  const { runtime, key, purl, registry, parts } = entry;
  const pin = lowestPin(pins, entry);
  if (!pin) return undefined;
  const { lines } = await runtimeSchedule(key, asOf);
  const own = lines.find(({ line }) => line === pin.version.split(".").slice(0, parts).join("."));
  const horizon = new Date(Date.parse(asOf) + DEFAULT_MINIMUM_SUPPORT_DAYS * 86_400_000).toISOString().slice(0, 10);
  if (own?.end === undefined || own.end >= horizon) return undefined;

  const current = full(pin.version);
  const compare = compareIn(runtime);
  const published = lines.filter(({ start }: Line) => start !== undefined && start <= asOf);
  const later = published.map(({ line }) => full(line)).filter((version) => compare(version, current) >= 0);
  const { target, supportedUntil, path, complete, reason } = route(
    purl,
    current,
    [...new Set([current, ...later])],
    asOf,
  );
  const cited = published.filter(({ line }) => full(line) === target).map(({ ruleId }) => ruleId);
  return {
    runtime,
    current: pin.version,
    file: pin.path,
    deadline: own.end,
    ...(target === undefined ? {} : { target }),
    ...(supportedUntil === undefined ? {} : { supportedUntil }),
    path,
    complete,
    reason,
    evidence: await sourceUrls(registry, [own.ruleId, ...cited]),
  };
}

/**
 * The target release and route for each pinned runtime whose line has ended or ends inside the support horizon.
 * The published versions are the first release of each line in Ebb's bundled data, so this reads no network.
 */
export async function planUpgrades(pins: readonly RuntimePin[], asOf: string): Promise<PlanUpgrade[]> {
  const upgrades = await Promise.all(RUNTIMES.map((entry) => upgradeFor(entry, pins, asOf)));
  return upgrades.filter((upgrade): upgrade is PlanUpgrade => upgrade !== undefined);
}
