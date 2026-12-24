/**
 * The monthly live capture: run one agent/model pair over the public and held-out tasks, stop at the
 * budget cap, and seal what it wrote through the offline replay. Agent output is stored, never printed.
 */
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";
import { z } from "zod";
import type { AgentDriver } from "../../src/agent-drivers/contract.js";
import { installedDrivers } from "../../src/agent-drivers/vendors.js";
import { childEnvironments } from "../../src/autopilot/limits/secrets.js";
import { git } from "../../src/migrate/worktree.js";
import { loadStalenessTasksAsync, type StalenessTask } from "../agent-staleness/score.js";
import { checkoutCommit, planSchema, readRecordedTarget } from "./contract.js";
import { privatePath, readHoldout } from "./holdout.js";
import { runRecordedExperiment } from "./replay.js";
import { sessionPrompt } from "./session.js";

export const configPath = "benchmarks/agent-harness/live.json";
const measuredRuns = "benchmarks/agent-staleness/outputs/recorded";

// The vendor drivers turn project hooks off, so a live "hooks" arm would measure nothing.
export const liveSchema = z.strictObject({
  monthlyCostUsd: z.number().positive().nullable(),
  repeats: z.number().int().min(1).max(100),
  arms: z
    .array(z.enum(["plain", "context"]))
    .nonempty()
    .refine((arms) => new Set(arms).size === arms.length, "Arms must be unique."),
  cohort: z.array(
    z.strictObject({
      agent: z.enum(["claude", "codex"]),
      model: z.string().regex(/^[\w.:-]+$/),
      reservedCostUsd: z.number().positive(),
    }),
  ),
});
export type LiveConfig = z.infer<typeof liveSchema>;

export function approvedCohort(config: LiveConfig) {
  if (config.monthlyCostUsd === null || config.cohort.length === 0) {
    throw new Error(`Set the owner-approved monthly cap and cohort in ${configPath} first.`);
  }
  // Each pair gets an equal share, so parallel jobs cannot add up to more than the cap.
  return { pairs: config.cohort, share: config.monthlyCostUsd / config.cohort.length };
}

const releasedSchema = z.object({ tasks: z.array(z.object({ id: z.string(), prompt: z.string() })) });

/** A task published with an earlier run is no longer hidden, so it may not be held out again. */
async function refuseReleased(holdout: z.infer<typeof releasedSchema>, released: string): Promise<void> {
  const entries = await readdir(released, { withFileTypes: true }).catch(() => []);
  for (const entry of entries.filter((item) => item.isDirectory())) {
    const bytes = await readRecordedTarget(join(released, entry.name), "holdout.json");
    if (!bytes) continue;
    const old = releasedSchema.parse(JSON.parse(bytes.toString("utf8"))).tasks;
    const seen = new Set(old.flatMap(({ id, prompt }) => [id, prompt.trim()]));
    if (holdout.tasks.some(({ id, prompt }) => seen.has(id) || seen.has(prompt.trim()))) {
      throw new Error("A held-out task was already published with an earlier run. Write new holdout tasks.");
    }
  }
}

export interface CaptureOptions {
  config: LiveConfig;
  pair: number;
  driver: AgentDriver;
  holdout: Buffer;
  /** A new directory outside the checkout. */
  output: string;
  runUrl: string;
  offingCommit: string;
  asOf: string;
  released?: string;
}

interface Attempt {
  task: StalenessTask;
  arm: "plain" | "context";
  attempt: number;
}

async function runTask(options: CaptureOptions, entry: Attempt, recording: string): Promise<number | null> {
  const { driver, asOf } = options;
  const pair = options.config.cohort[options.pair];
  if (!pair) throw new Error("Unknown cohort pair.");
  const project = await mkdtemp(join(tmpdir(), "offing-agent-capture-"));
  try {
    await git(["init", "--quiet"], project);
    const { task, arm } = entry;
    const { result } = await driver.run({
      prompt: await sessionPrompt(task, arm, project, pair.agent, asOf),
      worktreePath: project,
      timeoutMs: 5 * 60 * 1000,
      allowedPaths: [task.target],
      model: pair.model,
      maxCostUsd: pair.reservedCostUsd,
    });
    const bytes = result.status === "completed" ? await readRecordedTarget(project, task.target) : undefined;
    const text = bytes?.toString("utf8");
    const secrets = childEnvironments(process.env, pair.agent, ["CODEX_API_KEY"]);
    const turn = text === undefined || secrets.containsSecret(text) ? {} : { [task.target]: text };
    await mkdir(join(recording, ".."), { recursive: true });
    await writeFile(recording, JSON.stringify({ schemaVersion: "offing.agent-replay.v1", turns: [turn] }));
    // shortcut: an agent that reports no cost is charged its reservation; price its tokens if that drifts.
    return result.usage.costUsd;
  } finally {
    await rm(project, { recursive: true, force: true });
  }
}

