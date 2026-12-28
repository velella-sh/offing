// Rewrites the runner labels a job's `runs-on` names, written there or in the matrix values that feed it.
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import { LineCounter, isMap, isScalar, isSeq, parseDocument, visit } from "yaml";
import type { Document, Scalar, YAMLMap, YAMLSeq } from "yaml";

import { expandMatrix } from "../../../detectors/github-actions-matrix.js";
import { labelNodes, runnerRuleIndex } from "../../../detectors/github-actions-runners.js";
import type { Finding } from "../../../domain.js";
import { loadDataFile } from "../../../ebb-data.js";
import type { Refuse } from "../../types.js";
import { applyEdits } from "./edits.js";
import type { Edit } from "./edits.js";

/** A replacement Offing may write: one GitHub-hosted label, optionally "or later". Anything else is prose. */
const LABEL_REPLACEMENT = /^((?:ubuntu|windows|macos)-[a-z0-9.-]*[a-z0-9])(?: or later)?$/i;
const MATRIX_EXPRESSION = /^\$\{\{\s*matrix\.([A-Za-z0-9_-]+)\s*\}\}$/;

type Literal = Scalar<string> & { range: NonNullable<Scalar["range"]> };

/** One place a job writes runner labels: a `runs-on` label, or every value of the matrix key that feeds it. */
interface Source {
  job: YAMLMap;
  labels: Literal[];
  /** The list that may lose an item instead of holding a label twice. */
  list?: YAMLSeq | undefined;
  /** `include` and `exclude` values of the key; they are rewritten and never dropped. */
  rules: Literal[];
  matrix: boolean;
}

function literal(node: unknown): node is Literal {
  return (
    isScalar(node) &&
    typeof node.value === "string" &&
    !!node.range &&
    !node.tag &&
    (node.type === "PLAIN" || node.type === "QUOTE_SINGLE" || node.type === "QUOTE_DOUBLE")
  );
}

function matrixSource(job: YAMLMap, key: string): Source | undefined {
  const strategy = job.get("strategy", true);
  const matrix = isMap(strategy) ? strategy.get("matrix", true) : undefined;
  if (!isMap(matrix)) return undefined;
  const vector = matrix.get(key, true);
  const list = isSeq(vector) ? vector : undefined;
  const rules = ["include", "exclude"].flatMap((name) => {
    const entries = matrix.get(name, true);
    return isSeq(entries)
      ? entries.items.flatMap((entry) => {
          const value = isMap(entry) ? entry.get(key, true) : undefined;
          return literal(value) ? [value] : [];
        })
      : [];
  });
  return { job, list, labels: list ? list.items.filter(literal) : [], rules, matrix: true };
}

function sourcesOf(document: Document): Source[] {
  const jobs = isMap(document.contents) ? document.contents.get("jobs", true) : undefined;
  if (!isMap(jobs)) return [];
  return jobs.items.flatMap(({ value: job }) => {
    if (!isMap(job)) return [];
    const nodes = labelNodes(job.get("runs-on", true), document).filter(literal);
    if (nodes.some(({ value }) => value.toLowerCase() === "self-hosted")) return [];
    const keys = nodes.flatMap(({ value }) => MATRIX_EXPRESSION.exec(value.trim())?.[1] ?? []);
    return [{ job, labels: nodes, rules: [], matrix: false }, ...keys.flatMap((key) => matrixSource(job, key) ?? [])];
  });
}

/** How many combinations of the job's matrix repeat an earlier one. */
function duplicates(contents: string, job: number): number {
  const document = parseDocument(contents, { prettyErrors: false });
  const jobs = isMap(document.contents) ? document.contents.get("jobs", true) : undefined;
  const node = isMap(jobs) ? jobs.items[job]?.value : undefined;
  const combinations = isMap(node) ? (expandMatrix(document, node)?.combinations ?? []) : [];
  const keys = combinations.map((combination) =>
    JSON.stringify(
      [...combination]
        .map(([key, value]) => [key, value.toJS(document) as unknown] as const)
        .sort(([a], [b]) => a.localeCompare(b)),
    ),
  );
  return keys.length - new Set(keys).size;
}

/** Whether another value of the job, such as an `if:`, names the label and would stop matching it. */
function namedElsewhere(job: YAMLMap, label: string, edited: ReadonlySet<unknown>): boolean {
  const word = new RegExp(`(?<![\\w.-])${label.replaceAll(".", "\\.")}(?![\\w.-])`, "i");
  let found = false;
  visit(job, {
    Scalar(_, node) {
      if (!edited.has(node) && typeof node.value === "string" && word.test(node.value)) found = true;
    },
  });
  return found;
}

function rewrite(contents: string, node: Literal, next: string): Edit | undefined {
  const [start, end] = node.range;
  const raw = contents.slice(start, end);
  const replacement = raw.replace(node.value, next);
  return replacement === raw || raw.includes("\n") ? undefined : { start, end, replacement };
}

