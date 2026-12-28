import { isAlias, isMap, isScalar, isSeq, LineCounter, parseDocument } from "yaml";
import type { Document } from "yaml";
import type { RegistryV2Rule } from "@velella/ebb/registry";

import { ruleFinding } from "../rule-finding.js";
import { expandMatrix, matrixNote, resolveInput } from "./github-actions-matrix.js";
import type { InputScope } from "./github-actions-matrix.js";
import type { DetectorFinding, DetectorUnclassifiedReference } from "../sdk.js";

export interface RunnerLabel {
  value: string;
  line: number;
  /** The value is still an expression: nothing in the workflow gives it. */
  expression: boolean;
  /** The matrix combinations that give this label. */
  combinations?: string[];
}

/** The label nodes of one `runs-on` value: a string, a list, or the `labels` of a `group` mapping. */
export function labelNodes(value: unknown, document: Document): unknown[] {
  const node = isAlias(value) ? value.resolve(document) : value;
  if (isMap(node)) return labelNodes(node.get("labels", true), document);
  if (isSeq(node)) return node.items.map((item) => (isAlias(item) ? item.resolve(document) : item));
  return [node];
}

const NONE: ReadonlySet<string> = new Set();

/**
 * Every GitHub-hosted runner label of every job, with the line it is written on. `self-hosted` and the `declared`
 * labels (lower case) name the repository's own runners: a job that always asks for one is left out whole. The
 * workflow is parsed, never evaluated.
 */
export function runnerLabels(contents: string, declared: ReadonlySet<string> = NONE): RunnerLabel[] {
  const own = ({ value }: { value: string }) =>
    value.toLowerCase() === "self-hosted" || declared.has(value.toLowerCase());
  const lines = new LineCounter();
  const document = parseDocument(contents, { lineCounter: lines, prettyErrors: false });
  if (document.errors.length > 0 || !isMap(document.contents)) return [];
  const jobs = document.contents.get("jobs", true);
  if (!isMap(jobs)) return [];
  const workflowEnv = document.contents.get("env", true);
  return jobs.items.flatMap(({ value: job }) => {
    if (!isMap(job)) return [];
    const scope: InputScope = {
      document,
      lines,
      matrix: expandMatrix(document, job),
      env: [job.get("env", true), workflowEnv],
    };
    const labels = labelNodes(job.get("runs-on", true), document).map((node) =>
      isScalar(node) && typeof node.value === "string" ? resolveInput(scope, node) : [],
    );
    // A matrix that only sometimes names an own runner keeps its other labels.
    if (labels.some((values) => values.length > 0 && values.every(own))) return [];
    return labels.flat().filter((label) => !own(label));
  });
}

/** The runner rules of the `github-actions` registry, keyed by each label they name. */
export function runnerRuleIndex(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule> {
  const index = new Map<string, RegistryV2Rule>();
  for (const rule of rules) {
    if (!rule.id.startsWith("github-actions.runner.")) continue;
    const hint = rule["x-github-runners"];
    const labels = typeof hint === "object" && hint !== null && "labels" in hint ? hint.labels : undefined;
    for (const label of Array.isArray(labels) ? labels : []) index.set(String(label).toLowerCase(), rule);
  }
  return index;
}

/** Judges each job's `runs-on` labels with the runner rules. A dynamic label is unclassified, never guessed. */
export function judgeRunners(
  contents: string,
  path: string,
  rules: ReadonlyMap<string, RegistryV2Rule>,
  findings: DetectorFinding[],
  unclassified: DetectorUnclassifiedReference[],
): void {
  const seen = new Set<string>();
  for (const { value, line, expression, combinations } of runnerLabels(contents)) {
    if (seen.has(`${line}:${value}`)) continue;
    seen.add(`${line}:${value}`);
    const rule = rules.get(value.toLowerCase());
    if (expression) {
      const reason = "the runner label is an expression, which Offing does not evaluate";
      unclassified.push({ component: "runs-on", reference: value, reason, location: { path, line } });
    } else if (rule) {
      const summary = `${path} runs a job on ${value}${matrixNote(combinations)}. ${rule.summary}`;
      findings.push(ruleFinding(rule, path, line, summary));
    }
  }
}
