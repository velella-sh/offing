// The `selfHostedLabels` key of `.offing.json`: runner labels of the repository's own machines.
import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { validateRegistryV2 } from "@velella/ebb/registry";

import { loadConfig } from "./config.js";
import { runnerLabels, runnerRuleIndex } from "./detectors/github-actions-runners.js";
import type { Finding } from "./domain.js";
import { loadDataFile } from "./ebb-data.js";

const isRunner = ({ ruleId }: Finding): boolean => ruleId.startsWith("github-actions.runner.");

/**
 * Drops the runner findings for the declared labels. It runs after detection, so a configuration change never meets
 * a cached result.
 */
export async function applySelfHostedLabels(
  root: string,
  findings: readonly Finding[],
  settings?: { readonly selfHostedLabels?: readonly string[] | undefined },
): Promise<Finding[]> {
  const runners = findings.filter(isRunner);
  if (runners.length === 0) return [...findings];
  // An invalid configuration file is reported by the command that loads it; here it just declares nothing.
  const config = settings ?? (await loadConfig(root).catch(() => undefined));
  const declared = new Set(config?.selfHostedLabels?.map((label) => label.toLowerCase()));
  if (declared.size === 0) return [...findings];

  const rules = runnerRuleIndex(validateRegistryV2(await loadDataFile("registry/github-actions.json")).rules);
  const judged = new Set<string>();
  for (const path of new Set(runners.map(({ location }) => location.path))) {
    for (const { value, line } of runnerLabels(await readFile(join(root, path), "utf8"), declared)) {
      judged.add(`${path}:${line}:${rules.get(value.toLowerCase())?.id}`);
    }
  }
  return findings.filter(
    (finding) =>
      !isRunner(finding) || judged.has(`${finding.location.path}:${finding.location.line}:${finding.ruleId}`),
  );
}
