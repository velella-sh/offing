import { createHash } from "node:crypto";
import { realpath } from "node:fs/promises";
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { z } from "zod";
import { validPaths } from "../../src/agent-drivers/result.js";
import type { StalenessTask } from "../agent-staleness/score.js";
import { caseName, readRecordedTarget, type ReplayPlan } from "./contract.js";

export const holdoutFilename = "holdout.json";

const attemptArtifacts = new Set(["meta.json", "result.json", "prompt.md"]);
const holdoutSchema = z.strictObject({
  schemaVersion: z.literal("offing.agent-staleness.v1"),
  tasks: z
    .array(
      z.strictObject({
        id: caseName,
        category: z.string().trim().min(1),
        target: z
          .string()
          .refine((path) => validPaths([path]) && !attemptArtifacts.has(path.split("/")[0]?.toLowerCase() ?? "")),
        prompt: z.string().refine((prompt) => prompt.trim().length > 0),
      }),
    )
    .nonempty(),
});

export async function privatePath(path: string, newOutput = false): Promise<string> {
  const absolute = resolve(path);
  const candidate = newOutput ? join(await realpath(dirname(absolute)), basename(absolute)) : await realpath(absolute);
  const fromCheckout = relative(await realpath("."), candidate);
  if (!isAbsolute(fromCheckout) && fromCheckout !== ".." && !fromCheckout.startsWith(".." + sep)) {
    throw new Error("Holdout inputs and replay output must stay outside the Offing checkout.");
  }
  return candidate;
}

export async function readHoldout(path: string): Promise<Buffer> {
  const bytes = await readRecordedTarget(dirname(path), basename(path));
  if (!bytes) throw new Error("Missing or invalid holdout manifest.");
  return bytes;
}

export function tasksForHoldout(
  plan: ReplayPlan,
  publicTasks: readonly StalenessTask[],
  manifest: Buffer | undefined,
): readonly StalenessTask[] {
  if (!plan.holdoutSha256 && !manifest) return publicTasks;
  if (!plan.holdoutSha256 || !manifest) throw new Error("A holdout requires both a pinned digest and a manifest.");
  if (createHash("sha256").update(manifest).digest("hex") !== plan.holdoutSha256) {
    throw new Error("Holdout manifest does not match the pinned digest.");
  }
  const { tasks } = holdoutSchema.parse(JSON.parse(manifest.toString("utf8")));
  const ids = new Set(tasks.map(({ id }) => id));
  if (ids.size !== tasks.length || publicTasks.some(({ id }) => ids.has(id))) {
    throw new Error("Holdout IDs must be unique and absent from the public task list.");
  }
  const publicPrompts = new Set(publicTasks.map(({ prompt }) => prompt.trim()));
  if (tasks.some(({ prompt }) => publicPrompts.has(prompt.trim()))) {
    throw new Error("Holdout prompts must be absent from the public task list.");
  }
  const planned = new Set(plan.taskIds);
  if (tasks.length * 5 !== planned.size || tasks.some(({ id }) => !planned.has(id))) {
    throw new Error("The holdout manifest must cover exactly one fifth of the planned tasks.");
  }
  return [...publicTasks, ...tasks];
}
