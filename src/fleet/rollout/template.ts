import { readFile } from "node:fs/promises";
import { isMap, parseDocument } from "yaml";
import { withRemoteSnapshot } from "../../adoption-kit/snapshot.js";
import type { SharedWorkflow } from "../../ci-adoption/contracts.js";
import { readAdoptionFile } from "../../ci-adoption/files.js";
import { sharedWorkflowRef } from "../../ci-adoption/workflow.js";
import { FleetHostError, type FleetHost } from "../host.js";
import { parseRolloutWorkflow } from "./topology.js";

function compatible(source: string): boolean {
  const workflow = parseRolloutWorkflow(source);
  if (!workflow?.callable || !workflow.actions.some(({ uses }) => /^velella-sh\/offing@[a-f\d]{40}$/u.test(uses)))
    return false;
  const { contents } = parseDocument(source);
  const on: unknown = isMap(contents) ? contents.get("on", true) : undefined;
  const call: unknown = isMap(on) ? on.get("workflow_call", true) : undefined;
  const inputs: unknown = isMap(call) ? call.get("inputs", true) : undefined;
  return isMap(inputs) && ["mode", "fail-on-severity"].every((key) => inputs.has(key));
}

export async function assertPinnedTemplate(host: FleetHost, template: SharedWorkflow): Promise<void> {
  sharedWorkflowRef(template);
  const repository = {
    name: template.repository,
    defaultBranch: null,
    archived: false,
    fork: false,
    disabled: false,
    topics: [],
  };
  try {
    await withRemoteSnapshot(host, repository, template.commit, async (root) => {
      const source = await readAdoptionFile(root, template.path);
      if (source === null || !compatible(source)) throw new Error("Unsupported reusable workflow contract.");
    });
  } catch {
    throw new FleetHostError("Could not verify the pinned Offing reusable workflow and its inputs.");
  }
}

const reusablePath = ".github/workflows/offing-reusable.yml";

export async function centralTemplateDraft() {
  const source = new URL(`../../../../${reusablePath}`, import.meta.url);
  const after = await readFile(source, "utf8");
  if (!compatible(after)) throw new FleetHostError("The bundled rollout template has an incompatible contract.");
  return { path: reusablePath, before: null, after };
}
