import { createHash } from "node:crypto";
import { posix } from "node:path";
import { parseDocument } from "yaml";
import { CONFIG_FILE_NAME } from "../config.js";
import { lockfilePath } from "../actions-lockfile/reader.js";
import { record } from "../github-api-values.js";

const workflowFile = /^\.github\/workflows\/[^/]+\.ya?ml$/i;
const actionFile = /(?:^|\/)action\.ya?ml$/i;
/** Files that only state a runtime version; a manifest named as a version file changes more than the job. */
const versionFile =
  /(?:^|\/)(?:\.nvmrc|\.node-version|\.python-version|\.ruby-version|\.java-version|\.tool-versions)$/;

export function graphFile(path: string): boolean {
  return workflowFile.test(path) || actionFile.test(path) || versionFile.test(path) || path === lockfilePath;
}

export interface AffectedInput {
  /** Paths that differ between the two commits, deletions included. */
  changed: readonly string[];
  /** Every path of each commit, with the text of its workflow and action metadata files. */
  base: ReadonlyMap<string, string | undefined>;
  head: ReadonlyMap<string, string | undefined>;
}

export type AffectedPlan =
  | { mode: "incremental"; files: string[]; jobs: { workflow: string; job: string }[] }
  | { mode: "full"; reasons: string[] };

/**
 * One reference out of a workflow or action file; `job` is empty inside a composite action, and `to` is empty on the
 * entry that only records that a job exists.
 */
interface Edge {
  job: string;
  to: string;
}

const mapping = (value: unknown): Record<string, unknown> => record(value) ?? {};

function list(value: unknown): unknown[] {
  return Array.isArray(value) ? value : [];
}

class Unknown extends Error {}

function localTarget(uses: string, paths: ReadonlySet<string>): string {
  const path = posix.normalize(uses).replace(/\/$/, "");
  const target = [path, posix.join(path, "action.yml"), posix.join(path, "action.yaml")].find(
    (candidate) => graphFile(candidate) && paths.has(candidate),
  );
  if (!target) throw new Unknown("unresolved-local-reference");
  return target;
}

function usesTarget(uses: unknown, paths: ReadonlySet<string>): string | undefined {
  if (typeof uses !== "string") return undefined;
  if (uses.includes("${{")) throw new Unknown("expression-reference");
  return uses.startsWith("./") ? localTarget(uses, paths) : undefined;
}

function inputTargets(inputs: unknown, paths: ReadonlySet<string>): string[] {
  return Object.entries(mapping(inputs))
    .filter(([name]) => name.endsWith("-version-file"))
    .map(([, value]) => {
      if (typeof value !== "string" || value.includes("${{")) throw new Unknown("expression-reference");
      const path = posix.normalize(value);
      if (!versionFile.test(path) || !paths.has(path)) throw new Unknown("unsupported-version-file");
      return path;
    });
}

function stepEdges(job: string, steps: unknown, paths: ReadonlySet<string>): Edge[] {
  return list(steps).flatMap((step) => {
    const { uses, with: inputs } = mapping(step);
    const called = usesTarget(uses, paths);
    return [...(called ? [called] : []), ...inputTargets(inputs, paths)].map((to) => ({ job, to }));
  });
}

function fileEdges(contents: string, paths: ReadonlySet<string>): Edge[] {
  const document = parseDocument(contents);
  if (document.errors.length) throw new Unknown("unreadable-workflow");
  const { jobs, runs } = mapping(document.toJS());
  const inJobs = Object.entries(mapping(jobs)).flatMap(([job, value]) => {
    const { uses, steps } = mapping(value);
    const called = usesTarget(uses, paths);
    return [{ job, to: called ?? "" }, ...stepEdges(job, steps, paths)];
  });
  return [...inJobs, ...stepEdges("", mapping(runs)["steps"], paths)];
}

/** The references of both commits together, so a removed dependency still leads back to its caller. */
function references({ base, head }: AffectedInput): Map<string, Edge[]> {
  const paths = new Set([...base.keys(), ...head.keys()]);
  const edges = new Map<string, Edge[]>();
  for (const [path, contents] of [...base, ...head]) {
    if (contents === undefined) continue;
    edges.set(path, [...(edges.get(path) ?? []), ...fileEdges(contents, paths)]);
  }
  return edges;
}

/** Grows `found` along `next` until nothing new is reached. */
function closure(found: Set<string>, next: (path: string) => Iterable<string>): Set<string> {
  for (const path of found) for (const linked of next(path)) found.add(linked);
  return found;
}

function incremental(input: AffectedInput): AffectedPlan {
  const edges = references(input);
  const paths = new Set([...input.base.keys(), ...input.head.keys()]);
  const changed = new Set(input.changed);
  // The lockfile scopes every workflow's dependencies, so a change to it reaches all of them.
  const relocked = changed.has(lockfilePath);
  if (relocked) for (const path of paths) if (workflowFile.test(path)) changed.add(path);
  const affected = closure(changed, (path) =>
    [...edges].filter(([, out]) => out.some(({ to }) => to === path)).map(([from]) => from),
  );
  const jobs = new Map<string, { workflow: string; job: string }>();
  for (const workflow of [...affected].filter((path) => workflowFile.test(path)).sort()) {
    const whole = input.changed.includes(workflow) || relocked;
    for (const { job, to } of edges.get(workflow) ?? []) {
      if (whole || affected.has(to)) jobs.set(JSON.stringify([workflow, job]), { workflow, job });
    }
  }
  const files = closure(new Set(affected), (path) => (edges.get(path) ?? []).flatMap(({ to }) => (to ? [to] : [])));
  if (files.size && paths.has(lockfilePath)) files.add(lockfilePath);
  return { mode: "incremental", files: [...files].sort(), jobs: [...jobs.values()] };
}

/** What a change can reach. Anything the Actions graph cannot account for asks for a full evaluation. */
export function planAffected(input: AffectedInput): AffectedPlan {
  const reasons = new Set<string>();
  if (input.base.has(CONFIG_FILE_NAME) || input.head.has(CONFIG_FILE_NAME)) {
    // shortcut: any repository config means full evaluation, since it may name policy and baseline files; resolve
    // those inputs into the plan if configured repositories need incremental review.
    reasons.add("repository-config");
  }
  if (input.changed.some((path) => !graphFile(path))) reasons.add("outside-actions-graph");
  if (reasons.size) return { mode: "full", reasons: [...reasons].sort() };
  try {
    return incremental(input);
  } catch (error) {
    if (error instanceof Unknown) return { mode: "full", reasons: [error.message] };
    throw error;
  }
}

/** Scope of a reusable decision: any change of content, contract, Offing, Ebb data or policy gives a new key. */
export function decisionScopeKey(scope: {
  content: readonly string[];
  contract: string;
  offingVersion: string;
  ebbDataVersion: string;
  policyDigest: string;
}): string {
  return createHash("sha256")
    .update(
      JSON.stringify([scope.content, scope.contract, scope.offingVersion, scope.ebbDataVersion, scope.policyDigest]),
    )
    .digest("hex");
}
