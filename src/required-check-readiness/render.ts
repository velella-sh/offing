import { readdir } from "node:fs/promises";
import { join } from "node:path";
import { inspectPath, readAdoptionFile } from "../ci-adoption/files.js";
import { workflowPath } from "../fleet/rollout/topology.js";
import { auditRequiredChecks } from "./audit.js";
import { requiredChecks } from "./rules.js";

const guidance = {
  "unreadable-workflow": "Check the workflow YAML.",
  "missing-check": "Use the same check name in the workflow and repository rule.",
  "ambiguous-check": "Give required jobs unique names across workflows.",
  "missing-pull-request": "Include a pull_request trigger for pull request checks.",
  "missing-merge-group": "Include a merge_group trigger for queued changes.",
  "trigger-filter": "Ensure the required check is reported even for changes excluded by filters.",
  "conditional-job": "Check whether resolved job names and conditions match the required context.",
  "write-permissions": "Verify that fork runs can report the check with read-only permissions.",
} as const;

export async function inspectRequiredChecks(root: string, branch: string, ruleFacts?: unknown) {
  const directory = ".github/workflows";
  const names = (await inspectPath(root, directory, true)) ? await readdir(join(root, directory)) : [];
  const workflows = await Promise.all(
    names.sort().map(async (name) => {
      const path = `${directory}/${name}`;
      const source = workflowPath.test(path) ? await readAdoptionFile(root, path) : null;
      return source === null ? [] : [{ path, source }];
    }),
  );
  return auditRequiredChecks(workflows.flat(), requiredChecks(ruleFacts, branch));
}

export function renderRequiredChecks(result: ReturnType<typeof auditRequiredChecks>): string {
  const { rules } = result;
  const lines = [
    "Required check readiness",
    rules.status === "available"
      ? `Ruleset facts: ${rules.value.source}`
      : `Ruleset facts unknown (${rules.reason}); triggers derived from workflow files.`,
  ];
  for (const check of result.checks) {
    lines.push(
      `- ${check.name} (${check.path}:${check.line}): PR ${check.pullRequest ? "yes" : "no"}, queue ${check.mergeGroup ? "yes" : "no"}`,
    );
  }
  for (const risk of result.risks) {
    const location = risk.path ? ` (${risk.path}${risk.line === undefined ? "" : `:${risk.line}`})` : "";
    lines.push(`- ${risk.code}: ${risk.name}${location}. ${guidance[risk.code]}`);
  }
  return lines.join("\n");
}
