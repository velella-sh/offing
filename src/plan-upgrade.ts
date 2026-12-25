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

/**
 * The target release and route for each pinned runtime whose line has ended or ends inside the support horizon.
 * The published versions are the first release of each line in Ebb's bundled data, so this reads no network.
 */
export async function planUpgrades(pins: readonly RuntimePin[], asOf: string): Promise<PlanUpgrade[]> {
  const horizon = new Date(Date.parse(asOf) + DEFAULT_MINIMUM_SUPPORT_DAYS * 86_400_000).toISOString().slice(0, 10);
  const upgrades: PlanUpgrade[] = [];
  for (const { runtime, key, purl, registry, parts } of RUNTIMES) {
    const scheme = versionScheme(runtime === "python" ? "pypi" : "semver");
    // The lowest exact pin is the one whose support ends first.
    const pin = pins
      .filter((entry) => entry.runtime === runtime && !entry.ambiguous)
      .map((entry) => ({ ...entry, version: entry.normalized.replace(/^v/u, "") }))
      .filter(({ version }) => /^\d+(\.\d+){0,2}$/u.test(version) && version.split(".").length >= parts)
      .sort((left, right) => scheme.compare(full(left.version), full(right.version)))[0];
    if (!pin) continue;
    const current = full(pin.version);
    const { lines } = await runtimeSchedule(key, asOf);
    const ownLine = lines.find(({ line }) => line === pin.version.split(".").slice(0, parts).join("."));
    if (ownLine?.end === undefined || ownLine.end >= horizon) continue;

    const published = lines.filter(({ start }) => start !== undefined && start <= asOf);
    const versions = [current, ...published.map(({ line }) => full(line))].filter(
      (version) => scheme.compare(version, current) >= 0,
    );
    const support = optimizeSupport({
      asOf,
      minDays: DEFAULT_MINIMUM_SUPPORT_DAYS,
      components: [{ purl, versions: [...new Set(versions)], current }],
    });
    const target = support.best?.versions[0]?.version;
    const route =
      target === undefined
        ? undefined
        : upgradePaths({
            asOf,
            components: [{ purl, versions: [...new Set(versions)] }],
            start: { [purl]: current },
            target: { [purl]: target },
          });
    const path = route?.paths[0];

    const rules = validateRegistryV2(await loadDataFile(registry)).rules;
    const ruleIds = [
      ownLine.ruleId,
      ...published.filter(({ line }) => full(line) === target).map(({ ruleId }) => ruleId),
    ];
    const evidence = ruleIds.flatMap((id) => rules.find((rule) => rule.id === id)?.sources ?? []).map(({ url }) => url);

    upgrades.push({
      runtime,
      current: pin.version,
      file: pin.path,
      deadline: ownLine.end,
      ...(target === undefined ? {} : { target }),
      ...(support.best === null || support.best === undefined ? {} : { supportedUntil: support.best.window.end }),
      path: path?.steps.map((step) => step.to[0]!.version) ?? [],
      complete: support.complete && route?.complete === true,
      reason: path ? support.reason : (route?.reason ?? support.reason),
      evidence: [...new Set(evidence)],
    });
  }
  return upgrades;
}
