import { createHash } from "node:crypto";
import { copyFile, mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import process from "node:process";
import { setTimeout as delay } from "node:timers/promises";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";

import { type Exec, guarded, runCommand } from "./exec.js";
import { allowedTargets, type Budget, type Evaluation, loadEvaluation, type Row, supportedDrivers } from "./targets.js";

type Driver = (typeof supportedDrivers)[number];
type Outcome = "green" | "stopped-by-budget" | "failed" | "excluded";
type JsonRecord = Record<string, unknown>;
export interface ResultRow {
  id: string;
  outcome: Outcome;
  run?: unknown;
  proof?: unknown;
  lastFailure?: { file: string; sha256: string };
}
export interface Options {
  repo?: string[];
  driver?: string;
  apply?: boolean;
  /** Rebuild results.json from the raw evidence already stored under results/runs/. */
  rebuild?: boolean;
  /** In a dry run, fail unless the owner-approved budget covers every selected row. */
  requireBudget?: boolean;
}
export interface Runtime {
  exec?: Exec;
  sleep?: (ms: number) => Promise<unknown>;
  now?: () => Date;
}

const resultsDirectory = "benchmarks/autopilot-evals/results";
const budgetStop = /^(run|turn)\.(turns|tokens|costCents|wallTimeMs)$/u;
const sha256 = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");

export function selectRows(rows: readonly Row[], options: Options): { rows: Row[]; driver: Driver } {
  const requested = options.driver ?? "claude";
  const driver = supportedDrivers.find((name) => name === requested);
  if (!driver) {
    throw new Error(`Unknown --driver ${requested}. Supported drivers: ${supportedDrivers.join(", ")}.`);
  }
  const wanted = options.repo ?? [];
  const unknown = wanted.filter((id) => !rows.some((row) => row.id === id));
  if (unknown.length) throw new Error(`Unknown --repo ${unknown.join(", ")}. Use an ID from the dry-run plan.`);
  return { rows: wanted.length ? rows.filter(({ id }) => wanted.includes(id)) : [...rows], driver };
}

/** Refuse a run whose worst case could exceed the owner's monthly cap. */
export function approvedBudget(evaluation: Evaluation, rows: number): Budget {
  const { budget, account } = evaluation;
  if (!account || !budget) {
    throw new Error("Set the owner-approved account and budget in benchmarks/autopilot-evals/evaluation.json first.");
  }
  if (rows * budget.run.costCents > budget.monthlyCostCents) {
    throw new Error(
      `${rows} rows at ${budget.run.costCents} cents each can exceed the ${budget.monthlyCostCents} cent monthly cap.`,
    );
  }
  return budget;
}

function record(value: unknown): JsonRecord | undefined {
  return value && typeof value === "object" && !Array.isArray(value) ? { ...value } : undefined;
}

async function checkPinnedCopy(exec: Exec, row: Row & { target: string }): Promise<string> {
  const listed = await exec("gh", [
    "api",
    `repos/${row.target}/commits/main`,
    "--jq",
    '[.sha] + [.parents[].sha] | join(" ")',
  ]);
  const [head, ...parents] = listed.trim().split(" ");
  if (!head || parents.length !== 1 || parents[0] !== row.commit) {
    throw new Error(`${row.target} main is not one evaluation commit on top of ${row.commit}.`);
  }
  return head;
}

async function findRun(
  exec: Exec,
  row: Row & { target: string },
  workflow: string,
  since: Date,
  runtime: Required<Runtime>,
) {
  for (let attempt = 0; attempt < 30; attempt += 1) {
    const listed: unknown = JSON.parse(
      await exec("gh", [
        "run",
        "list",
        "--repo",
        row.target,
        "--workflow",
        workflow,
        "--event",
        "workflow_dispatch",
        "--json",
        "databaseId,createdAt",
        "--limit",
        "10",
      ]),
    );
    const found = (Array.isArray(listed) ? listed : [])
      .map(record)
      .find((run) => typeof run?.createdAt === "string" && Date.parse(run.createdAt) >= since.getTime() - 5000);
    if (typeof found?.databaseId === "number") return String(found.databaseId);
    await runtime.sleep(10_000);
  }
  throw new Error(`No dispatched evaluation run appeared in ${row.target}.`);
}

async function readJson(path: string): Promise<unknown> {
  return readFile(path, "utf8").then(
    (text) => JSON.parse(text) as unknown,
    () => undefined,
  );
}

async function collect(download: string, destination: string) {
  await mkdir(destination, { recursive: true });
  let run: unknown;
  let proof: unknown;
  for (const artifact of await readdir(download)) {
    for (const name of await readdir(join(download, artifact))) {
      if (!/^[\w.-]+$/u.test(name)) continue;
      const source = join(download, artifact, name);
      await copyFile(source, join(destination, name));
      if (name === "autopilot-run.v1.json") run = await readJson(source);
      if (name === "offing-proof.json") proof = await readJson(source);
    }
  }
  return { run, proof };
}

export function classify(run: unknown, proof: unknown): Outcome {
  const state = record(run);
  if (!state) throw new Error("The evaluation run kept no Autopilot run record.");
  const transitions = Array.isArray(state.transitions) ? state.transitions : [];
  if (proof === undefined) {
    if (!transitions.includes("agent-turn")) return "excluded";
    throw new Error("The agent ran but the evaluation kept no proof; review the stored logs.");
  }
  if (state.state === "done") return "green";
  return budgetStop.test(typeof state.stopReason === "string" ? state.stopReason : "") ? "stopped-by-budget" : "failed";
}

async function failureLog(exec: Exec, row: Row & { target: string }, id: string, run: unknown): Promise<string> {
  const log = await exec("gh", ["run", "view", id, "--repo", row.target, "--log-failed"]).catch(() => "");
  const reason = record(run)?.stopReason;
  const stop = typeof reason === "string" ? reason : "unknown";
  return `Autopilot stop: ${stop}\nWorkflow run: https://github.com/${row.target}/actions/runs/${id}\n\n${log}`;
}

async function attempt(
  root: string,
  row: Row & { target: string },
  context: { evaluation: Evaluation; budget: Budget; driver: Driver; exec: Exec; runtime: Required<Runtime> },
): Promise<void> {
  const { exec, budget, evaluation, runtime } = context;
  const evaluationCommit = await checkPinnedCopy(exec, row);
  const since = runtime.now();
  const caps = budget.run;
  await exec("gh", [
    "workflow",
    "run",
    evaluation.workflow,
    "--repo",
    row.target,
    "--ref",
    "main",
    "-f",
    `wave=${row.wave}`,
    "-f",
    `wall-time-ms=${caps.wallTimeMs}`,
    "-f",
    `turns=${caps.turns}`,
    "-f",
    `tokens=${caps.tokens}`,
    "-f",
    `cost-cents=${caps.costCents}`,
  ]);
  const id = await findRun(exec, row, evaluation.workflow, since, runtime);
  await exec("gh", ["run", "watch", id, "--repo", row.target, "--exit-status"]).catch(() => "");
  const download = await mkdtemp(join(tmpdir(), "offing-autopilot-evals-"));
  try {
    await exec("gh", ["run", "download", id, "--repo", row.target, "--dir", download]);
    const destination = join(root, resultsDirectory, "runs", row.id);
    await rm(destination, { recursive: true, force: true });
    const { run, proof } = await collect(download, destination);
    const metadata = {
      repository: row.repository,
      commit: row.commit,
      evaluationCommit,
      wave: row.wave,
      finding: row.findingId,
      target: row.target,
      driver: context.driver,
      budget: caps,
      workflowRun: `https://github.com/${row.target}/actions/runs/${id}`,
    };
    await writeFile(join(destination, "evaluation.json"), `${JSON.stringify(metadata, null, 2)}\n`);
    const failure = join(root, resultsDirectory, `${row.id}.txt`);
    if (classify(run, proof) === "green") await rm(failure, { force: true });
    else await writeFile(failure, await failureLog(exec, row, id, run));
  } finally {
    await rm(download, { recursive: true, force: true });
  }
}

async function storedRow(root: string, id: string): Promise<ResultRow | undefined> {
  const directory = join(root, resultsDirectory, "runs", id);
  if ((await readJson(join(directory, "evaluation.json"))) === undefined) return undefined;
  const run = await readJson(join(directory, "autopilot-run.v1.json"));
  const proof = await readJson(join(directory, "offing-proof.json"));
  const outcome = classify(run, proof);
  const row: ResultRow = { id, outcome, ...(outcome === "excluded" ? {} : { run, proof }) };
  if (outcome === "green") return row;
  const log = await readFile(join(root, resultsDirectory, `${id}.txt`));
  return { ...row, lastFailure: { file: `${id}.txt`, sha256: sha256(log) } };
}

/** Derive results.json, in cohort order, from the raw evidence stored for each attempted row. */
export async function rebuildResults(
  root: string,
  order: readonly Row[],
): Promise<{ path: string; rows: ResultRow[] }> {
  const rows: ResultRow[] = [];
  for (const { id } of order) {
    const row = await storedRow(root, id);
    if (row) rows.push(row);
  }
  const path = join(root, resultsDirectory, "results.json");
  await mkdir(join(root, resultsDirectory), { recursive: true });
  await writeFile(path, `${JSON.stringify({ source: "public-cohort", rows }, null, 2)}\n`);
  return { path, rows };
}

export async function runAutopilotEvals(root: string, options: Options, runtime: Runtime = {}) {
  const { evaluation, rows } = await loadEvaluation(root);
  if (options.rebuild) return { mode: "rebuild" as const, results: (await rebuildResults(root, rows)).path };
  const selection = selectRows(rows, options);
  if (!options.apply) {
    if (options.requireBudget) approvedBudget(evaluation, selection.rows.length);
    return { mode: "dry-run" as const, driver: selection.driver, budget: evaluation.budget, rows: selection.rows };
  }
  const budget = approvedBudget(evaluation, selection.rows.length);
  const full: Required<Runtime> = { exec: runCommand, sleep: delay, now: () => new Date(), ...runtime };
  const exec = guarded(full.exec, allowedTargets(rows));
  const context = { evaluation, budget, driver: selection.driver, exec, runtime: full };
  for (const row of selection.rows) {
    if (!row.target) throw new Error(`No evaluation copy for ${row.id}.`);
    await attempt(root, { ...row, target: row.target }, context);
  }
  const { path: results, rows: stored } = await rebuildResults(root, rows);
  const attempted = new Set(selection.rows.map(({ id }) => id));
  return {
    mode: "apply" as const,
    driver: selection.driver,
    results,
    rows: stored.filter(({ id }) => attempted.has(id)).map(({ id, outcome }) => ({ id, outcome })),
  };
}

async function main(): Promise<void> {
  const { values } = parseArgs({
    options: {
      repo: { type: "string", multiple: true },
      driver: { type: "string" },
      apply: { type: "boolean" },
      rebuild: { type: "boolean" },
      "require-budget": { type: "boolean" },
    },
  });
  const summary = await runAutopilotEvals(resolve("."), {
    ...(values.repo ? { repo: values.repo } : {}),
    ...(values.driver ? { driver: values.driver } : {}),
    apply: values.apply === true,
    rebuild: values.rebuild === true,
    requireBudget: values["require-budget"] === true,
  });
  process.stdout.write(`${JSON.stringify(summary, null, 2)}\n`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  await main().catch((error: unknown) => {
    process.stderr.write(`autopilot-evals: ${error instanceof Error ? error.message : String(error)}\n`);
    process.exitCode = 1;
  });
}
