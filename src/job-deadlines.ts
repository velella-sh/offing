import { readFile } from "node:fs/promises";

import { isMap, isScalar, LineCounter, parseDocument } from "yaml";

import { findWorkflowFiles } from "./detectors/github-actions.js";
import { severityValues, type Finding, type JobDeadline, type ScanResult } from "./domain.js";
import { relativePosix } from "./paths.js";

/** A larger workflow is not read, as in the shell detector. */
const MAXIMUM_WORKFLOW_BYTES = 1_000_000;

interface WorkflowJob {
  id: string;
  line: number;
  /** Whether a finding or reference on this line of the workflow belongs to the job. */
  owns(line: number | undefined): boolean;
}

/** The jobs of one workflow with the lines each one reads: its own block and the workflow `env` values it names. */
function workflowJobs(contents: string): WorkflowJob[] {
  const lines = new LineCounter();
  const document = parseDocument(contents, { lineCounter: lines, prettyErrors: false });
  if (document.errors.length > 0 || !isMap(document.contents)) return [];
  const jobs = document.contents.get("jobs", true);
  if (!isMap(jobs)) return [];
  const env = document.contents.get("env", true);
  const shared = (isMap(env) ? env.items : []).flatMap(({ key, value }) =>
    isScalar(key) && isScalar(value) && value.range
      ? [{ name: String(key.value), line: lines.linePos(value.range[0]).line }]
      : [],
  );
  return jobs.items.flatMap(({ key, value }) => {
    if (!isScalar(key) || !key.range || !isMap(value) || !value.range) return [];
    const [start, end] = [key.range[0], value.range[1]];
    const first = lines.linePos(start).line;
    const last = lines.linePos(end - 1).line;
    const source = contents.slice(start, end);
    const named = new Set(
      shared
        .filter(({ name }) => new RegExp(`\\benv\\.${name.replace(/[^\w-]/g, "\\$&")}(?![\\w-])`).test(source))
        .map((e) => e.line),
    );
    return [
      {
        id: String(key.value),
        line: first,
        owns: (line) => line !== undefined && ((line >= first && line <= last) || named.has(line)),
      },
    ];
  });
}

type DatedFinding = Finding & { deadline: string };

/** Earliest date first; on one date the most severe finding, then rule and line, so the choice is stable. */
function earliest(left: DatedFinding, right: DatedFinding): number {
  return (
    left.deadline.localeCompare(right.deadline) ||
    severityValues.indexOf(left.severity) - severityValues.indexOf(right.severity) ||
    left.ruleId.localeCompare(right.ruleId) ||
    (left.location.line ?? 0) - (right.location.line ?? 0)
  );
}

function judgeJob(path: string, job: WorkflowJob, result: ScanResult, today: string): JobDeadline {
  const here = <T extends { location: { path: string; line?: number } }>(items: readonly T[]): T[] =>
    items.filter(({ location }) => location.path === path && job.owns(location.line));
  const dated = here(result.findings)
    .filter((finding): finding is DatedFinding => finding.deadline !== undefined)
    .sort(earliest);
  const base = { path, job: job.id, line: job.line };
  const [first] = dated;
  if (!first) {
    const skipped = here(result.unclassified?.references ?? [])[0];
    const reason = skipped ? `Not judged: ${skipped.reason}.` : "No finding with an end date.";
    return { ...base, state: "undated", reason };
  }
  const matrix = / \(matrix: (.+?)\)(?=\.|$)/.exec(first.summary)?.[1];
  const source = first.sources[0]?.url;
  return {
    ...base,
    state: first.deadline <= today ? "broken" : "dated",
    date: first.deadline,
    reason: first.title,
    ...(source ? { source } : {}),
    cause: {
      findingId: first.id,
      ruleId: first.ruleId,
      line: first.location.line ?? job.line,
      ...(matrix ? { matrix } : {}),
    },
  };
}

const STATE_ORDER: readonly JobDeadline["state"][] = ["broken", "dated", "undated"];

/**
 * When each GitHub Actions job in the scanned repository breaks, and why. Reads the workflows and the scan's
 * findings; nothing is evaluated.
 */
// shortcut: findings inside local composite actions or called workflows are not traced back to the calling job.
export async function withJobDeadlines(result: ScanResult): Promise<ScanResult> {
  // `--only`/`--exclude` hide findings, so a job would look undated when it is not.
  if (result.selection) return result;
  const today = result.asOf ?? result.scannedAt.slice(0, 10);
  const jobs: JobDeadline[] = [];
  for (const file of await findWorkflowFiles(result.root)) {
    const contents = await readFile(file, "utf8");
    if (Buffer.byteLength(contents, "utf8") > MAXIMUM_WORKFLOW_BYTES) continue;
    const path = relativePosix(result.root, file);
    jobs.push(...workflowJobs(contents).map((job) => judgeJob(path, job, result, today)));
  }
  if (jobs.length === 0) return result;
  jobs.sort(
    (left, right) =>
      STATE_ORDER.indexOf(left.state) - STATE_ORDER.indexOf(right.state) ||
      (left.date ?? "").localeCompare(right.date ?? "") ||
      left.path.localeCompare(right.path) ||
      left.line - right.line,
  );
  return { ...result, jobs };
}
