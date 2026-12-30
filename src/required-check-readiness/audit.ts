import { isNode, LineCounter, parseDocument } from "yaml";
import type { RulesEvidence } from "./rules.js";

type Mapping = Record<string, unknown>;
export interface WorkflowSource {
  path: string;
  source: string;
}
export interface CheckContext {
  name: string;
  path: string;
  line: number;
  pullRequest: boolean;
  mergeGroup: boolean;
  filtered: boolean;
  conditional: boolean;
  writePermissions: boolean;
}

export interface ReadinessRisk {
  code:
    | "unreadable-workflow"
    | "missing-check"
    | "ambiguous-check"
    | "missing-pull-request"
    | "missing-merge-group"
    | "trigger-filter"
    | "conditional-job"
    | "write-permissions";
  name: string;
  path?: string;
  line?: number;
}

const mapping = (value: unknown): Mapping =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? Object.fromEntries(Object.entries(value)) : {};
const owns = (object: Mapping, name: string): boolean => Object.hasOwn(object, name);
const writes = (input: unknown): boolean => input === "write-all" || Object.values(mapping(input)).includes("write");

function events(value: unknown): Mapping {
  if (typeof value === "string") return { [value]: null };
  if (Array.isArray(value))
    return Object.fromEntries(
      value.filter((item): item is string => typeof item === "string").map((event) => [event, null]),
    );
  return mapping(value);
}

function hasTriggerFilter(value: unknown): boolean {
  const keys = Object.keys(mapping(value));
  return keys.some((key) => /^(?:paths|branches|types)(?:-ignore)?$/u.test(key));
}

function contexts({ path, source }: WorkflowSource): CheckContext[] | undefined {
  const lines = new LineCounter();
  const doc = parseDocument(source, { lineCounter: lines });
  if (doc.errors.length > 0) return undefined;
  let workflow: Mapping;
  try {
    workflow = mapping(doc.toJS({ maxAliasCount: 20 }));
  } catch {
    return undefined;
  }
  const on = events(workflow.on);
  const jobs = mapping(workflow.jobs);
  return Object.entries(jobs).map(([id, value]) => {
    const job = mapping(value);
    const node = doc.getIn(["jobs", id], true);
    const offset = isNode(node) ? node.range?.[0] : undefined;
    return {
      name: typeof job.name === "string" && job.name ? job.name : id,
      path,
      line: offset === undefined ? 1 : lines.linePos(offset).line,
      pullRequest: owns(on, "pull_request") || owns(on, "pull_request_target"),
      mergeGroup: owns(on, "merge_group"),
      filtered: [on.pull_request, on.pull_request_target, on.merge_group].some(hasTriggerFilter),
      conditional: owns(job, "if") || owns(mapping(job.strategy), "matrix"),
      writePermissions: writes(job.permissions ?? workflow.permissions),
    };
  });
}

function risksFor(context: CheckContext, queue: boolean | null): ReadinessRisk[] {
  const { name, path, line } = context;
  const checks: [ReadinessRisk["code"], boolean][] = [
    ["missing-pull-request", !context.pullRequest],
    ["missing-merge-group", queue === true && !context.mergeGroup],
    ["trigger-filter", context.filtered],
    ["conditional-job", context.conditional],
    ["write-permissions", context.writePermissions],
  ];
  return checks.flatMap(([code, present]) => (present ? [{ code, name, path, line }] : []));
}

export function auditRequiredChecks(workflows: readonly WorkflowSource[], rules: RulesEvidence) {
  const risks: ReadinessRisk[] = [];
  const checks = [...workflows]
    .sort((a, b) => a.path.localeCompare(b.path))
    .flatMap((workflow) => {
      const parsed = contexts(workflow);
      if (!parsed) risks.push({ code: "unreadable-workflow", name: workflow.path, path: workflow.path });
      return parsed ?? [];
    });
  const expected = rules.status === "available" ? rules.value.checks : [];
  const queue = rules.status === "available" ? rules.value.queue : null;
  const names = new Set([...checks.map(({ name }) => name), ...expected]);
  for (const name of [...names].sort()) {
    const matching = checks.filter((context) => context.name === name);
    if (matching.length === 0) risks.push({ code: "missing-check", name });
    if (matching.length > 1) risks.push({ code: "ambiguous-check", name });
    for (const context of matching) risks.push(...risksFor(context, queue));
  }
  return { checks, rules, risks };
}
