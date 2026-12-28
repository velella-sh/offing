import { LineCounter, isMap, isScalar, parseDocument } from "yaml";
import type { Scalar } from "yaml";
import { versContains } from "@velella/ebb/purl";
import type { RegistryV2Rule } from "@velella/ebb/registry";

import { matrixNote } from "./github-actions-matrix.js";
import { setupRuntimeVersions } from "./github-actions-node.js";
import { withForecastVersion } from "../forecast-version.js";
import { ruleFinding } from "../rule-finding.js";
import type { DetectorFinding, DetectorUnclassifiedReference } from "../sdk.js";

export const ACTION_RUNTIME_TARGET = "node24";

function noticeSource(rule: RegistryV2Rule | undefined) {
  return rule?.sources.find((source) => source.url.includes("github.blog/changelog/")) ?? rule?.sources[0];
}

export function actionRuntime(contents: string): { node: Scalar<string>; line: number } | undefined {
  const lines = new LineCounter();
  const document = parseDocument(contents, {
    lineCounter: lines,
    prettyErrors: false,
  });
  if (document.errors.length > 0 || !isMap(document.contents)) return undefined;
  const runs = document.contents.get("runs", true);
  if (!isMap(runs) || typeof runs.get("main") !== "string") return undefined;
  const node = runs.get("using", true);
  if (!isRuntimeNode(node) || !node.range) return undefined;
  return { node, line: lines.linePos(node.range[0]).line };
}

function isRuntimeNode(node: unknown): node is Scalar<string> {
  return isScalar(node) && (node.value === "node12" || node.value === "node16");
}

/** Keep the Node.js rule identity while citing GitHub's separate runner deadlines and replacement. */
export function actionRuntimeFinding(
  contents: string,
  path: string,
  nodeLegacy: RegistryV2Rule | undefined,
  actionRules: readonly RegistryV2Rule[] = [],
): DetectorFinding | undefined {
  if (!nodeLegacy) return undefined;
  const runtime = actionRuntime(contents);
  if (!runtime) return undefined;
  const { node, line } = runtime;
  const old = node.value;
  const runtimeRule = actionRules.find((rule) => rule.id.endsWith(`.${old}`));
  const targetRule = actionRules.find((rule) => rule.id.endsWith(".node20"));
  const sources = [noticeSource(runtimeRule), noticeSource(targetRule)].filter(
    (source, index, all): source is NonNullable<typeof source> =>
      source !== undefined && all.findIndex((item) => item?.url === source.url) === index,
  );
  return {
    ...ruleFinding(nodeLegacy, path, line, `${path} declares the retired GitHub Actions JavaScript runtime ${old}.`),
    title: `GitHub Actions JavaScript runtime ${old} is retired`,
    ...(runtimeRule?.deadline ? { deadline: runtimeRule.deadline } : {}),
    replacement: ACTION_RUNTIME_TARGET,
    sources,
    migration: {
      constraints: ["Node.js 24 needs a supported GitHub Actions runner."],
      steps: [
        {
          id: "runtime",
          title: "Update the JavaScript action",
          instructions: "Set runs.using to node24 and test the action on a supported runner.",
          targets: "declaration",
        },
      ],
      verification: [],
    },
  };
}

const PYTHON_VERSION = /^\d+\.\d+(?:\.\d+)?$/;

/** Return the first applicable runtime rule for one installed Python release. */
export function installedPythonRule(rules: readonly RegistryV2Rule[], version: string): RegistryV2Rule | undefined {
  return rules.find((rule) => versContains(rule.vers, version));
}

export function judgeSetupPython(
  contents: string,
  path: string,
  rules: readonly RegistryV2Rule[],
  findings: DetectorFinding[],
  unclassified: DetectorUnclassifiedReference[],
): void {
  const seen = new Set<string>();
  for (const entry of setupRuntimeVersions(contents, "python")) {
    if (!PYTHON_VERSION.test(entry.value)) {
      if (entry.expression)
        unclassified.push({
          component: "actions/setup-python",
          reference: `python-version: ${entry.value}`,
          reason: `the version is an expression, which Offing does not evaluate${matrixNote(entry.combinations)}`,
          location: { path, line: entry.line },
        });
      continue;
    }
    const rule = installedPythonRule(rules, entry.value);
    if (!rule) continue;
    const finding = ruleFinding(
      rule,
      path,
      entry.line,
      `${path} installs Python ${entry.value} with actions/setup-python${matrixNote(entry.combinations)}. ${rule.summary}`,
    );
    if (!seen.has(finding.id)) findings.push(withForecastVersion(finding, entry.value));
    seen.add(finding.id);
  }
}
