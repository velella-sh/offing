import { isIsoDate } from "@velella/ebb/registry";
import { decisionScopeKey } from "../ci-incremental-review/affected.js";
import { fetchCiRefs } from "../ci-incremental-review/refs.js";
import { DiffError, git } from "../diff.js";
import type { ScanResult, Severity } from "../domain.js";
import type { CiGateDecision, CiGatePolicy } from "./contracts.js";
import type { EventRefs, RefOptions } from "./context.js";
import { evaluateCiDecision } from "./evaluate.js";
import { resolveCiRange, type Range } from "./refs.js";
import { scanCiRange, type ScanOptions } from "./scan.js";

export interface GateOptions extends RefOptions, Omit<ScanOptions, "today"> {
  root: string;
  event: EventRefs;
  mode: CiGatePolicy["mode"];
  threshold?: Severity | "none" | undefined;
  today?: string | undefined;
}

export interface GateResult {
  decision: CiGateDecision;
  report?: ScanResult;
  detail?: string;
}

type Unavailable = { unavailable: "inconclusive" | "error"; reason: string };

export function ciPolicy(mode: CiGatePolicy["mode"], threshold: Severity | "none"): CiGatePolicy {
  if (mode === "protect" && threshold !== "none") return { id: mode, mode, threshold };
  if (mode === "protect") throw new Error("Protect requires a severity threshold.");
  return { id: mode, mode };
}

function eventScope({ event, base, head, fullScan }: GateOptions, range: Range): NonNullable<CiGateDecision["event"]> {
  return {
    provider: event.provider,
    event: event.event,
    comparison: range.kind === "range" ? "commit-pair" : range.kind === "full" ? "full" : "unavailable",
    baseSource: fullScan ? "none" : base ? "explicit" : event.base ? "provider" : "none",
    headSource: head ? "explicit" : event.head ? "provider" : fullScan ? "checkout" : "none",
    forcePush: range.kind === "range" ? range.forcePush : null,
    ...(range.kind === "range" || range.kind === "full" ? { head: range.head } : {}),
  };
}

function mergeCoverage(base: ScanResult, head: ScanResult): NonNullable<CiGateDecision["coverage"]> {
  const values = (field: "ecosystems" | "filesRead" | "unsupportedFiles") =>
    [...new Set([...(base.coverage?.[field] ?? []), ...(head.coverage?.[field] ?? [])])].sort();
  return {
    ecosystems: values("ecosystems"),
    filesRead: values("filesRead"),
    unsupportedFiles: values("unsupportedFiles"),
    truncated: Boolean(base.coverage?.truncated || head.coverage?.truncated),
  };
}

function missingCoverage(
  base: ScanResult,
  head: ScanResult,
  coverage: NonNullable<CiGateDecision["coverage"]>,
): Unavailable | undefined {
  if (coverage.truncated) return { unavailable: "inconclusive", reason: "scan-coverage-truncated" };
  if (base.findings.length || head.findings.length) return undefined;
  if (coverage.unsupportedFiles.length) return { unavailable: "inconclusive", reason: "unsupported-detector-inputs" };
  if (!coverage.ecosystems.length) return { unavailable: "inconclusive", reason: "no-detector-inputs" };
  return undefined;
}

export function failedCiGate(options: GateOptions, reason: string, detail?: string): GateResult {
  const { mode, threshold } = options;
  // Retain a schema-valid description even when the requested Protect threshold was invalid.
  const policy = ciPolicy(mode, mode === "protect" && threshold === "none" ? "high" : (threshold ?? "high"));
  return {
    decision: {
      ...evaluateCiDecision({ unavailable: "error", reason }, policy, "high"),
      event: eventScope(options, { kind: "error", reason }),
    },
    ...(detail ? { detail } : {}),
  };
}

function resolveScope(root: string, options: GateOptions) {
  try {
    if (git(root, ["rev-parse", "--show-prefix"]).toString().trim() !== "") {
      return { kind: "error", reason: "repository-root-required" } as const;
    }
  } catch (error) {
    if (error instanceof DiffError) return { kind: "error", reason: "git-repository-required" } as const;
    throw error;
  }
  if (options.event.event === "unsupported" && !options.fullScan && !(options.base && options.head)) {
    return { kind: "inconclusive", reason: "unsupported-event" } as const;
  }
  return options.incremental
    ? fetchCiRefs(root, options.event, options).range
    : resolveCiRange(root, options.event, options);
}