/** Removes one list item without touching its neighbours or a comment; undefined when that is not possible. */
function removal(contents: string, list: YAMLSeq, node: Literal): Edit | undefined {
  const index = list.items.indexOf(node);
  const [start, end] = node.range;
  if (list.flow) {
    const previous = list.items[index - 1];
    const following = list.items[index + 1];
    const span = literal(previous)
      ? { start: previous.range[1], end }
      : literal(following)
        ? { start, end: following.range[0] }
        : undefined;
    return span && !contents.slice(span.start, span.end).includes("\n") ? { ...span, replacement: "" } : undefined;
  }
  const from = contents.lastIndexOf("\n", start) + 1;
  const to = contents.indexOf("\n", end) + 1;
  const bare = /^\s*-\s+$/.test(contents.slice(from, start)) && contents.slice(end, to).trim() === "";
  return bare ? { start: from, end: to, replacement: "" } : undefined;
}

/** The edits that move one label of one source to `next`, or why they cannot be made. */
function editsFor(contents: string, source: Source, label: string, next: string): Edit[] | string {
  const same = (value: string, other: string) => value.trim().toLowerCase() === other.toLowerCase();
  const old = source.labels.filter((node) => same(node.value, label));
  const rules = source.rules.filter((node) => same(node.value, label));
  const nodes = [...old, ...rules];
  if (nodes.some((node) => node.anchor)) return "The runner label carries a YAML anchor.";
  if (source.matrix && namedElsewhere(source.job, label, new Set(nodes)))
    return `The job names ${label} outside the matrix values, so rewriting them could change what it does.`;
  const present = source.labels.some((node) => same(node.value, next));
  const dropped = source.list ? old.slice(present ? 0 : 1) : [];
  if (dropped.length > 0 && [...source.rules].some((node) => same(node.value, label) || same(node.value, next)))
    return `${next} would repeat a matrix combination, and \`include\` or \`exclude\` depends on these values.`;
  if (!source.matrix && present) return `\`runs-on\` already lists ${next}.`;
  const edits = nodes.map((node) =>
    source.list && dropped.includes(node) ? removal(contents, source.list, node) : rewrite(contents, node, next),
  );
  return edits.every((edit) => edit !== undefined)
    ? edits
    : "The runner label is written in a form Offing cannot edit without changing the formatting.";
}

async function rulesByLabel(): Promise<Map<string, RegistryV2Rule>> {
  return runnerRuleIndex(validateRegistryV2(await loadDataFile("registry/github-actions.json")).rules);
}

interface JobPlan {
  edits: Map<number, Edit>;
  findings: Set<Finding>;
}

interface Workflow {
  contents: string;
  lines: LineCounter;
  sources: Source[];
  rules: ReadonlyMap<string, RegistryV2Rule>;
}

/** Adds the edits one finding needs to each job that writes its label; returns why none could be planned. */
function planFinding(workflow: Workflow, finding: Finding, planned: Map<YAMLMap, JobPlan>): string | undefined {
  const next = LABEL_REPLACEMENT.exec(finding.replacement ?? "")?.[1];
  let reason: string | undefined =
    "The line does not write the runner label as a literal value that Offing can rewrite.";
  for (const source of workflow.sources) {
    const node = [...source.labels, ...source.rules].find(
      (item) =>
        workflow.lines.linePos(item.range[0]).line === finding.location.line &&
        workflow.rules.get(item.value.trim().toLowerCase())?.id === finding.ruleId,
    );
    if (!node) continue;
    const edits = next
      ? editsFor(workflow.contents, source, node.value.trim(), next)
      : "The rule names no replacement runner label.";
    if (typeof edits === "string") return edits;
    const plan = planned.get(source.job) ?? { edits: new Map<number, Edit>(), findings: new Set<Finding>() };
    for (const edit of edits) plan.edits.set(edit.start, edit);
    plan.findings.add(finding);
    planned.set(source.job, plan);
    reason = undefined;
  }
  return reason;
}

/** The planned edits of every job whose matrix they do not make repeat a combination. */
function distinctEdits(
  contents: string,
  document: Document,
  planned: ReadonlyMap<YAMLMap, JobPlan>,
  decline: (finding: Finding, reason: string) => void,
): Edit[] {
  const jobs = isMap(document.contents) ? document.contents.get("jobs", true) : undefined;
  const all = new Map<number, Edit>();
  for (const [job, plan] of planned) {
    const index = isMap(jobs) ? jobs.items.findIndex((pair) => pair.value === job) : -1;
    const edits = [...plan.edits.values()];
    if (duplicates(applyEdits(contents, edits), index) > duplicates(contents, index)) {
      for (const finding of plan.findings) decline(finding, "The new label would repeat a matrix combination.");
      continue;
    }
    for (const edit of edits) all.set(edit.start, edit);
  }
  return [...all.values()];
}

export async function planRunnerLabels(
  contents: string,
  findings: readonly Finding[],
  refuse: Refuse | undefined,
): Promise<Edit[]> {
  if (findings.length === 0) return [];
  const lines = new LineCounter();
  const document = parseDocument(contents, { lineCounter: lines, prettyErrors: false });
  let aliased = false;
  visit(document, {
    Alias: () => {
      aliased = true;
    },
  });
  if (aliased) {
    for (const finding of findings) refuse?.(finding, "The workflow uses YAML aliases.");
    return [];
  }
  const workflow = { contents, lines, sources: sourcesOf(document), rules: await rulesByLabel() };
  const planned = new Map<YAMLMap, JobPlan>();
  for (const finding of findings) {
    const reason = planFinding(workflow, finding, planned);
    if (reason !== undefined) refuse?.(finding, reason);
  }
  return distinctEdits(contents, document, planned, (finding, reason) => refuse?.(finding, reason));
}
