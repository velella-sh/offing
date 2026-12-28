import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";
import { gunzipSync, gzipSync } from "node:zlib";
import { configureActiveData, getActiveData } from "@velella/ebb/data";
import { findWorkflowFiles } from "../../src/detectors/github-actions.js";
import type { ScanResult } from "../../src/domain.js";
import { scanFleet } from "../../src/fleet/index.js";
import { githubFleetHost, githubFleetToken } from "../../src/fleet/remote.js";
import { withJobDeadlines } from "../../src/job-deadlines.js";
import { relativePosix } from "../../src/paths.js";
import { VERSION } from "../../src/version.js";
import { readCohort } from "../state-of-eol/cohort.js";
import { defaultCohort } from "../state-of-eol/scan.js";

/** The date every job is judged on. Fixed, so a repeated run compares like with like. */
export const asOf = "2026-12-28";
/** "About to break" means a date no more than this many days after `asOf`. */
const soonDays = 180;
export const rawFile = "benchmarks/ci-study/raw.json.gz";
export const reportFile = "docs/reports/ci-study.md";

export interface StudyJob {
  path: string;
  job: string;
  line: number;
  date?: string;
  rule?: string;
  source?: string;
  matrix?: string;
  /** Why the job could not be judged. Such a job is unknown, never healthy. */
  unjudged?: string;
}

export interface StudyRow {
  repository: string;
  commit: string;
  status: "scanned" | "failed";
  reason?: string;
  workflows?: number;
  unclassified?: number;
  jobs?: StudyJob[];
}

export interface Study {
  schemaVersion: "offing.ci-study.v1";
  asOf: string;
  cohortDigest: string;
  sourceCommit: string;
  offing: string;
  data: { version: string; digest: string | null };
  rows: StudyRow[];
}

/** What the study keeps from one scanned checkout: job positions, dates and rule ids, no source text. */
export async function capture(report: ScanResult) {
  const workflows = new Set((await findWorkflowFiles(report.root)).map((file) => relativePosix(report.root, file)));
  const judged = await withJobDeadlines(report);
  const jobs = (judged.jobs ?? []).map(({ path, job, line, date, cause, source, reason }): StudyJob => {
    const unjudged = reason.startsWith("Not judged: ") ? reason.slice("Not judged: ".length, -1) : undefined;
    return {
      path,
      job,
      line,
      ...(date ? { date } : {}),
      ...(cause ? { rule: cause.ruleId } : {}),
      ...(source ? { source } : {}),
      ...(cause?.matrix ? { matrix: cause.matrix } : {}),
      ...(unjudged ? { unjudged } : {}),
    };
  });
  return {
    workflows: workflows.size,
    unclassified: (report.unclassified?.references ?? []).filter(({ location }) => workflows.has(location.path)).length,
    jobs: jobs.sort((a, b) => a.path.localeCompare(b.path, "en") || a.line - b.line),
  };
}

async function collect(): Promise<Study> {
  const cohort = await readCohort(defaultCohort);
  configureActiveData({ pinnedVersion: "bundled" });
  const { info } = await getActiveData();
  const host = githubFleetHost(await githubFleetToken());
  const rows = new Map<string, StudyRow>();
  let pins = [...cohort.repositories];
  // The second pass retries the fetches that failed in the first.
  for (let pass = 1; pass <= 2 && pins.length > 0; pass += 1) {
    const captured = new Map<string, Awaited<ReturnType<typeof capture>>>();
    await scanFleet(host, "", {
      pins,
      jobs: 4,
      asOf,
      observeScan: async ({ name }, _commit, report) => {
        captured.set(name, await capture(report));
      },
      onProgress({ name, status, reason }) {
        const pin = cohort.repositories.find(({ repository }) => repository === name);
        if (!pin) throw new Error(`Fleet returned a repository outside the cohort: ${name}.`);
        const found = captured.get(name);
        captured.delete(name);
        rows.set(name, {
          repository: name,
          commit: pin.commit,
          ...(status === "scanned" && found
            ? { status, ...found }
            : { status: "failed", reason: reason ?? "Not scanned." }),
        });
        process.stderr.write(`${pass} ${rows.size}/${cohort.repositories.length} ${name} ${status}\n`);
      },
    });
    pins = pins.filter(({ repository }) => rows.get(repository)?.status !== "scanned");
  }
  return {
    schemaVersion: "offing.ci-study.v1",
    asOf,
    cohortDigest: createHash("sha256")
      .update(await readFile(defaultCohort))
      .digest("hex"),
    sourceCommit: execFileSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).trim(),
    offing: VERSION,
    data: { version: info.version, digest: info.contentDigest },
    rows: cohort.repositories.flatMap(({ repository }) => rows.get(repository) ?? []),
  };
}

