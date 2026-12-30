import { jobKey, validationRuntime, type VerificationJob } from "../migration-evidence-review/config.js";
import { observeRun, type RunEvidence, type RunObservation } from "../migration-evidence-review/runs.js";
import type { WorkflowSnapshot } from "../upgrade-completeness/actions.js";
import { workflowRuntimeInputs, workflowWorkspace } from "../upgrade-completeness/runtimes.js";
import { runtimeVersion, type Runtime } from "./commitments.js";

export interface CoverageRow {
  runtime: Runtime;
  workspace: string;
  version: string;
  trigger: string;
  path: string;
  line: number;
  job: string;
  configuration: "configured" | "conditional" | "unknown";
  run: RunObservation;
}

export interface CoverageGap {
  path: string;
  job: string;
  trigger: string;
  reason: "reusable-workflow" | "unresolved-matrix-or-version";
}
export interface Coverage {
  rows: CoverageRow[];
  unknown: CoverageGap[];
}

type RuntimeInput = ReturnType<typeof workflowRuntimeInputs>[number];

interface Binding {
  job: VerificationJob;
  runtime: Runtime;
  input: RuntimeInput;
  sha: string;
  evidence?: RunEvidence;
}

function readBinding(binding: Binding): Coverage {
  const { job, runtime, input } = binding;
  const workspace = input.owner.workspace;
  const checks = job.checks.filter(
    ({ line, directory, command }) =>
      line >= input.setupLine && workflowWorkspace(directory) === workspace && validationRuntime(command) === runtime,
  );
  if (!checks.length || job.matrix?.length === 0) return { rows: [], unknown: [] };
  const restricted =
    input.owner.restricted ||
    job.conditional ||
    job.advisory ||
    checks.every((check) => check.conditional || check.advisory);
  const coverage: Coverage = { rows: [], unknown: [] };
  for (const trigger of job.triggers) {
    const limited = restricted || job.filteredTriggers.includes(trigger);
    const configuration = job.matrix === null ? "unknown" : limited ? "conditional" : "configured";
    for (const entry of input.values) addCoverage(coverage, binding, trigger, configuration, entry);
  }
  return coverage;
}

function addCoverage(
  coverage: Coverage,
  { job, runtime, input, sha, evidence }: Binding,
  trigger: string,
  configuration: CoverageRow["configuration"],
  entry: RuntimeInput["values"][number],
): void {
  const version = entry.expression ? undefined : runtimeVersion(entry.value);
  const target = { sha, path: job.path, job: job.job, trigger };
  if (version === undefined) {
    coverage.unknown.push({ path: job.path, job: job.job, trigger, reason: "unresolved-matrix-or-version" });
    return;
  }
  const combination = entry.combinations?.length === 1 ? entry.combinations[0] : undefined;
  const observable = configuration === "configured" && (job.matrix === undefined || combination !== undefined);
  const run = observeRun({ ...target, ...(combination ? { combination } : {}) }, observable ? evidence : undefined);
  coverage.rows.push({
    runtime,
    workspace: input.owner.workspace,
    version,
    trigger,
    path: job.path,
    line: entry.line,
    job: job.job,
    configuration,
    run,
  });
}

export function readCoverage(
  workflows: readonly WorkflowSnapshot[],
  jobs: readonly VerificationJob[],
  sha: string,
  evidence?: RunEvidence,
): Coverage {
  const byJob = new Map(jobs.map((job) => [jobKey(job), job]));
  const unknown: CoverageGap[] = jobs.flatMap(({ path, job, triggers, reusable }) =>
    reusable ? triggers.map((trigger) => ({ path, job, trigger, reason: "reusable-workflow" })) : [],
  );
  const rows: CoverageRow[] = [];
  for (const workflow of workflows) {
    if (!workflow.path.startsWith(".github/workflows/")) continue;
    for (const runtime of ["node", "python"] as const) {
      for (const input of workflowRuntimeInputs(workflow, runtime)) {
        const job = byJob.get(jobKey({ path: workflow.path, job: input.owner.job }));
        if (!job) continue;
        const coverage = readBinding({ job, runtime, input, sha, ...(evidence ? { evidence } : {}) });
        rows.push(...coverage.rows);
        unknown.push(...coverage.unknown);
      }
    }
  }
  return { rows, unknown };
}
