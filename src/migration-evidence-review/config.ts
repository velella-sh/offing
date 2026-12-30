import { isMap, isScalar, isSeq, LineCounter, parseDocument } from "yaml";
import type { YAMLMap } from "yaml";

import { expandMatrix, jobEntries } from "../detectors/github-actions-matrix.js";
import type { WorkflowSnapshot } from "../upgrade-completeness/actions.js";
import type { UpgradeLocation } from "../upgrade-completeness/scope.js";

export interface VerificationJob extends UpgradeLocation {
  job: string;
  triggers: string[];
  filteredTriggers: string[];
  conditional: boolean;
  advisory: boolean;
  reusable: boolean;
  opaqueSteps: boolean;
  matrix: string[] | null | undefined;
  checks: VerificationStep[];
}

interface VerificationStep {
  command: string;
  directory: string | null;
  line: number;
  conditional: boolean;
  advisory: boolean;
}

export type ConfigurationReason =
  "validation-removed" | "validation-advisory" | "validation-conditional" | "matrix-shrunk" | "configuration-unknown";

export interface ConfigurationChange extends UpgradeLocation {
  job: string;
  reason: ConfigurationReason;
  command?: string;
}

const testCommand =
  /^(?:npm\s+(?:run\s+)?(?:test|check|verify)(?=\s|$|:)|(?:pnpm|yarn|bun)\s+(?:run\s+)?(?:test|check|verify)(?=\s|$|:)|(?:python3?\s+-m\s+)?pytest(?=\s|$)|python3?\s+-m\s+unittest(?=\s|$)|node\s+--test(?=\s|$)|tox(?=\s|$)|(?:uv\s+run|poetry\s+run)\s+pytest(?=\s|$))/u;

function workflowTriggers(root: YAMLMap): string[] {
  const events = root.get("on", true);
  const names = isMap(events) ? events.items.map(({ key }) => key) : isSeq(events) ? events.items : [events];
  return names.flatMap((entry) => (isScalar(entry) && typeof entry.value === "string" ? [entry.value] : [])).sort();
}

function filteredEvents(root: YAMLMap, triggers: readonly string[]): string[] {
  const events = root.get("on", true);
  if (!isMap(events)) return [];
  return triggers.filter((trigger) => {
    const value = events.get(trigger, true);
    return (
      isMap(value) && ["paths", "paths-ignore", "branches", "branches-ignore", "types"].some((key) => value.has(key))
    );
  });
}

function inheritedDirectory(map: YAMLMap): unknown {
  const defaults = map.get("defaults", true);
  const run = isMap(defaults) ? defaults.get("run", true) : undefined;
  return isMap(run) ? run.get("working-directory") : undefined;
}

function readStep(step: unknown, lines: LineCounter, directory: unknown): VerificationStep[] {
  if (!isMap(step)) return [];
  const run = step.get("run");
  if (typeof run !== "string") return [];
  const cwd = step.get("working-directory") ?? directory;
  const line = lines.linePos(step.range?.[0] ?? 0).line;
  return run.split(/\r?\n/u).flatMap((source) => {
    const command = source.trim();
    if (!testCommand.test(command)) return [];
    return [
      {
        command,
        directory: typeof cwd === "string" ? cwd : null,
        line,
        conditional: condition(step) || /(?:\|\||&&|;|\$\{\{)/u.test(command) || run.includes("\n"),
        advisory: advisory(step),
      },
    ];
  });
}

function condition(map: YAMLMap): boolean {
  const value = map.get("if");
  return map.has("if") && value !== true && value !== "\${{ true }}";
}

function advisory(map: YAMLMap): boolean {
  const value = map.get("continue-on-error");
  return map.has("continue-on-error") && value !== false && value !== "\${{ false }}";
}

export function validationRuntime(command: string): "node" | "python" {
  return /^(?:python3?|pytest|tox|uv|poetry)\b/u.test(command) ? "python" : "node";
}

export function verificationJobs({ path, contents }: WorkflowSnapshot): VerificationJob[] {
  if (!path.startsWith(".github/workflows/")) return [];
  const lines = new LineCounter();
  const document = parseDocument(contents, { lineCounter: lines, prettyErrors: false });
  const root = document.contents;
  if (document.errors.length || !isMap(root)) return [];
  const triggers = workflowTriggers(root);
  const filteredTriggers = filteredEvents(root, triggers);
  return jobEntries(root).flatMap(({ key, value }) => {
    if (!isMap(value) || !isScalar(key) || typeof key.value !== "string") return [];
    const matrix = expandMatrix(document, value);
    const combinations = matrix?.combinations.map((row) =>
      JSON.stringify(
        [...row]
          .sort(([left], [right]) => (left < right ? -1 : Number(left > right)))
          .map(([axis, entry]) => [axis, isScalar(entry) ? entry.value : null]),
      ),
    );
    const steps = value.get("steps", true);
    const directory = inheritedDirectory(value) ?? inheritedDirectory(root) ?? ".";
    return [
      {
        path,
        line: lines.linePos(key.range?.[0] ?? 0).line,
        job: key.value,
        triggers,
        filteredTriggers,
        advisory: advisory(value),
        conditional: condition(value),
        reusable: value.has("uses"),
        opaqueSteps: value.has("steps") && (!isSeq(steps) || steps.items.some((step) => !isMap(step))),
        matrix:
          matrix?.dynamic || combinations?.some((row) => row.includes("null") || row.includes("\${{"))
            ? null
            : combinations,
        checks: isSeq(steps) ? steps.items.flatMap((step) => readStep(step, lines, directory)) : [],
      },
    ];
  });
}

export function jobKey({ path, job }: Pick<VerificationJob, "path" | "job">): string {
  return JSON.stringify([path, job]);
}

function stepChange(before: VerificationStep, after: VerificationStep[]): ConfigurationReason | undefined {
  if (!after.length) return "validation-removed";
  if (!before.advisory && after.every((step) => step.advisory)) return "validation-advisory";
  if (!before.conditional && after.every((step) => step.conditional)) return "validation-conditional";
  return undefined;
}

export function compareVerificationJob(before: VerificationJob, after?: VerificationJob): ConfigurationChange[] {
  if (after?.reusable || after?.opaqueSteps)
    return [{ path: after.path, line: after.line, job: before.job, reason: "configuration-unknown" }];
  const current = after ?? before;
  const change = (reason: ConfigurationReason, line = current.line): ConfigurationChange => ({
    path: current.path,
    job: current.job,
    line,
    reason,
  });
  const checks = before.checks.flatMap<ConfigurationChange>((step) => {
    const matches =
      after?.checks.filter(({ command, directory }) => command === step.command && directory === step.directory) ?? [];
    const reason = stepChange(step, matches);
    return reason ? [{ ...change(reason, matches[0]?.line ?? step.line), command: step.command }] : [];
  });
  if (!after || !after.checks.length) return checks;
  if (!before.advisory && after.advisory) checks.push(change("validation-advisory"));
  if (
    (!before.conditional && after.conditional) ||
    before.triggers.some(
      (trigger) =>
        !before.filteredTriggers.includes(trigger) &&
        (!after.triggers.includes(trigger) || after.filteredTriggers.includes(trigger)),
    )
  ) {
    checks.push(change("validation-conditional"));
  }
  if (after.matrix === null) checks.push(change("configuration-unknown"));
  else if (before.matrix?.some((row) => !after.matrix?.includes(row))) checks.push(change("matrix-shrunk"));
  return checks;
}
