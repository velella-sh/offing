import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { copyFile, mkdir, mkdtemp, readdir, readFile, rm, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, dirname, join, relative, resolve } from "node:path";
import { performance } from "node:perf_hooks";
import { pathToFileURL } from "node:url";

import { restoreFixtureNames } from "../src/fixture-names.js";

/**
 * Time budgets for the GitHub Action, one per phase from install to result, enforced by the `check`
 * job on ubuntu-latest. Documented in docs/PERFORMANCE.md.
 */
export const ACTION_COLD_START_BUDGET_MS = 5_000;

/** Unpacking the downloaded archives. Download time depends on the network, so bytes are gated instead. */
export const ACTION_INSTALL_BUDGET_MS = 5_000;

/** What the runner downloads before the step starts: the source archive plus the bundle, gzipped. */
export const ACTION_ARCHIVE_BUDGET_BYTES = 10_000_000;

/** Reading and validating every bundled data file; one scan loads only the files it needs. */
export const ACTION_DATA_LOAD_BUDGET_MS = 3_000;

/**
 * The gate tolerates 20% over the budget so ordinary runner noise never fails a build by itself.
 * A measurement above budget + tolerance is a regression, and the step fails.
 */
export const ACTION_COLD_START_TOLERANCE = 0.2;

/** The file a user's workflow runs: `action.yml` executes this bundle. */
export const DEFAULT_ACTION_ENTRY = resolve("dist/action/index.js");

/** The report the Action writes and the benchmark waits for. */
export const ACTION_REPORT_NAME = "offing-report.json";

export interface ActionColdStartOptions {
  /** Entry point to measure; defaults to the built Action bundle. */
  readonly entry?: string | undefined;
  /** Directory copied into a clean temporary workspace; defaults to the smoke fixture. */
  readonly fixtureDir?: string | undefined;
  readonly budgetMs?: number | undefined;
  readonly tolerance?: number | undefined;
  /** Artificial milliseconds added to the measured duration, to prove the gate trips. */
  readonly simulatedSlowdownMs?: number | undefined;
  readonly timeoutMs?: number | undefined;
}

export interface ActionColdStartMeasurements {
  /** Wall-clock milliseconds from spawn to the Action exiting, after it wrote its report. */
  readonly durationMs: number;
  readonly findingsCount: number;
  readonly exitCode: number;
  /** Last line the Action wrote to stderr, when it wrote one; the annotations explain a non-zero exit. */
  readonly stderrTail: string | null;
}

export interface ActionInstallMeasurements {
  readonly archiveBytes: number;
  readonly installMs: number;
  readonly dataLoadMs: number;
}

export interface ActionColdStartResult extends ActionColdStartMeasurements, ActionInstallMeasurements {
  readonly schemaVersion: "offing.action-cold-start.v2";
  readonly timestamp: string;
  readonly platform: NodeJS.Platform;
  readonly arch: string;
  readonly nodeVersion: string;
  readonly entry: string;
  readonly fixture: string;
  readonly budgetMs: number;
  readonly tolerance: number;
  readonly thresholdMs: number;
  readonly simulatedSlowdownMs: number;
  readonly violations: readonly string[];
  readonly withinBudget: boolean;
}

/**
 * Pure gate: one violation per reason the measurement cannot stand, empty when it fits.
 * A run that produced no findings is not a fast report, it is a broken one.
 */
export function evaluateActionColdStart(
  measurements: Pick<ActionColdStartMeasurements, "durationMs" | "findingsCount" | "exitCode">,
  budgetMs = ACTION_COLD_START_BUDGET_MS,
  tolerance = ACTION_COLD_START_TOLERANCE,
): string[] {
  const violations: string[] = [];
  const thresholdMs = budgetMs * (1 + tolerance);
  if (measurements.durationMs > thresholdMs) {
    violations.push(
      `cold start ${measurements.durationMs.toFixed(0)} ms exceeded the ${budgetMs} ms budget by more than ${(tolerance * 100).toFixed(0)}% (threshold ${thresholdMs.toFixed(0)} ms)`,
    );
  }
  if (measurements.exitCode !== 0) {
    violations.push(`the Action exited ${measurements.exitCode} instead of writing a report and succeeding`);
  }
  if (measurements.findingsCount === 0) {
    violations.push("the fixture produced no findings, so the measurement does not cover a real report");
  }
  return violations;
}

