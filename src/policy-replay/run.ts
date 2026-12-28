import { performance } from "node:perf_hooks";
import { replayScanKey, type ReplayScanCache } from "./cache.js";
import type { ReplayPolicy, ReplayProvenance, ReplayRevisions, ReplaySample } from "./contracts.js";

type Scanned<Scan> = { kind: "scanned"; value: Scan } | { kind: "no-data" | "unsupported" | "error"; reason: string };

type ReadySample = Extract<ReplaySample, { state: "ready" }>;

export interface ReplayRunOptions<Scan, Decision> {
  provenance: ReplayProvenance;
  policies: readonly ReplayPolicy[];
  budgetMs: number;
  concurrency: number;
  cache: ReplayScanCache<Scan>;
  scan(revisions: ReplayRevisions, provenance: ReplayProvenance, signal: AbortSignal): Promise<Scanned<Scan>>;
  evaluate(scan: Scan, policy: ReplayPolicy, provenance: ReplayProvenance, revisions: ReplayRevisions): Decision;
}

type Outcome<Scan, Decision> =
  | { state: "unknown" | "excluded"; sample: Exclude<ReplaySample, ReadySample> }
  | { state: "pending"; sample: ReadySample }
  | { state: "no-data" | "unsupported" | "error"; sample: ReadySample; reason: string }
  | {
      state: "evaluated";
      sample: ReadySample;
      evidence: Scan;
      decisions: { policy: ReplayPolicy; decision: Decision }[];
    };

interface Metrics {
  durations: number[];
  cacheHits: number;
}

function timing(metrics: Metrics) {
  const values = [...metrics.durations].sort((a, b) => a - b);
  const mid = Math.floor(values.length / 2);
  const upper = values[mid];
  return {
    scanned: values.length,
    cacheHits: metrics.cacheHits,
    medianMs: upper === undefined ? null : values.length % 2 ? upper : ((values[mid - 1] ?? upper) + upper) / 2,
    p95Ms: values[Math.ceil(values.length * 0.95) - 1] ?? null,
    runner: { platform: process.platform, arch: process.arch, node: process.version },
  };
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

async function scanAndTime<Scan, Decision>(
  options: ReplayRunOptions<Scan, Decision>,
  revisions: ReplayRevisions,
  signal: AbortSignal,
  metrics: Metrics,
): Promise<Scanned<Scan> | undefined> {
  const start = performance.now();
  try {
    return await options.scan(revisions, options.provenance, signal);
  } catch (error) {
    return { kind: "error", reason: errorMessage(error) };
  } finally {
    if (!signal.aborted) metrics.durations.push(performance.now() - start);
  }
}

async function beforeDeadline<T>(work: Promise<T>, signal: AbortSignal): Promise<T | undefined> {
  if (signal.aborted) return undefined;
  let cancel: () => void = () => {};
  const expired = new Promise<undefined>((resolve) => {
    cancel = () => resolve(undefined);
    signal.addEventListener("abort", cancel, { once: true });
  });
  try {
    return await Promise.race([work, expired]);
  } finally {
    signal.removeEventListener("abort", cancel);
  }
}

function scans<Scan, Decision>(options: ReplayRunOptions<Scan, Decision>, signal: AbortSignal, metrics: Metrics) {
  const active = new Map<string, Promise<Scanned<Scan> | undefined>>();
  return async (revisions: ReplayRevisions): Promise<Scanned<Scan> | undefined> => {
    const key = replayScanKey(revisions, options.provenance);
    const cached = options.cache.get(key);
    if (cached !== undefined) {
      metrics.cacheHits += 1;
      return { kind: "scanned", value: cached };
    }
    const previous = active.get(key);
    if (previous) return previous;
    const pending = beforeDeadline(scanAndTime(options, revisions, signal, metrics), signal);
    active.set(key, pending);
    try {
      const result = await pending;
      if (result?.kind === "scanned" && !signal.aborted) options.cache.set(key, result.value);
      return result;
    } finally {
      active.delete(key);
    }
  };
}

function evaluateSample<Scan, Decision>(
  sample: ReadySample,
  result: Scanned<Scan> | undefined,
  options: ReplayRunOptions<Scan, Decision>,
): Outcome<Scan, Decision> {
  if (result === undefined) return { state: "pending", sample };
  if (result.kind !== "scanned") return { state: result.kind, reason: result.reason, sample };
  try {
    const decisions = options.policies.map((policy) => ({
      policy,
      decision: options.evaluate(result.value, policy, options.provenance, sample.revisions),
    }));
    return { state: "evaluated", sample, evidence: result.value, decisions };
  } catch (error) {
    return { state: "error", reason: errorMessage(error), sample };
  }
}

function initialOutcome<Scan, Decision>(sample: ReplaySample): Outcome<Scan, Decision> {
  if (sample.state === "ready") return { state: "pending", sample };
  return { state: sample.state, sample };
}

export async function runReplay<Scan, Decision>(
  samples: readonly ReplaySample[],
  options: ReplayRunOptions<Scan, Decision>,
) {
  if (!Number.isSafeInteger(options.budgetMs) || options.budgetMs < 1 || options.budgetMs > 2_147_483_647) {
    throw new RangeError("Replay budget must be between 1 and 2147483647 milliseconds.");
  }
  if (!Number.isSafeInteger(options.concurrency) || options.concurrency < 1) {
    throw new RangeError("Replay concurrency must be a positive integer.");
  }
  const metrics: Metrics = { durations: [], cacheHits: 0 };
  const signal = AbortSignal.timeout(options.budgetMs);
  const scan = scans(options, signal, metrics);
  const outcomes = samples.map(initialOutcome<Scan, Decision>);
  const queue = outcomes.entries();
  const worker = async (): Promise<void> => {
    for (const [index, outcome] of queue) {
      if (signal.aborted) break;
      if (outcome.state !== "pending") continue;
      const result = await scan(outcome.sample.revisions);
      outcomes[index] = evaluateSample(outcome.sample, result, options);
    }
  };
  await Promise.all(Array.from({ length: Math.min(options.concurrency, outcomes.length) }, worker));
  const stopReason: "time-budget" | "complete" = outcomes.some((outcome) => outcome.state === "pending")
    ? "time-budget"
    : "complete";
  return { outcomes, timing: timing(metrics), stopReason };
}
