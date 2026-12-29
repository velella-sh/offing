import { readFile } from "node:fs/promises";
import { isDeepStrictEqual } from "node:util";
import { Ajv2020 } from "ajv/dist/2020.js";
import { findPackageFile } from "../package-files.js";
import type { CiGateDecision, CiGateEvidence } from "../ci-gate/contracts.js";
import type { ReplayBenchmark, ReplayPolicy, ReplayProvenance } from "./contracts.js";
import type { runReplay } from "./run.js";

export type ReplayRun = Awaited<ReturnType<typeof runReplay<CiGateEvidence, CiGateDecision>>>;

export function makeReplayReport(provenance: ReplayProvenance, policies: readonly ReplayPolicy[], run: ReplayRun) {
  const count = (state: ReplayRun["outcomes"][number]["state"]) =>
    run.outcomes.filter((outcome) => outcome.state === state).length;
  const evaluated = run.outcomes.flatMap((outcome) => (outcome.state === "evaluated" ? [outcome] : []));
  const benchmark: ReplayBenchmark = {
    provenance,
    counts: {
      evaluated: evaluated.length,
      unknown: count("unknown"),
      excluded: count("excluded"),
      noData: count("no-data"),
      unsupported: count("unsupported"),
      errors: count("error"),
      pending: count("pending"),
      policies: policies.map((policy) => ({
        policy,
        blocked: evaluated.filter((outcome) =>
          outcome.decisions.some(
            ({ decision }) => decision.policy.id === policy.id && decision.status === "policy-fail",
          ),
        ).length,
      })),
    },
    timing: run.timing,
    stopReason: run.stopReason,
  };
  return {
    schemaVersion: "offing.policy-replay.v1",
    timeBasis: "current-policy-on-historical-code",
    replayBenchmark: benchmark,
    findings: countFindings(evaluated),
    samples: run.outcomes.map((outcome) =>
      outcome.state === "evaluated"
        ? { state: outcome.state, sample: outcome.sample, decisions: outcome.decisions }
        : outcome,
    ),
    suggestion: suggestion(benchmark),
  };
}

function countFindings(outcomes: Extract<ReplayRun["outcomes"][number], { state: "evaluated" }>[]) {
  const seen = new Set<string>();
  const totals = { introduced: 0, existing: 0, repeated: 0, fixable: 0, resolved: 0 };
  for (const { evidence: current } of outcomes) {
    totals.introduced += current.introduced.length;
    totals.existing += current.existing.length;
    totals.resolved += current.resolved.length;
    for (const finding of [...current.introduced, ...current.existing]) {
      if (seen.has(finding.id)) totals.repeated += 1;
      seen.add(finding.id);
      if (finding.fixable) totals.fixable += 1;
    }
  }
  return totals;
}

function suggestion(benchmark: ReplayBenchmark): { mode: "observe" | "protect"; reason: string } {
  const { counts } = benchmark;
  if (
    benchmark.stopReason !== "complete" ||
    counts.evaluated === 0 ||
    counts.errors ||
    counts.unknown ||
    counts.noData ||
    counts.unsupported
  ) {
    return { mode: "observe", reason: "Review incomplete coverage before enabling a blocking policy." };
  }
  return counts.policies.some(({ policy, blocked }) => policy.mode === "protect" && blocked > 0)
    ? { mode: "protect", reason: "Protect would stop introduced risks while leaving existing risks visible." }
    : { mode: "observe", reason: "The sample did not demonstrate a Protect block." };
}

export type ReplayReport = ReturnType<typeof makeReplayReport>;

export function renderReplayMarkdown(report: ReplayReport): string {
  const { counts, provenance, timing, stopReason } = report.replayBenchmark;
  const rows = counts.policies.map(
    ({ policy, blocked }) => `| ${policy.id} | ${counts.evaluated ? `${blocked}/${counts.evaluated}` : "n/a"} |`,
  );
  return [
    "# Offing policy replay",
    "",
    "Today's pinned policy and Ebb data applied to historical code.",
    `Evaluation: ${provenance.evaluatedAt} · Offing ${provenance.engineVersion} · Ebb ${provenance.ebbDataVersion}`,
    "",
    "| Policy | Would block |",
    "| --- | ---: |",
    ...rows,
    "",
    `Evaluated: ${counts.evaluated} · Unknown: ${counts.unknown} · Excluded: ${counts.excluded} · No data: ${counts.noData}`,
    `Unsupported: ${counts.unsupported} · Errors: ${counts.errors} · Pending: ${counts.pending} · Stop: ${stopReason}`,
    `Scans: ${timing.scanned} · Cache hits: ${timing.cacheHits} · Median: ${timing.medianMs ?? "n/a"} ms · p95: ${timing.p95Ms ?? "n/a"} ms`,
    "",
    `Suggested mode: ${report.suggestion.mode}. ${report.suggestion.reason}`,
  ].join("\n");
}

export async function compareSavedReplay(current: ReplayReport, path: string) {
  const reason = (message: string) => ({ comparable: false, reason: message });
  let raw: unknown;
  try {
    raw = JSON.parse(await readFile(path, "utf8"));
  } catch {
    return reason("The comparison report could not be read as JSON.");
  }
  const prior = await parseReplay(raw);
  if (!prior) return reason("The comparison report does not match the replay v1 schema.");
  const before = prior.replayBenchmark.provenance;
  const after = current.replayBenchmark.provenance;
  if (
    before.evaluatedAt !== after.evaluatedAt ||
    before.ebbDataVersion !== after.ebbDataVersion ||
    before.scanConfigDigest !== after.scanConfigDigest
  )
    return reason("Evaluation time, Ebb data or scan configuration differs.");
  if (
    !isDeepStrictEqual(before.selection, after.selection) ||
    !isDeepStrictEqual(sampleSignature(prior), sampleSignature(current))
  ) {
    return reason("The selected history, immutable ranges or evaluated coverage differs.");
  }
  const changed = [
    before.engineVersion !== after.engineVersion,
    before.baselineDigest !== after.baselineDigest,
    before.policyDigest !== after.policyDigest ||
      !isDeepStrictEqual(
        prior.replayBenchmark.counts.policies.map(({ policy }) => policy),
        current.replayBenchmark.counts.policies.map(({ policy }) => policy),
      ),
  ];
  if (changed.filter(Boolean).length > 1)
    return reason("Multiple comparison inputs changed: isolate engine, baseline or policy.");
  return {
    comparable: true,
    reason: "The evaluated inputs share a common basis.",
    before: prior.replayBenchmark.counts,
    after: current.replayBenchmark.counts,
  };
}

function sampleSignature(report: ReplayReport) {
  return report.samples.map(({ sample, state }) => [sample, state]);
}

async function parseReplay(value: unknown): Promise<ReplayReport | undefined> {
  const path = await findPackageFile("schemas/policy-replay.v1.schema.json", import.meta.url);
  const schema: unknown = JSON.parse(await readFile(path, "utf8"));
  if (typeof schema !== "object" || schema === null || Array.isArray(schema)) {
    throw new Error("The packaged policy replay schema must be an object.");
  }
  const validate = new Ajv2020({ allowUnionTypes: true, ownProperties: true }).compile<ReplayReport>(schema);
  return validate(value) ? value : undefined;
}
