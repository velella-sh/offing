import { posix } from "node:path";

import { isMap, isScalar, isSeq } from "yaml";
import type { Document, Scalar, YAMLMap } from "yaml";

import { jobEntries, resolveInput } from "../detectors/github-actions-matrix.js";
import { setupRuntimeInputs } from "../detectors/github-actions-node.js";
import type { WorkflowSnapshot } from "./actions.js";
import type { UpgradeOccurrence } from "./scope.js";

type Runtime = "node" | "python";

/** Preserve precision: 22 and 22.0 select different release lines. */
function literal(value: string): string | undefined {
  const match = /^(?:v|==)?(\d+(?:\.\d+){0,2})$/i.exec(value.trim());
  return match?.[1]
    ?.split(".")
    .map((part) => part.replace(/^0+(?=\d)/, ""))
    .join(".");
}

export function runtimeRef(value: string): Pick<UpgradeOccurrence, "declared" | "effective" | "unresolved"> {
  const effective = literal(value);
  if (effective !== undefined) return { declared: value, effective };
  return { declared: value, unresolved: value.includes("${{") ? "expression" : "range" };
}

export function workflowWorkspace(value: unknown): string | undefined {
  if (typeof value !== "string" || !/^[\w./-]+$/.test(value)) return undefined;
  const path = posix.normalize(value).replace(/\/$/, "") || ".";
  return path.startsWith("/") || path === ".." || path.startsWith("../") ? undefined : path;
}

function defaultDirectory(map: YAMLMap): unknown {
  const defaults = map.get("defaults", true);
  const run = isMap(defaults) ? defaults.get("run", true) : undefined;
  return isMap(run) ? run.get("working-directory") : undefined;
}

function sourceStep(step: unknown, version: Scalar): step is YAMLMap {
  if (!isMap(step) || !step.range || !version.range) return false;
  return step.range[0] <= version.range[0] && step.range[1] >= version.range[1];
}

function setupSlot(document: Document, version: Scalar) {
  const root = document.contents;
  if (!isMap(root)) return undefined;
  for (const { key, value } of jobEntries(root)) {
    if (!isMap(value)) continue;
    const steps = value.get("steps", true);
    if (!isSeq(steps)) continue;
    const step = steps.items.find((candidate) => sourceStep(candidate, version));
    if (!isMap(step)) continue;
    const job = isScalar(key) ? String(key.value) : "composite";
    const workspace = workflowWorkspace(defaultDirectory(value) ?? defaultDirectory(root) ?? ".");
    if (workspace === undefined) return undefined;
    const id = step.get("id");
    const name = step.get("name");
    const slot = typeof id === "string" ? `id:${id}` : typeof name === "string" ? `name:${name}` : "anonymous";
    return {
      workspace,
      slot,
      job,
      restricted:
        step.has("if") || step.get("continue-on-error") === true || typeof step.get("continue-on-error") === "string",
    };
  }
  return undefined;
}

export function workflowRuntimeInputs(file: WorkflowSnapshot, runtime: Runtime) {
  return setupRuntimeInputs(file.contents, runtime).inputs.flatMap(({ version, scope }) => {
    const owner = setupSlot(scope.document, version);
    if (!owner) return [];
    const values = resolveInput(scope, version);
    return [{ owner, values, setupLine: scope.lines.linePos(version.range?.[0] ?? 0).line }];
  });
}

export function workflowRuntimeOccurrences(file: WorkflowSnapshot, runtime: Runtime): UpgradeOccurrence[] {
  return workflowRuntimeInputs(file, runtime).flatMap(({ owner, values }) => {
    const mixed = new Set(values.filter((value) => !value.expression).map((value) => value.value)).size > 1;
    return values.map(({ value, line, expression }) => ({
      ecosystem: runtime,
      identity: runtime,
      workspace: owner.workspace,
      job: owner.job,
      slot: JSON.stringify([file.path, owner.job, owner.slot]),
      source: file.path.startsWith(".github/workflows/") ? "workflow" : "composite",
      location: { path: file.path, line },
      ...runtimeRef(value),
      ...(expression ? { unresolved: "expression" as const } : {}),
      ...(mixed && !expression ? { exception: "mixed-versions" as const } : {}),
      ...(file.via ? { via: file.via } : {}),
    }));
  });
}
