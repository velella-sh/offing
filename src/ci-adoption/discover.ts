import { readdir } from "node:fs/promises";
import { join } from "node:path";
import { parseRolloutWorkflow, workflowPath } from "../fleet/rollout/topology.js";
import { inspectPath, readAdoptionFile } from "./files.js";

export type InstallationState = "direct" | "shared" | "absent" | "unknown";

export async function discoverInstallation(root: string, ignore?: string): Promise<InstallationState> {
  const directory = ".github/workflows";
  if (!(await inspectPath(root, directory, true))) return "absent";
  const entries = await readdir(join(root, directory));
  let unknown = false;
  let shared = false;
  for (const name of entries.sort()) {
    const path = `${directory}/${name}`;
    if (path === ignore || !workflowPath.test(path)) continue;
    const source = await readAdoptionFile(root, path);
    if (source === null) continue;
    const workflow = parseRolloutWorkflow(source);
    if (workflow?.actions.some(({ uses }) => /^velella-sh\/offing@/iu.test(uses))) return "direct";
    shared ||= workflow?.calls.some(({ uses }) => /^velella-sh\/offing\/\.github\/workflows\//iu.test(uses)) ?? false;
    unknown ||= workflow === null || Boolean(workflow.calls.length);
  }
  if (shared) return "shared";
  return unknown ? "unknown" : "absent";
}
