/**
 * Judges removed Kubernetes APIs against the cluster version a repository targets: `OFFING_KUBE_VERSION` (which
 * `--kube-version` and the Action input set), else `kubeVersion` in `.offing.json`, else the `kubeVersion` of the
 * chart that holds the file. It runs on every scan's findings, cached or not, so no cache key depends on it.
 */

import { readFile, stat } from "node:fs/promises";
import { dirname, join } from "node:path";

import { loadConfig } from "./config.js";
import { MAXIMUM_INPUT_BYTES, parseChart } from "./detectors/kubernetes/parse-helm.js";
import type { Finding } from "./domain.js";
import { parseKubeVersion, type Release } from "./kube-release.js";
import { OffingError } from "./offing-error.js";

export const KUBE_VERSION_ENV = "OFFING_KUBE_VERSION";

// Every removed-API rule words its release this way; a finding without it is always reported.
const REMOVED_IN = / no longer served as of v(\d+)\.(\d+)/;

const compare = (left: Release, right: Release): number => left[0] - right[0] || left[1] - right[1];

/** The newest release one comparator allows, or undefined when it sets no upper bound. */
function upperBound(comparator: string): Release | undefined {
  const match = /^(<=|<|~|=)?v?(\d+)(?:\.(\d+|[xX*]))?(?:\.(\d+|[xX*]))?(?:-[0-9A-Za-z.-]+)?$/.exec(comparator);
  if (!match) return undefined;
  const [, operator, majorText, minorText, patch] = match;
  const major = Number(majorText);
  const minor = minorText === undefined || /\D/.test(minorText) ? undefined : Number(minorText);
  // `<1.22` and `<1.22.0` stop before 1.22; `<1.22.5` still allows it.
  if (operator === "<") return [major, (minor ?? 0) - (Number(patch) > 0 ? 0 : 1)];
  return minor === undefined ? [major, Number.MAX_SAFE_INTEGER] : [major, minor];
}

/**
 * The newest release a chart's `kubeVersion` constraint allows. Undefined when it is open-ended or uses a form this
 * does not read, so nothing is hidden on a guess.
 */
export function newestAllowed(constraint: string): Release | undefined {
  let newest: Release | undefined;
  for (const alternative of constraint.split("||")) {
    const bounds = alternative
      .trim()
      .replace(/\S+\s+-\s+(\S+)/g, "<=$1")
      .replace(/(<=|>=|!=|<|>|=|~|\^)\s+/g, "$1")
      .split(/[\s,]+/)
      .map(upperBound)
      .filter((bound): bound is Release => bound !== undefined)
      .sort(compare);
    const [lowest] = bounds;
    if (!lowest) return undefined;
    if (!newest || compare(lowest, newest) > 0) newest = lowest;
  }
  return newest;
}

/** Makes `--kube-version` the target for this process. False when the flag names no version. */
export function useKubeVersionFlag(args: readonly string[]): boolean {
  const index = args.indexOf("--kube-version");
  if (index === -1) return true;
  const value = args[index + 1];
  if (!value || !parseKubeVersion(value)) return false;
  process.env[KUBE_VERSION_ENV] = value;
  return true;
}

/** The repository-wide target, or undefined when only a chart can say. */
async function configuredTarget(
  root: string,
  settings?: { readonly kubeVersion?: string | undefined },
): Promise<Release | undefined> {
  const set = process.env[KUBE_VERSION_ENV]?.trim();
  // An invalid configuration file is reported by the command that loads it; here it just sets no target.
  const value = settings ? settings.kubeVersion : set || (await loadConfig(root).catch(() => undefined))?.kubeVersion;
  if (!value) return undefined;
  const release = parseKubeVersion(value);
  if (!release) throw new OffingError("invalid-argument", `Kubernetes version must look like 1.29, not "${value}".`);
  return release;
}

/** What the nearest `Chart.yaml` at or above `directory`, inside `root`, allows. */
async function chartTarget(root: string, directory: string): Promise<Release | undefined> {
  const file = join(root, directory, "Chart.yaml");
  const info = await stat(file).catch(() => undefined);
  if (info?.isFile()) {
    if (info.size > MAXIMUM_INPUT_BYTES) return undefined;
    const [declared] = parseChart(await readFile(file, "utf8")).kubeVersions;
    return declared && newestAllowed(declared.value);
  }
  return directory === "." ? undefined : chartTarget(root, dirname(directory));
}

/** Drops the findings for APIs that the targeted cluster version still serves. */
export async function applyKubeTarget(
  root: string,
  findings: readonly Finding[],
  settings?: { readonly kubeVersion?: string | undefined },
): Promise<Finding[]> {
  if (!findings.some(({ detector, summary }) => detector === "kubernetes" && REMOVED_IN.test(summary))) {
    return [...findings];
  }
  const configured = await configuredTarget(root, settings);
  const charts = new Map<string, Promise<Release | undefined>>();
  const kept = await Promise.all(
    findings.map(async (finding) => {
      const removed = finding.detector === "kubernetes" ? REMOVED_IN.exec(finding.summary) : null;
      if (!removed) return true;
      const directory = dirname(finding.location.path);
      let target = configured;
      if (!target) {
        const chart = charts.get(directory) ?? chartTarget(root, directory);
        charts.set(directory, chart);
        target = await chart;
      }
      return !target || compare([Number(removed[1]), Number(removed[2])], target) <= 0;
    }),
  );
  return findings.filter((_, index) => kept[index]);
}
