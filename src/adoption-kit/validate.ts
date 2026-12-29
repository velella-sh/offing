import { isMap, parseDocument } from "yaml";
import { readAdoptionFile, writeWorkflowEdit, type WorkflowEdit } from "../ci-adoption/files.js";
import { intactManagedWorkflow } from "../ci-adoption/workflow.js";
import { parseRolloutWorkflow } from "../fleet/rollout/topology.js";

/** The static checks a ready proposal passed. Nothing from the target repository is executed. */
export const staticChecks = ["yaml", "pinned-refs", "permissions", "apply", "rollback"] as const;

const pinned = /@(?:[a-f0-9]{40}|[a-f0-9]{64})$/u;

/** Validates one planned edit on a disposable snapshot and leaves the original bytes behind. */
export async function validateEdit(root: string, edit: WorkflowEdit): Promise<void> {
  const { after } = edit;
  const rollout = after ? parseRolloutWorkflow(after) : null;
  if (!after || !intactManagedWorkflow(after) || !rollout)
    throw new Error("Generated workflow has no valid managed marker.");
  if (![...rollout.actions, ...rollout.calls].every(({ uses }) => pinned.test(uses)))
    throw new Error("Generated workflow refers to a moving ref.");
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
  if ((await readAdoptionFile(root, edit.path)) !== edit.before)
    throw new Error("Rollback did not restore the original workflow.");
}
