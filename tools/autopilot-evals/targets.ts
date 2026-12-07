import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { z } from "zod";

const slug = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})$/u;
const sha = z.string().regex(/^[\da-f]{40}$/u);
const whole = z.int().positive();

/** Drivers the released Offing Action can run unattended in an evaluation copy. */
export const supportedDrivers = ["claude"] as const;

const budget = z.strictObject({
  run: z.strictObject({ wallTimeMs: whole, turns: whole, tokens: whole, costCents: whole }),
  monthlyCostCents: whole,
});

const evaluationSchema = z.strictObject({
  account: z.string().regex(slug).nullable(),
  actionRef: sha.nullable(),
  driver: z.enum(supportedDrivers),
  workflow: z.string().regex(/^[a-z0-9][a-z0-9-]*\.yml$/u),
  budget: budget.nullable(),
});

const cohortSchema = z.object({
  repositories: z
    .array(
      z.object({
        repository: z.string().regex(/^[\w.-]+\/[\w.-]+$/u),
        commit: sha,
        wave: z.int().nonnegative(),
        finding: z.object({ id: z.string().min(1) }),
      }),
    )
    .min(1),
});

export type Evaluation = z.infer<typeof evaluationSchema>;
export type Budget = z.infer<typeof budget>;
export interface Row {
  id: string;
  repository: string;
  commit: string;
  wave: number;
  findingId: string;
  /** The evaluation copy, or null until the owner picks the evaluation account. */
  target: string | null;
}

/** Stable, lowercase row ID that also names the evaluation copy. */
export function rowId(repository: string): string {
  const id = repository
    .toLowerCase()
    .replace("/", "--")
    .replace(/[^a-z0-9-]/gu, "-");
  return /^[a-z]/u.test(id) ? id : `r-${id}`;
}

export function evaluationTarget(account: string, repository: string): string {
  return `${account}/${rowId(repository)}`;
}

export function parseEvaluation(input: unknown): Evaluation {
  return evaluationSchema.parse(input);
}

export function cohortRows(cohort: unknown, evaluation: Evaluation): Row[] {
  const rows = cohortSchema.parse(cohort).repositories.map((entry) => ({
    id: rowId(entry.repository),
    repository: entry.repository,
    commit: entry.commit,
    wave: entry.wave,
    findingId: entry.finding.id,
    target: evaluation.account === null ? null : evaluationTarget(evaluation.account, entry.repository),
  }));
  if (new Set(rows.map(({ id }) => id)).size !== rows.length) throw new Error("Cohort rows share an evaluation ID.");
  return rows;
}

export async function loadEvaluation(root: string) {
  const read = async (name: string): Promise<unknown> =>
    JSON.parse(await readFile(join(root, "benchmarks/autopilot-evals", name), "utf8"));
  const evaluation = parseEvaluation(await read("evaluation.json"));
  return { evaluation, rows: cohortRows(await read("cohort.json"), evaluation) };
}

/** Read `owner/repo` from a GitHub slug or a github.com HTTPS or SSH remote; null for anything else. */
export function parseTarget(reference: string): string | null {
  const patterns = [
    /^([\w.-]+\/[\w.-]+)$/u,
    /^https:\/\/(?:[^@/]+@)?github\.com\/([\w.-]+\/[\w.-]+?)(?:\.git)?\/?$/u,
    /^(?:ssh:\/\/)?git@github\.com[:/]([\w.-]+\/[\w.-]+?)(?:\.git)?$/u,
  ];
  for (const pattern of patterns) {
    const match = pattern.exec(reference);
    if (match?.[1] && !match[1].split("/").some((part) => part === "." || part === "..")) {
      return match[1].toLowerCase();
    }
  }
  return null;
}

export function allowedTargets(rows: readonly Row[]): Set<string> {
  return new Set(rows.flatMap(({ target }) => (target ? [target.toLowerCase()] : [])));
}

export function assertEvaluationTarget(reference: string, allowed: ReadonlySet<string>): string {
  const target = parseTarget(reference);
  if (!target || !allowed.has(target)) {
    throw new Error(`Refusing ${reference}: the target is not one of the evaluation copies.`);
  }
  return target;
}

function option(args: readonly string[], name: string): string | undefined {
  const index = args.indexOf(name);
  if (index >= 0) return args[index + 1];
  return args.find((arg) => arg.startsWith(`${name}=`))?.slice(name.length + 1);
}

const apiValueFlags = new Set([
  "-X",
  "--method",
  "-f",
  "-F",
  "--field",
  "--raw-field",
  "--jq",
  "-q",
  "-H",
  "--header",
  "--input",
  "--hostname",
  "--cache",
  "-t",
  "--template",
]);

/** The endpoint is the first `gh api` operand that is neither a flag nor a flag's value. */
function apiEndpoint(args: readonly string[]): string {
  for (let index = 1; index < args.length; index += 1) {
    const arg = args[index] ?? "";
    if (apiValueFlags.has(arg)) index += 1;
    else if (!arg.startsWith("-")) return arg.replace(/^\//u, "");
  }
  return "";
}

const readOnlyGh = new Set(["run list", "run view", "run watch", "run download"]);

function guardGh(args: readonly string[], allowed: ReadonlySet<string>): void {
  const [group, action, positional] = args;
  const verb = `${group ?? ""} ${action ?? ""}`;
  if (group === "api") {
    const path = apiEndpoint(args);
    const match = /^repos\/([\w.-]+\/[\w.-]+)(?:\/|$)/u.exec(path);
    const method = (option(args, "-X") ?? option(args, "--method") ?? "GET").toUpperCase();
    if (method === "GET" && !args.some((arg) => /^(?:-f|-F|--field|--raw-field|--input)/u.test(arg))) return;
    if (!match?.[1]) throw new Error(`Refusing gh api ${path}: only evaluation copy endpoints may change.`);
    assertEvaluationTarget(match[1], allowed);
    return;
  }
  if (verb === "repo create" || verb === "repo view") {
    assertEvaluationTarget(positional ?? "", allowed);
    return;
  }
  if (readOnlyGh.has(verb) || verb === "workflow run" || verb === "pr create") {
    assertEvaluationTarget(option(args, "--repo") ?? option(args, "-R") ?? "", allowed);
    return;
  }
  throw new Error(`Refusing gh ${verb.trim()}: the evaluation tool does not use it.`);
}

function guardGit(args: readonly string[], allowed: ReadonlySet<string>): void {
  const command = args.find((arg) => !arg.startsWith("-"));
  if (command !== "push") return;
  const operands = args.slice(args.indexOf("push") + 1).filter((arg) => !arg.startsWith("-"));
  if (operands.length < 2) throw new Error("Refusing git push without an explicit evaluation copy URL and refspec.");
  assertEvaluationTarget(operands[0] ?? "", allowed);
}

/**
 * Refuse any push, pull request, workflow dispatch, or repository change whose target is not an
 * evaluation copy. Every mutating command the evaluation tools run passes through this check.
 */
export function guardCommand(file: string, args: readonly string[], allowed: ReadonlySet<string>): void {
  if (file === "gh") guardGh(args, allowed);
  else if (file === "git") guardGit(args, allowed);
  else throw new Error(`Refusing ${file}: the evaluation tool runs only git and gh.`);
}
