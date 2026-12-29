import type { InstallationChoice, InstallationMode, InstallationPlan, SharedWorkflow } from "./contracts.js";
import { parseRolloutWorkflow } from "../fleet/rollout/topology.js";
import { discoverInstallation } from "./discover.js";
import { inspectPath, readAdoptionFile } from "./files.js";
import { intactManagedWorkflow, renderInstallation } from "./workflow.js";

export const installationPath = ".github/workflows/offing.yml";

function retainedInputs(managed: string | null) {
  if (!managed || !intactManagedWorkflow(managed)) return undefined;
  const workflow = parseRolloutWorkflow(managed);
  const uses = workflow?.calls[0] ?? workflow?.actions.find((action) => action.uses.startsWith("velella-sh/offing@"));
  return uses?.inputs;
}

export function managedMode(source: string): InstallationMode | undefined {
  const inputs = retainedInputs(source);
  if (!inputs) return undefined;
  if (inputs.get("mode") === "scan") return "enforce";
  return inputs.get("fail-on-severity") === "none" ? "observe" : "protect";
}

async function scopeFor(root: string, mode: InstallationChoice, prior: string | null) {
  const baseline = mode === "enforce" && (await readAdoptionFile(root, ".offing-baseline.json")) !== null;
  const inputs = retainedInputs(prior);
  const path = inputs?.get("path");
  const paths = inputs?.get("paths");
  const baselinePath =
    mode === "enforce" ? (inputs?.get("baseline") ?? (baseline ? ".offing-baseline.json" : undefined)) : undefined;
  return {
    ...(path ? { path } : {}),
    ...(paths ? { paths } : {}),
    ...(baselinePath ? { baseline: baselinePath } : {}),
  };
}

export async function planInstallation(
  root: string,
  mode: InstallationChoice,
  options: { template?: SharedWorkflow; inventoryConfirmedAbsent?: boolean } = {},
): Promise<InstallationPlan> {
  const before = await readAdoptionFile(root, installationPath);
  if (before !== null && !intactManagedWorkflow(before)) {
    return { status: "review", reason: "The workflow exists with unmanaged or modified content." };
  }
  if (mode === "remove") {
    return before === null
      ? { status: "unchanged", reason: "No managed Offing workflow exists." }
      : { status: "ready", edit: { path: installationPath, before, after: null } };
  }
  const state = await discoverInstallation(root, installationPath);
  if (state !== "absent" && !(state === "unknown" && options.inventoryConfirmedAbsent)) {
    return { status: "review", reason: `Workflow discovery returned ${state}; review the existing pipeline.` };
  }
  if (
    before === null &&
    state === "absent" &&
    (await readAdoptionFile(root, ".gitlab-ci.yml")) !== null &&
    !(await inspectPath(root, ".github/workflows", true))
  ) {
    return { status: "unsupported", reason: "This installation planner supports GitHub Actions workflows." };
  }
  const after = renderInstallation(mode, await scopeFor(root, mode, before), options.template);
  return before === after
    ? { status: "unchanged", reason: "The managed workflow already matches the requested mode." }
    : { status: "ready", edit: { path: installationPath, before, after } };
}
