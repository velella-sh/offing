import { isAlias, isMap, isScalar, isSeq, LineCounter, parseDocument } from "yaml";
import type { Document } from "yaml";
import type { RegistryV2Rule } from "@velella/ebb/registry";

import { ruleFinding } from "../rule-finding.js";
import type { DetectorFinding, DetectorUnclassifiedReference } from "../sdk.js";

export interface RunnerLabel {
  value: string;
  line: number;
  /** The job lists `self-hosted`, so GitHub never runs it on a hosted image. */
  selfHosted: boolean;
}

/** The label nodes of one `runs-on` value: a string, a list, or the `labels` of a `group` mapping. */
function labelNodes(value: unknown, document: Document): unknown[] {
  const node = isAlias(value) ? value.resolve(document) : value;
  if (isMap(node)) return labelNodes(node.get("labels", true), document);
  if (isSeq(node)) return node.items.map((item) => (isAlias(item) ? item.resolve(document) : item));
  return [node];
}

/** Every literal or dynamic runner label of every job, with its line. The workflow is parsed, never evaluated. */
export function runnerLabels(contents: string): RunnerLabel[] {
  const lines = new LineCounter();
  const document = parseDocument(contents, { lineCounter: lines, prettyErrors: false });
  if (document.errors.length > 0 || !isMap(document.contents)) return [];
  const jobs = document.contents.get("jobs", true);
  if (!isMap(jobs)) return [];
  return jobs.items.flatMap(({ value: job }) => {
    if (!isMap(job)) return [];
    const labels = labelNodes(job.get("runs-on", true), document).flatMap((node) =>
      isScalar(node) && typeof node.value === "string" && node.range
        ? [{ value: node.value.trim(), line: lines.linePos(node.range[0]).line }]
        : [],
    );
    const selfHosted = labels.some(({ value }) => value.toLowerCase() === "self-hosted");
    return labels.map((label) => ({ ...label, selfHosted }));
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
  for (const { value, line, selfHosted } of runnerLabels(contents)) {
    if (seen.has(`${line}:${value}`)) continue;
    seen.add(`${line}:${value}`);
    const rule = rules.get(value.toLowerCase());
    const reason = value.includes("${{")
      ? "the runner label is an expression, which Offing does not evaluate"
      : rule && selfHosted
        ? "the job runs on a self-hosted runner, whose image Offing cannot know"
        : undefined;
    if (reason) {
      unclassified.push({ component: "runs-on", reference: value, reason, location: { path, line } });
    } else if (rule) {
      findings.push(ruleFinding(rule, path, line, `${path} runs a job on ${value}. ${rule.summary}`));
    }
  }
}
