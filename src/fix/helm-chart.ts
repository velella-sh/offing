import { access, readFile, readdir } from "node:fs/promises";
import { basename, dirname, join } from "node:path";

import { parsePurl } from "@velella/ebb/purl";
import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";
import { LineCounter, isMap, isScalar, isSeq, parseDocument, type YAMLMap } from "yaml";

import type { Finding, ScanResult } from "../domain.js";
import { loadDataFile } from "../ebb-data.js";
import { patchFor, type Edit } from "./codemods/shared/edits.js";
import { insideRepository, readRepositoryFile } from "./codemods/shared/source.js";
import type { FilePatch, Refuse } from "./types.js";

/** The one chart and version Ebb names; a range other than a floor or an exact version names no version to write. */
const SUCCESSOR_VERSION = /^vers:semver\/(?:>=)?(\d+\.\d+\.\d+)$/;

interface Swap {
  from: string;
  to: string;
  version: string;
}

function swapFor(rule: RegistryV2Rule | undefined): Swap | string {
  const [successor, ...others] = rule?.replacements ?? [];
  if (!rule || successor?.kind !== "successor" || others.length > 0)
    return "Ebb names no successor chart or supported version. Offing does not pick one.";
  const version = SUCCESSOR_VERSION.exec(successor.vers ?? "")?.[1];
  if (!version) return "Ebb names no version of the successor chart that can be written.";
  const from = parsePurl(rule.purl);
  const to = parsePurl(successor.purl);
  // The repository URL stays as written, so the successor has to come from the same publisher.
  if (from.namespace !== to.namespace) return "The successor chart is in another repository. Move to it by hand.";
  return { from: from.name, to: to.name, version };
}

/** Whether any values file of the chart configures `key`, which the successor chart would not read the same way. */
async function configures(directory: string, key: string): Promise<boolean> {
  for (const file of await readdir(directory)) {
    if (!/^values.*\.ya?ml$/.test(file)) continue;
    const contents = await readFile(join(directory, file), "utf8").catch(() => undefined);
    if (contents === undefined) return true;
    const root = parseDocument(contents).contents;
    if (isMap(root) && root.has(key)) return true;
  }
  return false;
}

/** The scalar rewritten in place, keeping its quotes. */
function rewrite(source: string, node: unknown, value: string): Edit | undefined {
  if (!isScalar(node) || !node.range) return undefined;
  const [start, end] = node.range;
  const quote = /^["']/.exec(source.slice(start, end))?.[0] ?? "";
  return { start, end, replacement: `${quote}${value}${quote}` };
}

interface Chart {
  source: string;
  directory: string;
  dependencies: YAMLMap[];
  lines: LineCounter;
  /** Chart names declared now or by an earlier swap, so one successor is never listed twice. */
  names: Set<string>;
}

async function editsFor(chart: Chart, finding: Finding, swap: Swap): Promise<Edit[] | string> {
  const item = chart.dependencies.find((entry) => {
    const name = entry.get("name", true);
    return isScalar(name) && name.range && chart.lines.linePos(name.range[0]).line === finding.location.line;
  });
  if (!item || item.get("name") !== swap.from) return "The dependency is no longer on the reported line.";
  if (chart.names.has(swap.to)) return `The chart already depends on ${swap.to}. Remove ${swap.from} by hand.`;
  const alias = item.get("alias");
  const key = typeof alias === "string" ? alias : swap.from;
  if (await configures(chart.directory, key))
    return `The chart's values set \`${key}\`, which ${swap.to} does not read the same way. Move the values by hand.`;
  const name = rewrite(chart.source, item.get("name", true), swap.to);
  const version = rewrite(chart.source, item.get("version", true), swap.version);
  if (!name || !version) return "The dependency has no literal version to replace.";
  chart.names.add(swap.to);
  return [name, version];
}

async function readChart(root: string, path: string): Promise<Chart | string> {
  if (basename(path) !== "Chart.yaml") return "Offing changes chart versions only in `Chart.yaml`.";
  const file = await readRepositoryFile(root, path, "chart");
  if ("reason" in file) return file.reason;
  const directory = dirname(insideRepository(root, path) ?? "");
  const locked = await access(join(directory, "Chart.lock")).then(
    () => true,
    () => false,
  );
  if (locked) return "Cannot settle `Chart.lock` offline for the successor chart.";
  const lines = new LineCounter();
  const document = parseDocument(file.text, { lineCounter: lines });
  const list = isMap(document.contents) ? document.contents.get("dependencies", true) : undefined;
  const dependencies = isSeq(list) ? list.items.filter((item): item is YAMLMap => isMap(item)) : [];
  const names = new Set(dependencies.map((item) => String(item.get("name"))));
  return { source: file.text, directory, dependencies, lines, names };
}

async function planFile(
  root: string,
  path: string,
  targets: readonly { finding: Finding; swap: Swap }[],
  refuse: Refuse | undefined,
): Promise<FilePatch | undefined> {
  const chart = await readChart(root, path);
  const edits: Edit[] = [];
  const warnings: string[] = [];
  for (const { finding, swap } of targets) {
    const change = typeof chart === "string" ? chart : await editsFor(chart, finding, swap);
    if (typeof change === "string") {
      refuse?.(finding, change);
      continue;
    }
    edits.push(...change);
    warnings.push(
      `${swap.from} is replaced by the chart ${swap.to} ${swap.version}. ` +
        "Check values set outside the chart, then run `helm dependency update`.",
    );
  }
  if (typeof chart === "string") return undefined;
  const patch = patchFor(path, chart.source, edits, true);
  return patch && { ...patch, warnings };
}

/** Moves deprecated `Chart.yaml` dependencies to the successor chart and version Ebb names. `load` lets tests supply a successor the bundled data does not have yet. */
export async function planHelmChartReplacements(
  result: ScanResult,
  refuse: Refuse | undefined,
  load = async (): Promise<readonly RegistryV2Rule[]> =>
    validateRegistryV2(await loadDataFile("registry/helm-charts.json")).rules,
): Promise<FilePatch[]> {
  if (result.findings.length === 0) return [];
  const rules = new Map((await load()).map((rule) => [rule.id, rule]));
  const files = new Map<string, { finding: Finding; swap: Swap }[]>();
  for (const finding of result.findings) {
    const swap = swapFor(rules.get(finding.ruleId));
    if (typeof swap === "string") refuse?.(finding, swap);
    else files.set(finding.location.path, [...(files.get(finding.location.path) ?? []), { finding, swap }]);
  }
  const patches: FilePatch[] = [];
  for (const [path, targets] of files) {
    const patch = await planFile(result.root, path, targets, refuse);
    if (patch) patches.push(patch);
  }
  return patches;
}