type State = "broken" | "soon" | "later" | "unjudged" | "undated";
const day = 86_400_000;

function stateOf({ date, unjudged }: StudyJob, today: string): State {
  if (!date) return unjudged ? "unjudged" : "undated";
  if (date <= today) return "broken";
  return Date.parse(date) - Date.parse(today) <= soonDays * day ? "soon" : "later";
}

export function summarize(study: Study) {
  const scanned = study.rows.filter(({ status }) => status === "scanned");
  const withJobs = scanned.filter(({ jobs }) => jobs && jobs.length > 0);
  const jobs = { broken: 0, soon: 0, later: 0, unjudged: 0, undated: 0 };
  const repositories = { broken: 0, soonOnly: 0, unclassified: 0 };
  const rules = new Map<string, { date: string; source: string; jobs: number; repositories: Set<string> }>();
  for (const { repository, jobs: list = [], unclassified = 0 } of withJobs) {
    const states = new Set<State>();
    for (const job of list) {
      const state = stateOf(job, study.asOf);
      states.add(state);
      jobs[state] += 1;
      if ((state !== "broken" && state !== "soon") || !job.rule || !job.date) continue;
      const rule = rules.get(job.rule) ?? {
        date: job.date,
        source: job.source ?? "",
        jobs: 0,
        repositories: new Set(),
      };
      rule.jobs += 1;
      rule.repositories.add(repository);
      rules.set(job.rule, rule);
    }
    if (states.has("broken")) repositories.broken += 1;
    else if (states.has("soon")) repositories.soonOnly += 1;
    if (unclassified > 0) repositories.unclassified += 1;
  }
  return {
    cohort: study.rows.length,
    scanned: scanned.length,
    withWorkflows: scanned.filter(({ workflows = 0 }) => workflows > 0).length,
    withJobs: withJobs.length,
    jobs,
    totalJobs: Object.values(jobs).reduce((sum, count) => sum + count, 0),
    repositories,
    rules: [...rules]
      .map(([id, { repositories: names, ...rule }]) => ({ id, ...rule, repositories: names.size }))
      .sort((a, b) => b.repositories - a.repositories || b.jobs - a.jobs || a.id.localeCompare(b.id, "en")),
  };
}

const share = (part: number, whole: number) =>
  `${part} of ${whole} (${whole === 0 ? "0.0" : ((100 * part) / whole).toFixed(1)}%)`;

