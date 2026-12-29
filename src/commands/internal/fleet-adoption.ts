import { readFile } from "node:fs/promises";
import process from "node:process";
import { parseArgs } from "node:util";
import { type SharedWorkflow } from "../../ci-adoption/contracts.js";
import { sharedWorkflowRef } from "../../ci-adoption/workflow.js";
import type { FleetHost } from "../../fleet/host.js";
import { FleetHostError } from "../../fleet/host.js";
import { executeRollout } from "../../fleet/rollout/apply.js";
import { adoptionPlan, localRolloutHost, resolveCheckouts } from "../../fleet/rollout/index.js";
import { executionPlan } from "../../fleet/rollout/journal.js";
import type { CommandContext } from "../types.js";

async function readJson(path: string): Promise<unknown> {
  const raw = await readFile(path, "utf8");
  if (Buffer.byteLength(raw) > 16 * 1024 * 1024) throw new FleetHostError("Rollout input exceeds 16 MiB.");
  return JSON.parse(raw);
}

function templateRef(input: string | undefined): SharedWorkflow | undefined {
  if (!input) return undefined;
  const [, repository, path, commit] =
    /^([^/]+\/[^/]+)\/(\.github\/workflows\/[^@]+)@([a-f\d]{40})$/u.exec(input) ?? [];
  if (!repository || !path || !commit)
    throw new FleetHostError("--rollout-template needs owner/repo/.github/workflows/file.yml@SHA.");
  const template = { repository, path, commit };
  sharedWorkflowRef(template);
  return template;
}

export async function planFleetAdoption(
  host: FleetHost,
  namespace: string,
  selection: Parameters<typeof adoptionPlan>[2],
  options: {
    checkouts: string | undefined;
    pilot: string | undefined;
    wave: string | undefined;
    failures: string | undefined;
    template: string | undefined;
  },
): Promise<number> {
  const template = templateRef(options.template);
  const selectedHost = options.checkouts
    ? localRolloutHost(await resolveCheckouts(await readJson(options.checkouts)))
    : host;
  const plan = await adoptionPlan(selectedHost, namespace, selection, {
    pilotSize: Number(options.pilot ?? 1),
    waveSize: Number(options.wave ?? 5),
    maxFailures: Number(options.failures ?? 0),
    ...(template ? { template } : {}),
  });
  process.stdout.write(`${JSON.stringify(plan, null, 2)}\n`);
  return 0;
}

export async function runFleetRollout(args: string[], ctx: CommandContext): Promise<number> {
  try {
    const { values } = parseArgs({
      args,
      options: {
        "rollout-apply": { type: "string" },
        "rollout-rollback": { type: "string" },
        "rollout-checkouts": { type: "string" },
        "rollout-journal": { type: "string" },
      },
    });
    const apply = values["rollout-apply"];
    const rollback = values["rollout-rollback"];
    const input = apply ?? rollback;
    const checkouts = values["rollout-checkouts"];
    const journal = values["rollout-journal"];
    if (!input || Boolean(apply) === Boolean(rollback) || !checkouts || !journal) {
      return ctx.fail("usage", "Supply one rollout plan, an authorized checkout map, and a journal.");
    }
    const plan = executionPlan(await readJson(input));
    const result = await executeRollout(
      plan,
      await resolveCheckouts(await readJson(checkouts)),
      journal,
      apply ? "apply" : "rollback",
    );
    process.stdout.write(`${JSON.stringify(result, null, 2)}\n`);
    return result.status === "complete" ? 0 : 1;
  } catch (error) {
    return ctx.fail("usage", error instanceof Error ? error.message : "Could not execute the local rollout.");
  }
}
