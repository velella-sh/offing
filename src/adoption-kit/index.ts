import { parseDocument, isMap } from "yaml";
import type { InstallationMode, SharedWorkflow } from "../ci-adoption/contracts.js";
import { discoverInstallation, type InstallationState } from "../ci-adoption/discover.js";
import { readAdoptionFile, writeWorkflowEdit, type WorkflowEdit } from "../ci-adoption/files.js";
import { installationPath, managedMode, planInstallation } from "../ci-adoption/index.js";
import { intactManagedWorkflow } from "../ci-adoption/workflow.js";
import { getActiveData } from "../ebb-data.js";
import { scanWithBuiltIns } from "../scan-builtins.js";
import { VERSION } from "../version.js";
import { parseRolloutWorkflow } from "../fleet/rollout/topology.js";
import type { AdoptionDecision, AdoptionProposal } from "./contracts.js";
import { contributionRestricted, ineligible, selectEvidence } from "./eligibility.js";

interface ProposalOptions {
  readonly installation?: InstallationState;
  readonly template?: SharedWorkflow;
  readonly remotePullRequests?: AdoptionProposal["remotePullRequests"];
}

async function validateEdit(root: string, edit: WorkflowEdit): Promise<void> {
  const { after } = edit;
  if (!after || !intactManagedWorkflow(after) || !parseRolloutWorkflow(after))
    throw new Error("Generated workflow has no valid managed marker.");
  const workflow = parseDocument(after);
  const permissions: unknown = isMap(workflow.contents) ? workflow.contents.get("permissions", true) : undefined;
  if (
    workflow.errors.length ||
    !isMap(permissions) ||
    permissions.items.length !== 1 ||
    permissions.get("contents") !== "read"
  ) {
    throw new Error("Generated workflow did not pass static permission validation.");
  }
  await writeWorkflowEdit(root, edit);
  try {
    if ((await readAdoptionFile(root, edit.path)) !== after)
      throw new Error("Generated workflow could not be applied.");
  } finally {
    await writeWorkflowEdit(root, { ...edit, before: after, after: edit.before });
  }
}

async function eligibleDecision(
  root: string,
  base: string,
  options: ProposalOptions,
  mode: InstallationMode = "observe",
): Promise<AdoptionDecision> {
  const plan = await planInstallation(root, mode, {
    ...(options.template ? { template: options.template } : {}),
    inventoryConfirmedAbsent: options.installation === "absent",
  });
  if (plan.status !== "ready")
    return { status: plan.status === "unsupported" ? "unsupported" : "review", reason: plan.reason };
  await validateEdit(root, plan.edit);
  return { status: "ready", base, edits: [plan.edit] };
}

/** The root must be a caller-owned disposable copy of the exact base commit. */
export async function buildAdoptionProposal(
  root: string,
  base: string,
  options: ProposalOptions = {},
): Promise<AdoptionProposal> {
  const remotePullRequests = options.remotePullRequests ?? "unknown";
  const data = await getActiveData();
  const provenance = { base, engineVersion: VERSION, ebbDataVersion: data.info.version };
  const common = { provenance, remotePullRequests, evidence: null };
  try {
    const [state, restricted] = await Promise.all([
      options.installation ?? discoverInstallation(root),
      contributionRestricted(root),
    ]);
    const managed = options.template && state !== "absent" ? await readAdoptionFile(root, installationPath) : null;
    const mode = managed === null ? undefined : managedMode(managed);
    if (mode && !restricted && remotePullRequests !== "duplicate") {
      return { ...common, decision: await eligibleDecision(root, base, { ...options, installation: "absent" }, mode) };
    }
    const refusal = ineligible(state, restricted, remotePullRequests === "duplicate");
    if (refusal) return { ...common, decision: refusal };
    const scan = await scanWithBuiltIns(root, { noCache: true, dataVersion: provenance.ebbDataVersion });
    if (scan.diagnostics.length) {
      return { ...common, decision: { status: "error", reason: "The pinned snapshot did not scan cleanly." } };
    }
    const evidence = selectEvidence(scan);
    if (!evidence) {
      const covered = Boolean(scan.coverage?.filesRead.length);
      const status = covered && !scan.unclassified?.count ? "refused" : "no-data";
      return { ...common, decision: { status, reason: "No reproducible sourced lifecycle finding was found." } };
    }
    return { ...common, evidence, decision: await eligibleDecision(root, base, options) };
  } catch {
    return { ...common, decision: { status: "error", reason: "The pinned proposal could not be built or validated." } };
  }
}
