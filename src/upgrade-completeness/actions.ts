import { lstat } from "node:fs/promises";
import { join, posix } from "node:path";

import { LineCounter, isMap, isScalar, isSeq, parseDocument } from "yaml";
import type { YAMLMap } from "yaml";

import { followLocalReferences } from "../detectors/github-actions-local.js";
import { jobEntries } from "../detectors/github-actions-matrix.js";
import { findWorkflowFiles, parseActionReferences } from "../detectors/github-actions.js";
import type { ActionReference } from "../detectors/github-actions.js";
import { DETECTOR_LIMITS } from "../sdk.js";
import type { UpgradeOccurrence } from "./scope.js";

export interface WorkflowSnapshot {
  path: string;
  contents: string;
  via?: readonly string[];
}

interface WorkflowContext {
  file: WorkflowSnapshot;
  lines: LineCounter;
  refs: ReadonlyMap<number, ActionReference>;
}

function readUse(context: WorkflowContext, node: YAMLMap, job: string, step: string): UpgradeOccurrence[] {
  const scalar = node.get("uses", true);
  if (!isScalar(scalar) || !scalar.range) return [];
  const line = context.lines.linePos(scalar.range[0]).line;
  if (typeof scalar.value !== "string") return [];
  const ref = context.refs.get(line) ?? parseActionReferences(`uses: ${scalar.value}`)[0];
  if (!ref) return [];
  const target = scalar.value.slice(0, scalar.value.lastIndexOf("@"));
  const [owner, repo, ...folder] = target.split("/");
  if (!owner || !repo || !/^[\w.-]+\/[\w.-]+$/.test(`${owner}/${repo}`)) return [];
  const identity = [owner.toLowerCase(), repo.toLowerCase(), ...folder].join("/");
  const { path, via } = context.file;
  const composite = !path.startsWith(".github/workflows/");
  return [
    {
      ecosystem: "actions",
      identity,
      workspace: ".",
      slot: JSON.stringify([path, job, step]),
      job,
      location: { path, line },
      declared: ref.ref,
      source: composite ? "composite" : "workflow",
      ...(ref.comment?.trim() === "# offing: upgrade-exception" ? { exception: "explicit-exception" as const } : {}),
      ...(via ? { via } : {}),
    },
  ];
}

function stepKey(step: YAMLMap): string {
  const id = step.get("id");
  if (typeof id === "string") return `id:${id}`;
  const name = step.get("name");
  return typeof name === "string" ? `name:${name}` : "anonymous";
}

export function actionOccurrences(file: WorkflowSnapshot): UpgradeOccurrence[] {
  const lines = new LineCounter();
  const document = parseDocument(file.contents, { lineCounter: lines, prettyErrors: false });
  if (document.errors.length || !isMap(document.contents)) return [];
  const refs = new Map(parseActionReferences(file.contents).map((ref) => [ref.line, ref]));
  const context = { file, lines, refs };
  return jobEntries(document.contents).flatMap(({ key, value }) => {
    if (!isMap(value)) return [];
    const job = isScalar(key) ? String(key.value) : posix.dirname(file.path);
    const steps = value.get("steps", true);
    return [
      ...readUse(context, value, job, "reusable-workflow"),
      ...(isSeq(steps)
        ? steps.items.flatMap((step) => (isMap(step) ? readUse(context, step, job, stepKey(step)) : []))
        : []),
    ];
  });
}

export async function workflowSnapshot(root: string): Promise<WorkflowSnapshot[]> {
  // Git archives can contain symlinks. Only traverse real workflow directories inside the extracted tree.
  for (const name of [".github", ".github/workflows"]) {
    const info = await lstat(join(root, name)).catch((error: NodeJS.ErrnoException) => {
      if (error.code !== "ENOENT") throw error;
      return undefined;
    });
    if (!info?.isDirectory()) return [];
  }
  const files = await findWorkflowFiles(root);
  const sizes = await Promise.all(files.map(async (file) => (await lstat(file)).size));
  const workflows = files.filter((_, index) => (sizes[index] ?? Infinity) <= DETECTOR_LIMITS.maximumFileBytes);
  const local = await followLocalReferences(root, workflows);
  return local.files.map((file) => {
    const via = local.chains.get(file.path);
    return via ? { ...file, via } : file;
  });
}

/** Resolve local targets using repository-relative POSIX paths and the same action.yml preference as the traversal. */
export function localActionCalls(file: WorkflowSnapshot, available: ReadonlySet<string>) {
  const document = parseDocument(file.contents, { prettyErrors: false });
  if (document.errors.length || !isMap(document.contents)) return [];
  return jobEntries(document.contents).flatMap(({ value }) => {
    if (!isMap(value)) return [];
    const sequence = value.get("steps", true);
    const steps = isSeq(sequence) ? sequence.items : [];
    return [value, ...steps].flatMap((step) => localCall(step, available));
  });
}

function localCall(step: unknown, available: ReadonlySet<string>): { path: string; ref: string }[] {
  const ref = isMap(step) ? step.get("uses") : undefined;
  if (typeof ref !== "string" || !/^[.$]\//.test(ref)) return [];
  const name = posix.normalize(ref.slice(2));
  const candidates = /\.ya?ml$/i.test(name)
    ? [name]
    : ["action.yml", "action.yaml"].map((file) => posix.join(name, file));
  const path = candidates.find((candidate) => available.has(candidate));
  return path ? [{ path, ref }] : [];
}