type RangeScan = Awaited<ReturnType<typeof scanCiRange>>;
type Incremental = NonNullable<CiGateDecision["incremental"]>;

function missingEvidence(options: GateOptions, range: Range, scan: RangeScan): Unavailable | undefined {
  if (range.kind === "full" && options.mode === "protect") {
    return { unavailable: "inconclusive", reason: "protect-requires-base" };
  }
  return missingCoverage(scan.before, scan.after, mergeCoverage(scan.before, scan.after));
}

function incrementalEvidence(
  range: Range,
  scan: RangeScan,
  fallback: string | undefined,
): Omit<Incremental, "durationMs"> {
  const { plan, provenance, policyDigest } = scan;
  if (plan?.mode !== "incremental" || range.kind !== "range") {
    const reasons = fallback ? [fallback] : plan?.mode === "full" ? plan.reasons : ["no-base"];
    return { mode: "full", reasons };
  }
  return {
    mode: "incremental",
    reasons: [],
    files: plan.files,
    jobs: plan.jobs,
    scopeKey: decisionScopeKey({
      content: [range.base, range.head],
      contract: "offing.ci-decision.v1",
      offingVersion: provenance.engineVersion,
      ebbDataVersion: provenance.ebbDataVersion,
      policyDigest,
    }),
  };
}

/** Only Protect can use a partial scan: it decides from what the change introduced, not from existing findings. */
async function scanRange(options: GateOptions, range: Extract<Range, { kind: "range" | "full" }>, today: string) {
  const started = performance.now();
  const partialAllowed = options.mode === "protect";
  let fallback = options.incremental && !partialAllowed ? "mode-needs-full-evidence" : undefined;
  const run = (incremental: boolean | undefined) =>
    scanCiRange(options.root, range, { ...options, today, incremental });
  let scan = await run(options.incremental && partialAllowed);
  if (scan.plan?.mode === "incremental" && missingEvidence(options, range, scan)) {
    fallback = "partial-scan-inconclusive";
    scan = await run(false);
  }
  const incremental = options.incremental
    ? { ...incrementalEvidence(range, scan, fallback), durationMs: Math.round(performance.now() - started) }
    : undefined;
  return { scan, incremental };
}

async function evaluateRange(
  options: GateOptions,
  range: Extract<Range, { kind: "range" | "full" }>,
  threshold: Severity | "none",
  today: string,
  event: NonNullable<CiGateDecision["event"]>,
): Promise<GateResult> {
  const { mode } = options;
  const { scan, incremental } = await scanRange(options, range, today);
  const { before, after, evidence, report, provenance, policyDigest, configuredThreshold } = scan;
  const effectiveThreshold = options.threshold ?? configuredThreshold ?? threshold;
  const coverage = mergeCoverage(before, after);
  const unavailable = missingEvidence(options, range, scan);
  const context = range.kind === "range" ? { scope: { base: range.base, head: range.head }, provenance } : undefined;
  const decision = evaluateCiDecision(
    unavailable ?? evidence,
    ciPolicy(mode, effectiveThreshold),
    effectiveThreshold,
    context,
  );
  return {
    decision: {
      ...decision,
      event,
      coverage,
      provenance,
      policyDigest,
      severityThreshold: effectiveThreshold,
      ...(incremental ? { incremental } : {}),
    },
    ...(unavailable ? {} : { report }),
  };
}

export async function runCiGate(options: GateOptions): Promise<GateResult> {
  const { root, today = new Date().toISOString().slice(0, 10), threshold = "high", mode } = options;
  try {
    const policy = ciPolicy(mode, threshold);
    if (!isIsoDate(today)) return failedCiGate(options, "invalid-evaluation-date");
    const range = resolveScope(root, options);
    const event = eventScope(options, range);
    if (range.kind !== "range" && range.kind !== "full") {
      return {
        decision: {
          ...evaluateCiDecision({ unavailable: range.kind, reason: range.reason }, policy, threshold),
          event,
        },
      };
    }
    return await evaluateRange(options, range, threshold, today, event);
  } catch (error) {
    const reason = mode === "protect" && threshold === "none" ? "invalid-protect-threshold" : "evaluation-failed";
    return failedCiGate(options, reason, error instanceof Error ? error.message : undefined);
  }
}
