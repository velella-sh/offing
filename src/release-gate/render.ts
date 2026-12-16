import type { Finding } from "../domain.js";
import { locationText, singleLine } from "../forecast-core.js";
import { renderSarif } from "../reporters/sarif.js";
import type { GateDecision, GateReason, GateReport } from "./decision.js";

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function timing(reason: GateReason): string {
  if (reason.prediction) {
    const { date, interval, confidence, method, modelVersion } = reason.prediction;
    return `predicted end of life ${date} (${interval.earliest} to ${interval.latest}, confidence ${confidence}, ${method}, model ${modelVersion})`;
  }
  if (reason.code === "no-data") return "no dated lifecycle evidence";
  return `${reason.ruleId ?? "Lifecycle deadline"} ends ${reason.deadline} (${reason.daysLeft} days left)`;
}

function reasonText(reason: GateReason): string {
  const place = reason.location ? ` at ${locationText(reason.location)}` : "";
  const exception = reason.exception
    ? ` · ${reason.outcome === "excepted" ? "Exception through" : "Exception expired on"} ${reason.exception.expires}: ${reason.exception.reason}`
    : "";
  return singleLine(`${reason.component}${place}: ${timing(reason)}${exception}`);
}

export function renderDecision(decision: GateDecision): string {
  return [
    `${decision.verdict.toUpperCase()} ${singleLine(decision.input.target)} (${decision.input.kind})`,
    ...decision.reasons.map((reason) => `  [${reason.outcome}] ${reasonText(reason)}`),
    ...(decision.reasons.length === 0 ? ["  No blocking lifecycle deadline or reported evidence gap."] : []),
  ].join("\n");
}

function gateFinding(reason: GateReason, root: string, index: number): Finding {
  const ruleId = reason.ruleId ?? (reason.prediction ? "release-gate.predicted-eol" : "release-gate.no-data");
  const location = reason.location ?? { path: "." };
  return {
    id: `${ruleId}:${root}:${index}`,
    ruleId,
    title: reason.prediction
      ? "Predicted end of life"
      : reason.code === "lifecycle"
        ? "Lifecycle deadline"
        : "Missing lifecycle evidence",
    summary: reasonText(reason),
    severity: reason.outcome === "warn" ? "medium" : "high",
    sources: (reason.prediction?.sources ?? reason.sources ?? []).map((url) => ({ title: "Lifecycle evidence", url })),
    detector: "release-gate",
    confidence: "exact",
    location: { ...location, path: location.path.split("/").map(encodeURIComponent).join("/") },
    ...(reason.deadline ? { deadline: reason.deadline } : {}),
  };
}

function renderGateSarif(report: GateReport): string {
  const root = report.decisions[0]?.input.target ?? ".";
  const entries = report.decisions.flatMap(({ input, reasons }) =>
    reasons.map((reason, index) => ({
      finding: gateFinding(reason, input.target, index),
      excepted: reason.outcome === "excepted",
    })),
  );
  const sarif: unknown = JSON.parse(
    renderSarif(
      {
        schemaVersion: "offing.scan.v1",
        root,
        scannedAt: report.asOf,
        findings: entries.map(({ finding }) => finding),
        diagnostics: [],
      },
      {
        sarifCategory: "offing-release-gate",
        sarifSuppressions: {
          baseline: [],
          policy: entries.filter(({ excepted }) => excepted).map(({ finding }) => finding),
        },
      },
    ),
  );
  if (!isRecord(sarif) || !Array.isArray(sarif.runs)) throw new Error("Expected SARIF runs.");
  const predictions = report.decisions.flatMap(({ reasons }) =>
    reasons.flatMap(({ prediction }) => (prediction ? [prediction] : [])),
  );
  for (const run of sarif.runs) {
    if (!isRecord(run)) throw new Error("Expected a SARIF run.");
    run.properties = {
      ...(isRecord(run.properties) ? run.properties : {}),
      ...(predictions.length ? { offingPredictedEol: predictions } : {}),
      offingReleaseGate: report,
    };
  }
  return JSON.stringify(sarif, null, 2);
}

export function renderGate(report: GateReport, format: "text" | "json" | "sarif"): string {
  if (format === "json") return JSON.stringify(report, null, 2);
  if (format === "sarif") return renderGateSarif(report);
  const subject = report.releaseRef ? `Rollback readiness for ${singleLine(report.releaseRef)}` : "Release gate";
  return [
    `${subject} as of ${report.asOf} UTC, support through ${report.supportUntil} (inclusive)`,
    ...report.decisions.map(renderDecision),
  ].join("\n");
}