/** The gate for the two phases before the scan: install and data load. */
export function evaluateActionInstall(
  measurements: ActionInstallMeasurements,
  tolerance = ACTION_COLD_START_TOLERANCE,
) {
  const violations: string[] = [];
  // Bytes have no runner noise, so they get no tolerance.
  if (measurements.archiveBytes > ACTION_ARCHIVE_BUDGET_BYTES) {
    violations.push(
      `the Action archive is ${measurements.archiveBytes} bytes, over the ${ACTION_ARCHIVE_BUDGET_BYTES} byte budget`,
    );
  }
  for (const [phase, actual, budget] of [
    ["install", measurements.installMs, ACTION_INSTALL_BUDGET_MS],
    ["data load", measurements.dataLoadMs, ACTION_DATA_LOAD_BUDGET_MS],
  ] as const) {
    if (actual > budget * (1 + tolerance)) {
      violations.push(`${phase} took ${actual.toFixed(0)} ms, over the ${budget} ms budget`);
    }
  }
  return violations;
}

function succeed(command: string, args: readonly string[]): string {
  const run = spawnSync(command, args, { encoding: "utf8", maxBuffer: 20 * 1024 * 1024 });
  if (run.status !== 0) throw new Error(`${command} ${args[0]} failed: ${run.error?.message ?? run.stderr}`);
  return run.stdout;
}

/**
 * Builds what GitHub serves for this commit (`git archive` honors `export-ignore`) plus the bundle a
 * release tag adds, then times unpacking both, and times loading the data in a fresh process.
 */
