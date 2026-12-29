import { readdir } from "node:fs/promises";
import { join } from "node:path";
import type { InstallationChoice, InstallationMode, InstallationPlan, SharedWorkflow } from "./contracts.js";
import { parseRolloutWorkflow, workflowPath } from "../fleet/rollout/topology.js";
import { discoverInstallation } from "./discover.js";
import { inspectPath, readAdoptionFile } from "./files.js";
import { editStep, managedSteps, type JobTarget, type ManagedStep } from "./step.js";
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
  const inputs = retainedInputs(prior);
  const path = inputs?.get("path");
  const committed = `${path ? `${path}/` : ""}.offing-baseline.json`;
  const baseline = mode === "enforce" && (await readAdoptionFile(root, committed)) !== null;
  const paths = inputs?.get("paths");
  const baselinePath =
    mode === "enforce" ? (inputs?.get("baseline") ?? (baseline ? ".offing-baseline.json" : undefined)) : undefined;
  return {
    ...(path ? { path } : {}),
    ...(paths ? { paths } : {}),
    ...(baselinePath ? { baseline: baselinePath } : {}),
  };
}

async function findManagedSteps(root: string) {
  const directory = ".github/workflows";
  if (!(await inspectPath(root, directory, true))) return [];
  const found: { path: string; source: string; step: ManagedStep }[] = [];
  for (const name of (await readdir(join(root, directory))).sort()) {
    const path = `${directory}/${name}`;
    const source = workflowPath.test(path) ? await readAdoptionFile(root, path) : null;
    if (source !== null) found.push(...managedSteps(source).map((step) => ({ path, source, step })));
  }
  return found;
}

async function planStep(
  root: string,
  mode: InstallationChoice,
  path: string,
  source: string,
  at: string | ManagedStep,
): Promise<InstallationPlan> {
  const after = await editStep(root, source, at, mode);
  if (typeof after !== "string") return { status: "review", reason: after.reason };
  return source === after
    ? { status: "unchanged", reason: "The managed step already matches the requested mode." }
    : { status: "ready", edit: { path, before: source, after } };
}

/** The plan for a managed step that exists, or for the job the caller named; undefined means a standalone workflow. */
async function planJob(root: string, mode: InstallationChoice, target?: JobTarget) {
  const [managed, ...more] = await findManagedSteps(root);
  if (managed) {
    if (more.length > 0 || !managed.step.intact || (target && target.path !== managed.path)) {
      return {
        status: "review",
        reason: `A managed step in ${managed.path} is duplicated, modified or elsewhere.`,
      } as const;
    }
    return planStep(root, mode, managed.path, managed.source, managed.step);
  }
  if (!target) return undefined;
  if (mode === "remove") return { status: "unchanged", reason: "No managed Offing step exists." } as const;
  const state = await discoverInstallation(root);
  const source = state === "absent" ? await readAdoptionFile(root, target.path) : null;
  if (source === null) {
    const reason = state === "absent" ? `${target.path} does not exist.` : `Workflow discovery returned ${state}.`;
    return { status: "review", reason } as const;
  }
  return planStep(root, mode, target.path, source, target.job);
}

export async function planInstallation(
  root: string,
  mode: InstallationChoice,
  options: { template?: SharedWorkflow; inventoryConfirmedAbsent?: boolean; job?: JobTarget } = {},
): Promise<InstallationPlan> {
  const step = await planJob(root, mode, options.job);
  if (step) return step;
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
