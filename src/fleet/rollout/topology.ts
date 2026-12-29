import { isMap, isScalar, isSeq, parseDocument, visit } from "yaml";

export interface WorkflowLocation {
  readonly repository: string;
  readonly commit: string;
  readonly path: string;
}

export type TopologyIssue =
  "cycle" | "depth-limit" | "call-limit" | "invalid-workflow" | "missing-workflow" | "inaccessible" | "unsupported-ref";

type Inputs = ReadonlyMap<string, string>;
type NodeUse = { readonly uses: string; readonly inputs: Inputs };
type Workflow = {
  readonly standalone: boolean;
  readonly callable: boolean;
  readonly defaults: Inputs;
  readonly actions: readonly NodeUse[];
  readonly calls: readonly NodeUse[];
};

export type WorkflowTree = ReadonlyMap<string, Workflow | null>;
type CallLocation = WorkflowLocation & { readonly reference?: string };
export type ResolveWorkflowRef = (repository: string, ref: string) => Promise<string | undefined>;
interface TopologyReader {
  readonly read: ReadWorkflowTree;
  readonly resolveRef: ResolveWorkflowRef | undefined;
}

export type ReadWorkflowTree = (location: WorkflowLocation) => Promise<WorkflowTree | undefined>;

export interface Installation {
  readonly source: WorkflowLocation;
  readonly actionPin: string;
  readonly policy: Readonly<Record<string, string>>;
  readonly via: readonly CallLocation[];
  readonly movingReference: boolean;
}

export const workflowPath = /^\.github\/workflows\/[^/]+\.ya?ml$/iu;
const externalWorkflow = /^([a-z\d][a-z\d-]*\/[a-z\d_.-]+)\/(\.github\/workflows\/[^@]+)@([a-z\d][a-z\d/_.-]*)$/iu;
const actionRef = /^velella-sh\/offing@([a-z\d][a-z\d/_.-]*)$/iu;
const inputRef = /^\$\{\{\s*inputs\.([a-z\d_-]+)\s*\}\}$/iu;
const policyKeys = ["mode", "fail-on-severity", "baseline", "path", "paths"] as const;

function child(value: unknown, key: string): unknown {
  return isMap(value) ? value.get(key, true) : undefined;
}

function strings(value: unknown, defaults: boolean): Inputs {
  if (!isMap(value)) return new Map();
  const inputs = new Map<string, string>();
  for (const { key, value: entry } of value.items) {
    if (!isScalar(key) || typeof key.value !== "string") continue;
    const input = defaults ? child(entry, "default") : entry;
    if (isScalar(input) && typeof input.value === "string") inputs.set(key.value, input.value);
  }
  return inputs;
}

function use(value: unknown): NodeUse[] {
  const ref = child(value, "uses");
  if (!isScalar(ref) || typeof ref.value !== "string") return [];
  return [{ uses: ref.value, inputs: strings(child(value, "with"), false) }];
}

function events(value: unknown): string[] {
  const entries = isMap(value) ? value.items.map(({ key }) => key) : isSeq(value) ? value.items : [value];
  return entries.flatMap((entry) => (isScalar(entry) && typeof entry.value === "string" ? [entry.value] : []));
}

export function parseRolloutWorkflow(source: string): Workflow | null {
  const document = parseDocument(source, { merge: false, prettyErrors: false });
  const jobs = child(document.contents, "jobs");
  if (document.errors.length > 0 || !isMap(jobs)) return null;
  let alias = false;
  visit(document, {
    Alias() {
      alias = true;
      return visit.BREAK;
    },
  });
  if (alias) return null;
  const on = child(document.contents, "on");
  const triggers = events(on);
  if (triggers.length === 0) return null;
  return {
    standalone: triggers.some((trigger) => trigger !== "workflow_call"),
    callable: triggers.includes("workflow_call"),
    defaults: strings(child(child(on, "workflow_call"), "inputs"), true),
    actions: jobs.items.flatMap(({ value }) => {
      const steps = child(value, "steps");
      return isSeq(steps) ? steps.items.flatMap(use) : [];
    }),
    calls: jobs.items.flatMap(({ value }) => use(value)),
  };
}

