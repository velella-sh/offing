import { dataInfoFrom } from "@velella/ebb/data-status";
import { validateRegistryV2 } from "@velella/ebb/registry";

import { CheckDependencyError, createDependencyChecker, systemToolRules } from "../check-dependency.js";
import type { Finding, ImageComponent, ScanResult } from "../domain.js";
import { getActiveData, loadDataFile } from "../ebb-data.js";
import { findingOrder } from "../reporters/shared.js";
import { readImage, type ImageInput } from "./input.js";
import { inventory, type Observation } from "./inventory.js";

async function lifecycleChecker() {
  const [runtimes, container, npm] = await Promise.all([
    systemToolRules(),
    loadDataFile("registry/container.json"),
    loadDataFile("registry/npm.json"),
  ]);
  return createDependencyChecker([
    ...runtimes,
    ...validateRegistryV2(container).rules,
    ...validateRegistryV2(npm).rules,
  ]);
}

function evaluate(
  component: Observation,
  check: Awaited<ReturnType<typeof lifecycleChecker>>,
): { status: ImageComponent["status"]; findings: Finding[] } {
  try {
    const checked = check(component);
    if (checked.status === "affected") {
      const { location } = component;
      return {
        status: "affected",
        findings: checked.findings.map(
          ({ ruleId, title, summary, severity, sources, deadline, replacement, migration }) => ({
            id: `${ruleId}:${location.path}#${location.jsonPointer ?? location.line}`,
            ruleId,
            title,
            summary,
            severity,
            sources,
            detector: "image",
            confidence: "exact",
            location,
            ...(deadline === undefined ? {} : { deadline }),
            ...(replacement === undefined ? {} : { replacement }),
            ...(migration === undefined ? {} : { migration }),
          }),
        ),
      };
    }
    return { status: checked.status === "not-affected" ? "not-affected" : "no-data", findings: [] };
  } catch (error) {
    if (!(error instanceof CheckDependencyError)) throw error;
    return { status: "no-data", findings: [] };
  }
}

export async function scanImage(input: ImageInput, root = process.cwd(), workspaceOnly = false): Promise<ScanResult> {
  const { config, files } = await readImage(input, root, workspaceOnly);
  const check = await lifecycleChecker();
  const findings = new Map<string, Finding>();
  const components = inventory(config, files).map((component) => {
    const evaluated = evaluate(component, check);
    for (const finding of evaluated.findings) findings.set(finding.id, finding);
    return { ...component, status: evaluated.status };
  });
  return {
    schemaVersion: "offing.scan.v1",
    root,
    scannedAt: new Date().toISOString(),
    image: { target: input.target, components },
    findings: [...findings.values()].sort(findingOrder),
    diagnostics: components.length ? [] : ["No supported OS, runtime or package metadata was identified in the image."],
    data: dataInfoFrom(await getActiveData()),
    coverage: {
      ecosystems: components.length ? ["image"] : [],
      filesRead: [...new Set(components.map(({ location }) => location.path))].sort(),
      unsupportedFiles: [],
    },
  };
}
