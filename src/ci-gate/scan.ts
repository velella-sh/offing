import { lstat, mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, isAbsolute, join, relative, resolve, sep } from "node:path";
import { readBaselines, type ApplyBaselineOptions } from "../baseline.js";
import { createHash } from "node:crypto";
import { CONFIG_FILE_NAME, loadConfig } from "../config.js";
import { builtInDetectors } from "../detectors/index.js";
import { exportRef } from "../diff.js";
import type { PolicyRule, ScanResult } from "../domain.js";
import { configureActiveData, getActiveData } from "../ebb-data.js";
import { scanRepository } from "../engine/index.js";
import { resolveLifecyclePolicy } from "../fleet-policy/load.js";
import { VERSION } from "../version.js";
import { evaluateCiEvidence } from "./evidence.js";
import type { Range } from "./refs.js";
import { ciSnapshotRepository } from "./snapshot.js";
import { planIncrementalRange } from "../ci-incremental-review/adapter.js";

export interface ScanOptions {
  today: string;
  dataVersion?: string | undefined;
  baseline?: readonly string[] | undefined;
  baselineOptions?: ApplyBaselineOptions | undefined;
  rules?: readonly PolicyRule[] | undefined;
  /** Scan only what the change can reach, when the Actions graph accounts for all of it. */
  incremental?: boolean | undefined;
}

async function repositoryFile(root: string, path: string): Promise<string> {
  const cleanRoot = await realpath(root);
  const file = await realpath(resolve(root, path));
  const inside = relative(cleanRoot, file);
  if (!inside || inside === ".." || inside.startsWith(".." + sep) || isAbsolute(inside)) {
    throw new Error("CI configuration files must stay within the scanned commit.");
  }
  return file;
}

function digestOf(inputs: readonly unknown[]): string {
  return createHash("sha256").update(JSON.stringify(inputs)).digest("hex");
}

async function snapshotConfig(head: string) {
  const file = join(head, CONFIG_FILE_NAME);
  const info = await lstat(file).catch((error: NodeJS.ErrnoException) => {
    if (error.code === "ENOENT") return undefined;
    throw error;
  });
  if (!info) return undefined;
  if (!info.isFile()) throw new Error("CI configuration must be a regular file.");
  return loadConfig(file);
}

async function snapshotInputs(root: string, head: string, options: ScanOptions) {
  const config = await snapshotConfig(head);
  const dataVersion = options.dataVersion ?? config?.dataVersion;
  if (dataVersion) configureActiveData({ pinnedVersion: dataVersion });
  const baselinePaths = options.baseline ?? config?.baseline ?? [];
  const [active, policy, baseline] = await Promise.all([
    getActiveData(),
    resolveLifecyclePolicy({ root: head, today: options.today, config, repository: basename(root) }),
    baselinePaths.length
      ? Promise.all(baselinePaths.map((path) => repositoryFile(head, path))).then(readBaselines)
      : undefined,
  ]);
  return { active, config, policy, baseline };
}

/** What an incremental run exports; `partial` is absent when the whole tree has to be scanned. */
function exportHead(
  repository: string,
  range: Extract<Range, { kind: "range" | "full" }>,
  directory: string,
  options: ScanOptions,
) {
  const planned =
    options.incremental && range.kind === "range"
      ? planIncrementalRange(repository, range.base, range.head)
      : undefined;
  const partial = planned?.plan.mode === "incremental" ? planned : undefined;
  exportRef(repository, range.head, directory, partial && [...partial.head, ...(options.baseline ?? [])]);
  return { plan: planned?.plan, partial };
}

export async function scanCiRange(
  root: string,
  range: Extract<Range, { kind: "range" | "full" }>,
  options: ScanOptions,
) {
  const directory = await mkdtemp(join(tmpdir(), "offing-ci-"));
  try {
    const repository = await ciSnapshotRepository(root, directory);
    const head = await mkdtemp(join(directory, "head-"));
    const { plan, partial } = exportHead(repository, range, head, options);
    const { active, config, policy, baseline } = await snapshotInputs(root, head, options);
    const provenance = {
      evaluatedAt: options.today + "T00:00:00.000Z",
      engineVersion: VERSION,
      ebbDataVersion: active.info.version,
    };
    const scan = (snapshot: string) =>
      scanRepository(snapshot, builtInDetectors, {
        scannedAt: provenance.evaluatedAt,
        dataVersion: provenance.ebbDataVersion,
        noCache: true,
        repositorySettings: { kubeVersion: config?.kubeVersion, selfHostedLabels: config?.selfHostedLabels },
      });
    const { before, after } = await scanPair({ directory, repository, head, range, scan, paths: partial?.base });
    const evaluated = await evaluateCiEvidence(before, after, {
      config,
      policy,
      baseline,
      today: options.today,
      baselineOptions: options.baselineOptions,
      rules: options.rules,
      enforceIntroducedRules: true,
    });
    const policyDigest = digestOf([policy, options.rules, baseline, options.baselineOptions, config?.ignore]);
    return {
      ...evaluated,
      before,
      after,
      provenance,
      policyDigest,
      configuredThreshold: config?.failOn,
      plan,
    };
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}

interface Pair {
  directory: string;
  repository: string;
  head: string;
  range: Extract<Range, { kind: "range" | "full" }>;
  scan: (path: string) => Promise<ScanResult>;
  paths: readonly string[] | undefined;
}

/** A full scan has no base, so it compares against an empty one. */
async function scanPair({ directory, repository, head, range, scan, paths }: Pair) {
  const after = await scan(head);
  if (range.kind !== "range") {
    const { schemaVersion, scannedAt } = after;
    return { before: { schemaVersion, root: head, scannedAt, findings: [], diagnostics: [] }, after };
  }
  const snapshot = await mkdtemp(join(directory, "base-"));
  exportRef(repository, range.base, snapshot, paths);
  return { before: await scan(snapshot), after };
}
