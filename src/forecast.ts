import { resolve } from "node:path";

import { bundledRules } from "./ebb-data.js";
import { loadDataFile } from "./ebb-data.js";
import { purlIdentity } from "@velella/ebb/purl";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import { declarationLine, declaredDependencies, parsePackageManifest } from "./detectors/npm/manifest.js";
import type { PackageManifest } from "./detectors/npm/manifest.js";
import {
  predictionConfidenceValues,
  type PredictionConfidence,
  type ScanResult,
  type UnclassifiedReference,
} from "./domain.js";
import type { ScanOptions } from "./engine/index.js";
import { sortReferences } from "./engine/resolve.js";
import { readBoundedFile } from "./package-files.js";
import { childPosixPath } from "./paths.js";
import { discoverNpmWorkspaces } from "./workspaces.js";

import { buildForecastReport } from "./forecast-core.js";
import type { RepositoryForecast } from "./forecast-core.js";
import { repositoryPredictions } from "./predicted/forecast.js";

export { renderForecastText } from "./forecast-core.js";
export type { RepositoryForecast } from "./forecast-core.js";

/** Replay detectors against the forecast's reference day without replacing the live scan cache. */
export function replayScanOptions(asOf: string): ScanOptions {
  return { scannedAt: `${asOf}T00:00:00.000Z`, noCache: true };
}

function npmIdentity(name: string, range: string): string | undefined {
  // npm aliases declare the installed package as npm:<package>@<range>.
  const alias = /^npm:((?:@[^/]+\/)?[^@]+)(?:@.*)?$/u.exec(range);
  try {
    return purlIdentity(`pkg:npm/${alias?.[1] ?? name}`);
  } catch {
    return undefined;
  }
}

function noDataInManifest(contents: string, path: string, known: ReadonlySet<string>): UnclassifiedReference[] {
  let manifest: PackageManifest;
  try {
    manifest = parsePackageManifest(contents);
  } catch {
    // A malformed workspace manifest is skipped by the detector as well.
    return [];
  }
  const references: UnclassifiedReference[] = [];
  for (const [component, { range, section }] of declaredDependencies(manifest)) {
    if (typeof range !== "string") continue;
    const identity = npmIdentity(component, range);
    if (identity === undefined || known.has(identity)) continue;
    references.push({
      component,
      detector: "npm",
      reference: identity,
      reason: "no lifecycle rule for the package",
      location: { path, line: declarationLine(contents, section, component) },
    });
  }
  return references;
}

/** Use the scan's unclassified references plus npm declarations with no rule for their package identity. */
export async function noDataComponents(
  result: ScanResult,
  rules: readonly RegistryV2Rule[],
): Promise<UnclassifiedReference[]> {
  const known = new Set(rules.map((rule) => rule.purl));
  const references = [...(result.unclassified?.references ?? [])];
  for (const directory of ["", ...(await discoverNpmWorkspaces(result.root))]) {
    const path = childPosixPath(directory, "package.json");
    const contents = (await readBoundedFile(resolve(result.root, path)))?.contents;
    if (contents !== undefined) references.push(...noDataInManifest(contents, path, known));
  }
  return sortReferences(references);
}

/** Add coverage information to the existing dated forecast without recomputing any events. */
export async function buildRepositoryForecast(
  result: ScanResult,
  months: number,
  minimum: PredictionConfidence | false = "low",
): Promise<RepositoryForecast> {
  const rules = await repositoryForecastRules(result);
  const today = result.scannedAt.slice(0, 10);
  const [noData, predictions] = await Promise.all([
    noDataComponents(result, rules),
    minimum === false ? [] : repositoryPredictions(result.root, today),
  ]);
  const floor = minimum === false ? 0 : predictionConfidenceValues.indexOf(minimum);
  const visible = predictions.filter(({ confidence }) => predictionConfidenceValues.indexOf(confidence) >= floor);
  return buildForecastReport(result, rules, today, months, noData, visible);
}

/** Load the reviewed line dates for container rules omitted from Ebb's default forecast catalog. */
async function repositoryForecastRules(result: ScanResult): Promise<readonly RegistryV2Rule[]> {
  const rules = await bundledRules();
  const missing = new Set(
    result.findings.filter(({ detector }) => detector === "container").map(({ ruleId }) => ruleId),
  );
  for (const { id } of rules) missing.delete(id);
  if (missing.size === 0) return rules;
  const { rules: containerRules } = validateRegistryV2(await loadDataFile("registry/container.json"));
  return [...rules, ...containerRules.filter((rule) => missing.has(rule.id) && rule["x-release-line-deadlines"])];
}
