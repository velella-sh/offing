import { isMap, isNode, isSeq, parseDocument, type YAMLSeq } from "yaml";
import { z } from "zod/v4";
import { parseRolloutWorkflow, workflowPath } from "../fleet/rollout/topology.js";
import type { InstallationMode } from "./contracts.js";
import { readAdoptionFile } from "./files.js";
import { digest, offingStep } from "./workflow.js";

const marker = /^[ \t]*# Offing managed step v1 ([a-f\d]{64})\r?\n([\s\S]*?)^[ \t]*# Offing managed step end\r?\n/gmu;
const header = /# Offing managed step v1 /gu;

const readOnly = z.union([
  z.literal("read-all"),
  z.looseObject({ contents: z.literal("read") }).refine((all) => Object.values(all).every((v) => v !== "write")),
]);
const workflowShape = z.looseObject({
  on: z.union([z.string(), z.array(z.string()), z.record(z.string(), z.unknown())]),
  permissions: z.unknown().optional(),
  jobs: z.record(z.string(), z.unknown()),
});
const jobShape = z.looseObject({
  "runs-on": z.unknown().refine((value) => value !== undefined),
  permissions: z.unknown().optional(),
  container: z.undefined().optional(),
  steps: z.array(z.looseObject({ uses: z.string().optional(), with: z.record(z.string(), z.unknown()).optional() })),
});

export interface JobTarget {
  readonly path: string;
  readonly job: string;
}

export function jobTarget(value: string): JobTarget | undefined {
  const [path = "", job = "", ...rest] = value.split("#");
  return workflowPath.test(path) && /^[A-Za-z_][\w-]*$/u.test(job) && rest.length === 0 ? { path, job } : undefined;
}

export interface ManagedStep {
  readonly start: number;
  readonly end: number;
  readonly intact: boolean;
}

/** The managed step blocks in one workflow; a marker without its pair counts as modified. */
export function managedSteps(source: string): ManagedStep[] {
  const found = [...source.matchAll(marker)].map((match) => ({
    start: match.index,
    end: match.index + match[0].length,
    intact: digest(match[2] ?? "") === match[1],
  }));
  const headers = [...source.matchAll(header)].length;
  return headers === found.length ? found : [{ start: 0, end: 0, intact: false }];
}

/** The job's steps node, found by id or by the offset of the block already inside it. */
function stepsOf(source: string, at: string | number) {
  const jobs = parseDocument(source).get("jobs", true);
  if (!isMap(jobs)) return undefined;
  for (const { key, value } of jobs.items) {
    const steps = isMap(value) ? value.get("steps", true) : undefined;
    if (!isSeq(steps) || !steps.range) continue;
    const match = typeof at === "string" ? String(key) === at : steps.range[0] <= at && at <= steps.range[2];
    if (match) return { job: String(key), steps };
  }
  return undefined;
}

function jobOf(source: string, id: string) {
  if (!parseRolloutWorkflow(source)) return "The workflow cannot be read safely.";
  const workflow = workflowShape.safeParse(parseDocument(source).toJS());
  if (!workflow.success) return "The workflow cannot be read safely.";
  const { on } = workflow.data;
  const events = typeof on === "string" ? [on] : Array.isArray(on) ? on : Object.keys(on);
  if (!events.includes("pull_request") || events.includes("pull_request_target")) {
    return "The workflow must run on pull_request and not on pull_request_target.";
  }
  const job = jobShape.safeParse(workflow.data.jobs[id]);
  if (!job.success) return `Job ${id} needs runs-on and steps, and no container.`;
  if (!readOnly.safeParse(job.data.permissions ?? workflow.data.permissions).success) {
    return `Job ${id} needs explicit read-only permissions with contents: read.`;
  }
  return job.data;
}

/** Why this job cannot take the step without changing what the user wrote, or the checkout path it can use. */
function compatibility(source: string, id: string, mode: InstallationMode): { path?: string } | string {
  const job = jobOf(source, id);
  if (typeof job === "string") return job;
  const checkouts = job.steps.filter((step) => step.uses?.startsWith("actions/checkout@"));
  const inputs = checkouts[0]?.with ?? {};
  if (checkouts.length !== 1 || inputs.repository !== undefined || inputs.ref !== undefined) {
    return `Job ${id} needs exactly one checkout of the event commit.`;
  }
  if (mode !== "enforce" && String(inputs["fetch-depth"]) !== "0") {
    return `Job ${id} needs fetch-depth: 0 on its checkout to compare the pull request base.`;
  }
  const { path } = inputs;
  if (path === undefined) return {};
  if (typeof path !== "string" || path.includes("${{")) return `Job ${id} has a checkout path that is not literal.`;
  return { path };
}

function block(indent: string, mode: InstallationMode, scope: Record<string, unknown>, eol: string): string {
  const body = offingStep(mode, scope)
    .replace(/^(?=.)/gmu, indent)
    .replaceAll("\n", eol);
  return `${indent}# Offing managed step v1 ${digest(body)}${eol}${body}${indent}# Offing managed step end${eol}`;
}

/** Where the next step starts and how far it is indented. */
function insertionPoint(source: string, steps: YAMLSeq) {
  const [head, tail] = [steps.items[0], steps.items.at(-1)];
  const first = isNode(head) ? head.range?.[0] : undefined;
  const last = isNode(tail) ? tail.range?.[1] : undefined;
  if (steps.flow || first === undefined || last === undefined) return undefined;
  const indent = source.slice(source.lastIndexOf("\n", first) + 1, source.lastIndexOf("-", first));
  const offset = source[last - 1] === "\n" ? last : source.indexOf("\n", last) + 1;
  return offset > 0 && indent.trim() === "" ? { offset, indent } : undefined;
}

/** Append, replace or (mode `remove`) cut the managed block; every byte outside it stays as the user wrote it. */
export async function editStep(
  root: string,
  source: string,
  at: string | ManagedStep,
  mode: InstallationMode | "remove",
): Promise<string | { reason: string }> {
  const old = typeof at === "string" ? undefined : at;
  const without = old ? source.slice(0, old.start) + source.slice(old.end) : source;
  if (mode === "remove") return without;
  const found = stepsOf(without, typeof at === "string" ? at : at.start);
  if (!found) return { reason: "The job has no steps list to extend." };
  const checked = compatibility(without, found.job, mode);
  if (typeof checked === "string") return { reason: checked };
  const place = insertionPoint(without, found.steps);
  if (!place) return { reason: "The job's steps must be a block list that ends with a newline." };

  const baseline = `${checked.path ? `${checked.path}/` : ""}.offing-baseline.json`;
  const scope = {
    ...checked,
    ...(mode === "enforce" && (await readAdoptionFile(root, baseline)) !== null
      ? { baseline: ".offing-baseline.json" }
      : {}),
  };
  const eol = without.includes("\r\n") ? "\r\n" : "\n";
  const insert = old?.start ?? place.offset;
  const next = without.slice(0, insert) + block(place.indent, mode, scope, eol) + without.slice(insert);
  const added = stepsOf(next, found.job)?.steps.items.length === found.steps.items.length + 1;
  return added ? next : { reason: "The step could not be added without changing other YAML." };
}
