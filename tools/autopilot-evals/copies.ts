import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import process from "node:process";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";

import { type Exec, guarded, runCommand } from "./exec.js";
import { allowedTargets, type Evaluation, loadEvaluation, type Row } from "./targets.js";

/** Actions an evaluation copy may run: GitHub's own and the released Offing Action. */
const allowedActions = ["velella-sh/offing@*"];
const identity = ["-c", "user.name=Offing evaluation", "-c", "user.email=offing-evaluation@users.noreply.github.com"];

export interface CopyPlan {
  id: string;
  upstream: string;
  commit: string;
  target: string;
  workflow: string;
}

export function planCopies(evaluation: Evaluation, rows: readonly Row[]): CopyPlan[] {
  return rows.map((row) => {
    if (!row.target) throw new Error("Set account in benchmarks/autopilot-evals/evaluation.json first.");
    return {
      id: row.id,
      upstream: row.repository,
      commit: row.commit,
      target: row.target,
      workflow: `.github/workflows/${evaluation.workflow}`,
    };
  });
}

async function exists(exec: Exec, target: string): Promise<boolean> {
  return exec("gh", ["repo", "view", target, "--json", "name"]).then(
    () => true,
    () => false,
  );
}

async function pushPinnedCommit(exec: Exec, plan: CopyPlan, workflow: string, config: string): Promise<void> {
  const work = await mkdtemp(join(tmpdir(), "offing-autopilot-copy-"));
  try {
    await exec("git", ["init", "--quiet"], { cwd: work });
    await exec("git", ["fetch", "--quiet", "--no-tags", `https://github.com/${plan.upstream}.git`, plan.commit], {
      cwd: work,
    });
    await exec("git", ["checkout", "--quiet", "--detach", plan.commit], { cwd: work });
    await mkdir(join(work, ".github/workflows"), { recursive: true });
    await writeFile(join(work, plan.workflow), workflow, { flag: "wx" });
    // `wx` keeps a repository's own settings from being overwritten silently.
    await writeFile(join(work, ".offing.json"), config, { flag: "wx" });
    await exec("git", ["add", "--force", "--", plan.workflow, ".offing.json"], { cwd: work });
    await exec("git", [...identity, "commit", "--quiet", "-m", "ci: add the Offing Autopilot evaluation workflow"], {
      cwd: work,
    });
    await exec("git", ["push", "--quiet", `https://github.com/${plan.target}.git`, "HEAD:refs/heads/main"], {
      cwd: work,
    });
  } finally {
    await rm(work, { recursive: true, force: true });
  }
}

async function restrictActions(exec: Exec, plan: CopyPlan): Promise<void> {
  const base = `repos/${plan.target}/actions`;
  await exec("gh", ["api", "-X", "PUT", `${base}/permissions`, "-F", "enabled=true", "-f", "allowed_actions=selected"]);
  await exec("gh", [
    "api",
    "-X",
    "PUT",
    `${base}/permissions/selected-actions`,
    "-F",
    "github_owned_allowed=true",
    ...allowedActions.flatMap((pattern) => ["-f", `patterns_allowed[]=${pattern}`]),
  ]);
  const listed = await exec("gh", [
    "api",
    "--paginate",
    `${base}/workflows`,
    "--jq",
    ".workflows[] | [.id, .path] | @tsv",
  ]);
  for (const line of listed.split("\n").filter(Boolean)) {
    const [id, path] = line.split("\t");
    if (!id || !/^\d+$/u.test(id)) throw new Error(`Unexpected workflow listing for ${plan.target}.`);
    if (path === plan.workflow) continue;
    await exec("gh", ["api", "-X", "PUT", `${base}/workflows/${id}/disable`]);
  }
}

/** Create one evaluation copy with Actions off until every upstream workflow is disabled. */
export async function createCopy(
  exec: Exec,
  plan: CopyPlan,
  workflow: string,
  config: string,
): Promise<"created" | "exists"> {
  if (await exists(exec, plan.target)) return "exists";
  const description = `Offing Autopilot evaluation copy of ${plan.upstream} at ${plan.commit}`;
  await exec("gh", [
    "repo",
    "create",
    plan.target,
    "--public",
    "--disable-issues",
    "--disable-wiki",
    "--description",
    description,
  ]);
  await exec("gh", ["api", "-X", "PUT", `repos/${plan.target}/actions/permissions`, "-F", "enabled=false"]);
  await pushPinnedCommit(exec, plan, workflow, config);
  await restrictActions(exec, plan);
  return "created";
}

/** The copy's settings: the owner-approved run caps and a draft pull request for an unverified wave. */
export function copyConfig(evaluation: Evaluation): string {
  if (!evaluation.budget) throw new Error("Set budget in benchmarks/autopilot-evals/evaluation.json first.");
  const config = { autopilot: { budget: { run: evaluation.budget.run } }, action: { "autopilot-open-red": true } };
  return `${JSON.stringify(config, null, 2)}\n`;
}

export async function copyWorkflow(root: string, evaluation: Evaluation): Promise<string> {
  if (!evaluation.actionRef) throw new Error("Set actionRef in benchmarks/autopilot-evals/evaluation.json first.");
  const template = await readFile(join(root, "benchmarks/autopilot-evals/copy-workflow.yml"), "utf8");
  if (!template.includes("velella-sh/offing@OFFING_ACTION_REF"))
    throw new Error("Workflow template lost its Action pin.");
  return template.replace("velella-sh/offing@OFFING_ACTION_REF", `velella-sh/offing@${evaluation.actionRef}`);
}

export async function runCopies(root: string, options: { apply: boolean; repo?: string[] }, exec: Exec = runCommand) {
  const { evaluation, rows } = await loadEvaluation(root);
  const selected = options.repo?.length ? rows.filter(({ id }) => options.repo?.includes(id)) : rows;
  if (options.repo?.length && selected.length !== new Set(options.repo).size) throw new Error("Unknown --repo ID.");
  const plans = planCopies(evaluation, selected);
  if (!options.apply) return plans.map((plan) => ({ ...plan, status: "planned" as const }));
  const workflow = await copyWorkflow(root, evaluation);
  const config = copyConfig(evaluation);
  const run = guarded(exec, allowedTargets(rows));
  const results = [];
  for (const plan of plans) results.push({ ...plan, status: await createCopy(run, plan, workflow, config) });
  return results;
}

async function main(): Promise<void> {
  const { values } = parseArgs({ options: { apply: { type: "boolean" }, repo: { type: "string", multiple: true } } });
  const results = await runCopies(resolve("."), {
    apply: values.apply === true,
    ...(values.repo ? { repo: values.repo } : {}),
  });
  process.stdout.write(`${JSON.stringify(results, null, 2)}\n`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  await main().catch((error: unknown) => {
    process.stderr.write(`autopilot-evals: ${error instanceof Error ? error.message : String(error)}\n`);
    process.exitCode = 1;
  });
}
