import { isIsoDate } from "@velella/ebb/registry";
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
  return resolveCiRange(root, options.event, options);
}

async function evaluateRange(
  options: GateOptions,
  range: Extract<Range, { kind: "range" | "full" }>,
  threshold: Severity | "none",
  today: string,
  event: NonNullable<CiGateDecision["event"]>,
): Promise<GateResult> {
  const { root, mode } = options;
  const { before, after, evidence, report, provenance, policyDigest, configuredThreshold } = await scanCiRange(
    root,
    range,
    { ...options, today },
  );
  const effectiveThreshold = options.threshold ?? configuredThreshold ?? threshold;
  const coverage = mergeCoverage(before, after);
  const unavailable = missingCoverage(before, after, coverage);
  const needsBase: Unavailable | undefined =
    range.kind === "full" && mode === "protect"
      ? { unavailable: "inconclusive", reason: "protect-requires-base" }
      : undefined;
  const context = range.kind === "range" ? { scope: { base: range.base, head: range.head }, provenance } : undefined;
  const decision = evaluateCiDecision(
    needsBase ?? unavailable ?? evidence,
    ciPolicy(mode, effectiveThreshold),
    effectiveThreshold,
    context,
  );
  return {
    decision: { ...decision, event, coverage, provenance, policyDigest, severityThreshold: effectiveThreshold },
    ...(needsBase || unavailable ? {} : { report }),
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