export async function measureActionInstall(entry = DEFAULT_ACTION_ENTRY): Promise<ActionInstallMeasurements> {
  const bundle = dirname(resolve(entry));
  const directory = await mkdtemp(join(tmpdir(), "offing-action-install-"));
  try {
    const archives = [join(directory, "source.tar.gz"), join(directory, "bundle.tar.gz")] as const;
    succeed("git", ["archive", "--format=tar.gz", "-o", archives[0], "HEAD"]);
    succeed("tar", ["-czf", archives[1], "-C", dirname(bundle), basename(bundle)]);
    let archiveBytes = 0;
    for (const archive of archives) archiveBytes += (await stat(archive)).size;
    const startedAt = performance.now();
    for (const archive of archives) succeed("tar", ["-xzf", archive, "-C", directory]);
    const installMs = performance.now() - startedAt;

    const probe = `
      const { readdirSync } = await import("node:fs");
      const { loadDataFile } = await import(process.argv[1]);
      const startedAt = performance.now();
      for (const name of readdirSync(process.argv[2]))
        if (name.endsWith(".json")) await loadDataFile("registry/" + name);
      console.log(performance.now() - startedAt);`;
    const dataModule = new URL("../src/ebb-data.js", import.meta.url).href;
    const dataLoadMs = Number(
      succeed(process.execPath, ["--input-type=module", "-e", probe, dataModule, join(bundle, "registry")]),
    );
    return { archiveBytes, installMs, dataLoadMs };
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}

/** Copies the fixture into a clean temporary workspace so the measurement never sees a warm checkout. */
export async function createCleanActionWorkspace(fixtureDir = resolve("tests/fixtures/smoke")): Promise<{
  directory: string;
  cleanup: () => Promise<void>;
}> {
  const directory = await mkdtemp(join(tmpdir(), "offing-action-cold-start-"));
  for (const entry of await readdir(fixtureDir)) {
    await copyFile(join(fixtureDir, entry), join(directory, entry));
  }
  await restoreFixtureNames(directory);
  return { directory, cleanup: () => rm(directory, { recursive: true, force: true }) };
}

/**
 * The variables one Action step sets. The parent's `INPUT_*` and `GITHUB_*` are dropped so a
 * developer's own event payload, baseline, or mode cannot change what is measured.
 *
 * `INPUT_FAIL-ON-SEVERITY=none` keeps the smoke fixture's high finding from failing the run:
 * the benchmark measures time to the report, not the policy gate. `OFFING_NO_CACHE=1` is
 * what makes the run cold — a fresh runner has no cache, and a warm local one must not hide a
 * regression behind cached detector work.
 */
export function actionEnvironment(workspace: string, runnerTemp: string): NodeJS.ProcessEnv {
  const inherited: NodeJS.ProcessEnv = {};
  for (const [key, value] of Object.entries(process.env)) {
    if (key.startsWith("INPUT_") || key.startsWith("GITHUB_")) continue;
    inherited[key] = value;
  }
  return {
    ...inherited,
    GITHUB_WORKSPACE: workspace,
    RUNNER_TEMP: runnerTemp,
    GITHUB_STEP_SUMMARY: join(runnerTemp, "step-summary.md"),
    GITHUB_OUTPUT: join(runnerTemp, "output.txt"),
    INPUT_MODE: "scan",
    "INPUT_FAIL-ON-SEVERITY": "none",
    OFFING_NO_CACHE: "1",
  };
}

/**
 * One un-warmed run: what a user waits for on a fresh runner. There is no warm-up and no repeat,
 * because a second run would measure a warm file-system cache rather than the Action's cold start.
 */
export async function measureActionColdStart(
  options: ActionColdStartOptions = {},
): Promise<ActionColdStartMeasurements> {
  const entry = resolve(options.entry ?? DEFAULT_ACTION_ENTRY);
  const timeoutMs = options.timeoutMs ?? 120_000;
  if (!existsSync(entry)) {
    const shown = relative(process.cwd(), entry);
    throw new Error(`${shown} is missing. Build the Action bundle first: npm run build:action`);
  }

  const workspace = await createCleanActionWorkspace(options.fixtureDir);
  const runnerTemp = join(workspace.directory, "runner-temp");
  await mkdir(runnerTemp, { recursive: true });
  try {
    const startedAt = performance.now();
    const run = spawnSync(process.execPath, [entry], {
      cwd: workspace.directory,
      encoding: "utf8",
      maxBuffer: 20 * 1024 * 1024,
      timeout: timeoutMs,
      env: actionEnvironment(workspace.directory, runnerTemp),
    });
    const durationMs = performance.now() - startedAt + (options.simulatedSlowdownMs ?? 0);

    let findingsCount = 0;
    const reportPath = join(runnerTemp, ACTION_REPORT_NAME);
    if (existsSync(reportPath)) {
      const report = JSON.parse(await readFile(reportPath, "utf8")) as { findings?: unknown[] };
      findingsCount = report.findings?.length ?? 0;
    }

    const stderrTail = (run.stderr ?? "").trim().split("\n").filter(Boolean).at(-1) ?? null;
    return {
      durationMs,
      findingsCount,
      exitCode: run.status ?? (run.error ? 1 : 0),
      stderrTail: stderrTail === null ? null : stderrTail.slice(0, 300),
    };
  } finally {
    await workspace.cleanup();
  }
}

export async function runActionColdStartBenchmark(
  options: ActionColdStartOptions = {},
): Promise<ActionColdStartResult> {
  const budgetMs = options.budgetMs ?? ACTION_COLD_START_BUDGET_MS;
  const tolerance = options.tolerance ?? ACTION_COLD_START_TOLERANCE;
  const entry = resolve(options.entry ?? DEFAULT_ACTION_ENTRY);
  const measurements = await measureActionColdStart(options);
  const install = await measureActionInstall(entry);
  const violations = [
    ...evaluateActionColdStart(measurements, budgetMs, tolerance),
    ...evaluateActionInstall(install, tolerance),
  ];
  return {
    schemaVersion: "offing.action-cold-start.v2",
    timestamp: new Date().toISOString(),
    platform: process.platform,
    arch: process.arch,
    nodeVersion: process.version,
    entry: relative(process.cwd(), entry),
    fixture: relative(process.cwd(), resolve(options.fixtureDir ?? "tests/fixtures/smoke")),
    budgetMs,
    tolerance,
    thresholdMs: budgetMs * (1 + tolerance),
    simulatedSlowdownMs: options.simulatedSlowdownMs ?? 0,
    ...measurements,
    ...install,
    violations,
    withinBudget: violations.length === 0,
  };
}

export function formatActionColdStartSummary(result: ActionColdStartResult): string {
  const status = result.withinBudget ? "PASSED" : "FAILED";
  const findings = `${result.findingsCount} finding${result.findingsCount === 1 ? "" : "s"}`;
  return [
    `Action cold start: ${result.durationMs.toFixed(0)} ms from step start to report on ${result.platform}`,
    `(${findings}; budget: ${result.budgetMs} ms +${(result.tolerance * 100).toFixed(0)}% - ${status});`,
    `archive ${result.archiveBytes} bytes, unpacked in ${result.installMs.toFixed(0)} ms;`,
    `all data loaded in ${result.dataLoadMs.toFixed(0)} ms`,
  ].join(" ");
}

interface CliOptions extends ActionColdStartOptions {
  readonly json: boolean;
  readonly check: boolean;
}

function parseArgv(argv: readonly string[]): CliOptions {
  const draft = {
    entry: undefined as string | undefined,
    fixtureDir: undefined as string | undefined,
    budgetMs: undefined as number | undefined,
    tolerance: undefined as number | undefined,
    simulatedSlowdownMs: 0,
    timeoutMs: undefined as number | undefined,
    json: false,
    check: false,
  };
  const number = (flag: string): number => {
    const raw = argv[argv.indexOf(flag) + 1];
    if (raw === undefined || !Number.isFinite(Number(raw))) {
      throw new Error(`${flag} expects a number`);
    }
    return Number(raw);
  };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === "--entry") draft.entry = argv[++i];
    else if (argv[i] === "--fixture") draft.fixtureDir = argv[++i];
    else if (argv[i] === "--budget") draft.budgetMs = number("--budget") * 1000;
    else if (argv[i] === "--tolerance") draft.tolerance = number("--tolerance");
    else if (argv[i] === "--simulate-slowdown-ms") draft.simulatedSlowdownMs = number("--simulate-slowdown-ms");
    else if (argv[i] === "--timeout") draft.timeoutMs = number("--timeout") * 1000;
    else if (argv[i] === "--json") draft.json = true;
    else if (argv[i] === "--check") draft.check = true;
  }
  return draft;
}