export async function captureCohort(options: CaptureOptions) {
  const { config, holdout, driver } = options;
  const { pairs, share } = approvedCohort(config);
  const pair = pairs[options.pair];
  if (!pair) throw new Error("Unknown cohort pair.");
  const hidden = releasedSchema.parse(JSON.parse(holdout.toString("utf8")));
  await refuseReleased(hidden, options.released ?? measuredRuns);
  // Fail on a bad output path now, not after the attempts are paid for.
  await privatePath(options.output, true);
  const { tasks } = await loadStalenessTasksAsync();
  // One held-out task for every four public ones, so a fifth of the planned tasks stays hidden.
  const visible = tasks.slice(0, hidden.tasks.length * 4);
  if (visible.length !== hidden.tasks.length * 4) throw new Error("The holdout needs more public tasks than exist.");
  const agentVersion = await driver.version();
  if (!agentVersion) throw new Error(`${pair.agent} is not installed.`);
  const plan = planSchema.parse({
    schemaVersion: "offing.agent-replay-plan.v1",
    identity: { agent: pair.agent, agentVersion, model: pair.model, settings: {} },
    source: "recorded",
    asOf: options.asOf,
    taskIds: [...visible, ...hidden.tasks].map(({ id }) => id),
    arms: config.arms,
    repeats: config.repeats,
    holdoutSha256: createHash("sha256").update(holdout).digest("hex"),
  });
  const planned = plan.taskIds.length * plan.arms.length * plan.repeats;
  if (planned * pair.reservedCostUsd > share) {
    throw new Error(`${planned} attempts at $${pair.reservedCostUsd} each can exceed the $${share} share of the cap.`);
  }
  const all = [...tasks, ...(JSON.parse(holdout.toString("utf8")) as { tasks: StalenessTask[] }).tasks];
  const recordings = await mkdtemp(join(tmpdir(), "offing-agent-recordings-"));
  try {
    let spent = 0;
    for (const taskId of plan.taskIds) {
      const task = all.find(({ id }) => id === taskId);
      if (!task) throw new Error("Unknown benchmark task.");
      for (const arm of config.arms) {
        for (let attempt = 1; attempt <= plan.repeats; attempt++) {
          if (spent + pair.reservedCostUsd > share) {
            throw new Error(`Stopped at the budget cap: $${spent.toFixed(2)} of $${share} spent.`);
          }
          const file = join(recordings, arm, taskId, `${attempt}.json`);
          spent += (await runTask(options, { task, arm, attempt }, file)) ?? pair.reservedCostUsd;
        }
      }
    }
    const results = await runRecordedExperiment({
      plan,
      tasks,
      recordings,
      output: options.output,
      offingCommit: options.offingCommit,
      holdout,
    });
    if (results.every(({ outputSha256 }) => outputSha256 === null)) {
      await rm(options.output, { recursive: true, force: true });
      throw new Error(`${pair.agent} produced no output in any attempt. Check its key and model.`);
    }
    await writeFile(join(options.output, "run.json"), JSON.stringify({ url: options.runUrl }) + "\n", { flag: "wx" });
    return { attempts: results.length, spentUsd: spent };
  } finally {
    await rm(recordings, { recursive: true, force: true });
  }
}

export async function loadLiveConfig(path = configPath): Promise<LiveConfig> {
  return liveSchema.parse(JSON.parse(await readFile(path, "utf8")));
}

async function main(): Promise<void> {
  const { values } = parseArgs({
    options: {
      list: { type: "boolean" },
      pair: { type: "string" },
      holdout: { type: "string" },
      output: { type: "string" },
      "run-url": { type: "string" },
    },
  });
  const config = await loadLiveConfig();
  if (values.list) {
    const pairs = approvedCohort(config).pairs.map(({ agent }, index) => ({ index, agent }));
    process.stdout.write(JSON.stringify(pairs) + "\n");
    return;
  }
  const { pair, holdout, output, "run-url": runUrl } = values;
  if (!pair || !holdout || !output || !runUrl) {
    throw new Error("Use --list, or --pair <index> --holdout <file> --output <new-directory> --run-url <url>.");
  }
  const driver = installedDrivers.find(({ name }) => name === config.cohort[Number(pair)]?.agent);
  if (!driver) throw new Error("Unknown cohort pair.");
  const summary = await captureCohort({
    config,
    pair: Number(pair),
    driver,
    holdout: await readHoldout(await privatePath(holdout)),
    output,
    runUrl,
    offingCommit: checkoutCommit(),
    asOf: new Date().toISOString().slice(0, 10),
  });
  process.stdout.write(`Captured ${summary.attempts} attempts for $${summary.spentUsd.toFixed(2)}.\n`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    await main();
  } catch (error) {
    process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
    process.exitCode = 1;
  }
}