export function render(study: Study): string {
  const total = summarize(study);
  const { broken, soonOnly, unclassified } = total.repositories;
  const jobRows = [
    ["Broken: the date has arrived", total.jobs.broken],
    [`About to break: dated within ${soonDays} days`, total.jobs.soon],
    ["Dated later", total.jobs.later],
    ["Not judged: something in the job could not be read", total.jobs.unjudged],
    ["No finding with an end date", total.jobs.undated],
  ] as const;
  const release = "https://github.com/velella-sh/offing/blob/main";
  return `---
title: CI of 1,000 public repositories
description: How many popular public GitHub repositories have CI jobs that name something already ended or about to end.
---

# CI of 1,000 public repositories

As of ${study.asOf}, **${share(broken + soonOnly, total.withJobs)}** repositories with GitHub Actions jobs have at least one job that is broken or about to break: ${broken} have a broken job, and ${soonOnly} more have none yet but one dated within ${soonDays} days.

"Broken" means a job names something whose announced end date has arrived. It does not mean the last run failed. The study reads files and runs nothing.

## Repositories

| Measure | Result |
|---|---|
| Sampled | ${total.cohort} |
| Scanned | ${share(total.scanned, total.cohort)} |
| With GitHub Actions workflows | ${share(total.withWorkflows, total.scanned)} |
| With at least one readable job | ${share(total.withJobs, total.scanned)} |
| With a broken job | ${share(broken, total.withJobs)} |
| With a job about to break, and none broken | ${share(soonOnly, total.withJobs)} |
| With a workflow reference Offing could not classify | ${share(unclassified, total.withJobs)} |

## Jobs

Each job counts once, under its earliest dated finding.

| State | Jobs |
|---|---|
${jobRows.map(([label, count]) => `| ${label} | ${share(count, total.totalJobs)} |`).join("\n")}

## What breaks them

Rules behind the broken and about-to-break jobs, most repositories first. A job is listed under its earliest cause only.

| Rule | End date | Repositories | Jobs | Source |
|---|---|---|---|---|
${total.rules
  .slice(0, 20)
  .map(
    ({ id, date, repositories, jobs, source }) =>
      `| \`${id}\` | ${date} | ${repositories} | ${jobs} | ${source ? `[source](${source})` : "—"} |`,
  )
  .join("\n")}

## Method

- **Sample:** the frozen [State of EOL 2027 cohort](${release}/benchmarks/state-of-eol/README.md): the 1,000 most-starred public repositories that were not forks or archived and had a push in the previous year. Each is pinned to one default-branch commit.
- **Scan:** Offing ${study.offing} at [\`${study.sourceCommit.slice(0, 12)}\`](https://github.com/velella-sh/offing/commit/${study.sourceCommit}) with the bundled Ebb data ${study.data.version}. It fetches only the files the detectors read and dates each job as \`offing scan\` does.
- **Raw results:** [\`${rawFile}\`](${release}/${rawFile}) holds every repository, commit and job, including failed fetches and their reasons.
- **Repeat:** \`npm ci && npm run ci-study\` fetches the same commits, judges them on the same date and rewrites the raw results and this page. It needs network access; a GitHub token is optional.

## Limits

- The sample is popular repositories, not all of GitHub. It includes documentation and resource collections.
- Commits were pinned when the cohort was captured. Later fixes are not seen.
- Only GitHub Actions jobs are counted. Other CI systems are not.
- Actions used by other actions are not followed (\`--action-tree\` was off), and findings inside local composite actions or called workflows are not traced back to the calling job. Both make the counts lower.
- A job with no dated finding is not proven healthy.
- A repository that could not be fetched is left out of the shares and stays in the raw results. A repository deleted or made private since the capture cannot be fetched again.
`;
}

export async function readStudy(path = rawFile): Promise<Study> {
  const study: unknown = JSON.parse(gunzipSync(await readFile(path)).toString("utf8"));
  if (!isStudy(study)) throw new Error("Malformed CI study file.");
  return study;
}

function isStudy(value: unknown): value is Study {
  return (
    typeof value === "object" &&
    value !== null &&
    "schemaVersion" in value &&
    value.schemaVersion === "offing.ci-study.v1"
  );
}

async function main(args: string[]): Promise<void> {
  const { values } = parseArgs({ args, options: { render: { type: "boolean", default: false } } });
  let study: Study;
  if (values.render) {
    study = await readStudy();
  } else {
    study = await collect();
    await mkdir(dirname(rawFile), { recursive: true });
    await writeFile(rawFile, gzipSync(`${JSON.stringify(study)}\n`, { level: 9 }));
  }
  await writeFile(reportFile, render(study));
  process.stdout.write(`Wrote ${reportFile} from ${study.rows.length} repositories.\n`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  await main(process.argv.slice(2)).catch((error: unknown) => {
    process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
    process.exitCode = 1;
  });
}