function target(ref: string, source: WorkflowLocation): CallLocation | undefined {
  if (ref.startsWith("./") && workflowPath.test(ref.slice(2))) return { ...source, path: ref.slice(2) };
  const [, repository, path, reference] = externalWorkflow.exec(ref) ?? [];
  if (!repository || !path || !reference || !workflowPath.test(path)) return undefined;
  const name = repository.toLowerCase();
  return /^[a-f\d]{40}$/iu.test(reference)
    ? { repository: name, path, commit: reference.toLowerCase() }
    : { repository: name, path, commit: "", reference };
}

function resolveInputs(values: Inputs, inherited: Inputs): Inputs {
  return new Map(
    [...values].map(([key, value]) => {
      const input = inputRef.exec(value)?.[1];
      return [key, input === undefined ? value : (inherited.get(input) ?? value)];
    }),
  );
}

function recordInstallations(workflow: Workflow, source: CallLocation, inputs: Inputs, via: readonly CallLocation[]) {
  return workflow.actions.flatMap((step): Installation[] => {
    const actionPin = actionRef.exec(step.uses)?.[1];
    if (!actionPin) return [];
    const policy = Object.fromEntries(
      [...resolveInputs(step.inputs, inputs)].filter(([key]) => policyKeys.some((policyKey) => policyKey === key)),
    );
    return [
      {
        source,
        actionPin,
        policy,
        via,
        movingReference: [...via, source].some(({ reference }) => reference !== undefined),
      },
    ];
  });
}

export function workflowKey({ repository, commit, path }: WorkflowLocation): string {
  return `${repository}@${commit}:${path}`;
}

interface Topology {
  readonly installations: Installation[];
  readonly issues: Set<TopologyIssue>;
  remainingCalls: number;
}

async function pinnedTarget(
  call: NodeUse,
  source: CallLocation,
  { resolveRef }: TopologyReader,
  topology: Topology,
): Promise<CallLocation | undefined> {
  const location = target(call.uses, source);
  if (!location || (location.reference && !resolveRef)) {
    topology.issues.add("unsupported-ref");
    return undefined;
  }
  if (!location.reference) return location;
  const commit = await resolveRef?.(location.repository, location.reference);
  if (!commit) {
    topology.issues.add("inaccessible");
    return undefined;
  }
  return { ...location, commit };
}

async function follow(
  call: NodeUse,
  source: CallLocation,
  inputs: Inputs,
  via: readonly CallLocation[],
  reader: TopologyReader,
  maxDepth: number,
  topology: Topology,
): Promise<void> {
  if (topology.remainingCalls === 0) {
    topology.issues.add("call-limit");
    return;
  }
  topology.remainingCalls--;
  if (via.length >= maxDepth) {
    topology.issues.add("depth-limit");
    return;
  }
  const location = await pinnedTarget(call, source, reader, topology);
  if (!location) return;
  const chain = [...via, source];
  if (chain.some((entry) => workflowKey(entry) === workflowKey(location))) {
    topology.issues.add("cycle");
    return;
  }
  const tree = await reader.read(location);
  const workflow = tree?.get(location.path);
  if (!workflow?.callable) {
    topology.issues.add(
      tree === undefined ? "inaccessible" : workflow === undefined ? "missing-workflow" : "invalid-workflow",
    );
    return;
  }
  await trace(workflow, location, resolveInputs(call.inputs, inputs), chain, reader, maxDepth, topology);
}

async function trace(
  workflow: Workflow,
  location: CallLocation,
  values: Inputs,
  via: readonly CallLocation[],
  reader: TopologyReader,
  maxDepth: number,
  topology: Topology,
): Promise<void> {
  const inputs = new Map([...workflow.defaults, ...values]);
  topology.installations.push(...recordInstallations(workflow, location, inputs, via));
  for (const call of workflow.calls) await follow(call, location, inputs, via, reader, maxDepth, topology);
}

export async function resolveTopology(
  root: Omit<WorkflowLocation, "path">,
  tree: WorkflowTree,
  reader: TopologyReader,
  maxDepth: number,
): Promise<Topology> {
  const topology: Topology = { installations: [], issues: new Set(), remainingCalls: 512 };
  for (const [path, workflow] of tree) {
    if (workflow === null) topology.issues.add("invalid-workflow");
    if (workflow?.standalone) await trace(workflow, { ...root, path }, new Map(), [], reader, maxDepth, topology);
  }
  return topology;
}