/** On a runner, also time the real download of this commit's archive. Reported only: the network is not gated. */
async function reportDownload(): Promise<void> {
  const { GITHUB_REPOSITORY: repository, GITHUB_SHA: sha } = process.env;
  if (!repository || !sha) return;
  const startedAt = performance.now();
  try {
    const response = await fetch(`https://codeload.github.com/${repository}/tar.gz/${sha}`);
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const bytes = (await response.arrayBuffer()).byteLength;
    console.error(
      `Action source archive: ${bytes} bytes downloaded in ${(performance.now() - startedAt).toFixed(0)} ms`,
    );
  } catch (error) {
    console.error(`Action source archive: download not measured (${String(error)})`);
  }
}

export async function runCli(argv = process.argv.slice(2)): Promise<void> {
  const options = parseArgv(argv);
  const result = await runActionColdStartBenchmark(options);
  await reportDownload();
  if (options.json) {
    console.log(JSON.stringify(result, null, 2));
  } else {
    console.log(formatActionColdStartSummary(result));
  }
  if (options.check && !result.withinBudget) {
    for (const violation of result.violations) console.error(`::error::${violation}`);
    if (result.stderrTail) console.error(`::error title=Offing Action failed::${result.stderrTail}`);
    process.exitCode = 1;
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  await runCli();
}
