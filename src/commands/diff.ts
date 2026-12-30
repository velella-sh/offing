import { readFile } from "node:fs/promises";
import process from "node:process";
import { resolve } from "node:path";

import { builtInDetectors } from "../detectors/index.js";
import { DiffError, diffRefs, parseRange, renderDiffText } from "../diff.js";
import type { MergeRefs } from "../merge-result-review/refs.js";
import { afterGates } from "./runtime.js";
import type { CliCommand, CommandContext, Gated } from "./types.js";

const replayFlags = ["--last", "--budget-ms", "--concurrency", "--protect", "--remote", "--compare"];
const patchFlags = ["--patch", "--stdin", "--base"];

function validateModes(state: Gated): "replay" | "patch" | "refs" {
  const has = (flag: string) => state.args.includes(flag);
  const usesPatch = patchFlags.some(has);
  const usesReplay = has("--replay");
  if (usesReplay && usesPatch) throw new DiffError("--replay cannot be combined with --patch, --stdin or --base.");
  if (!usesReplay && replayFlags.some(has)) throw new DiffError("History sampling options require --replay.");
  if (usesPatch && (has("--patch") === has("--stdin") || !has("--base"))) {
    throw new DiffError("Use exactly one of --patch <file> and --stdin with --base <commit>.");
  }
  if (
    (usesReplay || usesPatch) &&
    (state.positional.length > 1 || /[^./\\]\.\.[^/\\]/.test(state.positional[0] ?? ""))
  ) {
    throw new DiffError("Use a ref range, a patch or replay as separate diff commands.");
  }
  return usesReplay ? "replay" : usesPatch ? "patch" : "refs";
}

function requiredValue(state: Gated, flag: string): string {
  const value = state.optionValue(flag);
  if (!value || value.startsWith("-")) throw new DiffError(`${flag} needs a value.`);
  return value;
}

function integer(state: Gated, flag: string, fallback: number, max: number): number {
  if (!state.args.includes(flag)) return fallback;
  const raw = requiredValue(state, flag);
  const count = /^\d+$/.test(raw) ? Number(raw) : NaN;
  if (!Number.isSafeInteger(count) || count < 1 || count > max) {
    throw new DiffError(`${flag} must be an integer from 1 to ${max}.`);
  }
  return count;
}

async function replayHistory(state: Gated, ctx: CommandContext): Promise<number> {
  const { replay } = await import("../policy-replay/index.js");
  const { compareSavedReplay, renderReplayMarkdown } = await import("../policy-replay/report.js");
  const { replayThresholds } = await import("../policy-replay/scan.js");
  const thresholds = state.args.includes("--protect") ? requiredValue(state, "--protect").split(",") : ["high"];
  const levels = replayThresholds(thresholds);
  if (levels.length !== thresholds.length)
    throw new DiffError("--protect needs unique severity levels separated by commas.");
  const remote = state.args.includes("--remote") ? requiredValue(state, "--remote") : undefined;
  const comparisonPath = state.args.includes("--compare") ? requiredValue(state, "--compare") : undefined;
  const report = await replay({
    root: resolve(state.positional[0] ?? "."),
    detectors: builtInDetectors,
    last: integer(state, "--last", 100, remote ? 100 : 1000),
    budgetMs: integer(state, "--budget-ms", 120_000, 3_600_000),
    concurrency: integer(state, "--concurrency", 2, 8),
    config: state.config,
    remote,
    policies: [
      { id: "observe", mode: "observe" },
      ...levels.map((threshold) => ({ id: `protect-${threshold}`, mode: "protect" as const, threshold })),
      { id: "enforce", mode: "enforce" },
    ],
  });
  const comparison = comparisonPath ? await compareSavedReplay(report, comparisonPath) : undefined;
  const text = renderReplayMarkdown(report);
  process.stdout.write(
    `${
      state.json
        ? JSON.stringify({ ...report, comparison }, null, 2)
        : comparison
          ? `${text}\n\nComparison: ${comparison.reason}`
          : text
    }\n`,
  );
  if (report.replayBenchmark.counts.errors) return ctx.exitCodes.internal;
  return report.replayBenchmark.stopReason === "complete" && report.replayBenchmark.counts.evaluated > 0
    ? 0
    : ctx.exitCodes.data;
}

async function reviewInput(state: Gated, ctx: CommandContext): Promise<number> {
  const { reviewPatch } = await import("../patch-review/index.js");
  const { PatchReviewError } = await import("../patch-review/input.js");
  const base = requiredValue(state, "--base");
  const file = state.args.includes("--patch") ? requiredValue(state, "--patch") : undefined;
  try {
    const report = await reviewPatch(resolve(state.positional[0] ?? "."), base, file, builtInDetectors);
    const text = renderDiffText({ ...report, schemaVersion: "offing.diff.v1", head: "patch" });
    process.stdout.write(`${state.json ? JSON.stringify(report, null, 2) : `${text}\nCoverage: ${report.status}`}\n`);
    if (report.status === "no-data") return ctx.exitCodes.data;
    return report.introduced.length ? ctx.exitCodes.policy : 0;
  } catch (error) {
    if (!(error instanceof PatchReviewError) || !state.json) return ctx.failError(error);
    process.stdout.write(
      `${JSON.stringify({ schemaVersion: "offing.patch-review.v1", status: error.status, reason: error.message }, null, 2)}\n`,
    );
    return ctx.exitCodes.parse;
  }
}

async function mergeInput(base: string, head: string): Promise<MergeRefs> {
  const { mergeEventRefs } = await import("../merge-result-review/refs.js");
  const { GITHUB_EVENT_NAME: event, GITHUB_EVENT_PATH: path, GITHUB_SHA: result } = process.env;
  if (!path || (event !== "pull_request" && event !== "merge_group")) {
    return { kind: "unknown", reason: "unsupported-event" };
  }
  let payload: unknown;
  try {
    payload = JSON.parse(await readFile(path, "utf8"));
  } catch {
    return { kind: "unknown", reason: "invalid-ref" };
  }
  const refs = mergeEventRefs(event, payload, { comparisonBase: base, ...(result ? { result } : {}) });
  if (refs.kind === "pull-request" && refs.source.head !== head) return { kind: "unknown", reason: "invalid-ref" };
  if (refs.kind === "merge-group" && (refs.destination !== base || refs.result !== head || refs.result !== result)) {
    return { kind: "unknown", reason: "invalid-ref" };
  }
  return refs;
}

async function reviewRefRange(state: Gated, ctx: CommandContext, range: string): Promise<number> {
  const { inspectUpgradeRefs, renderUpgradeReview } = await import("../upgrade-completeness/render.js");
  const { resolveComparisonCommit } = await import("../merge-result-review/trees.js");
  const root = resolve(state.positional[1] ?? ".");
  const names = parseRange(range);
  const base = resolveComparisonCommit(root, names.base);
  const head = resolveComparisonCommit(root, names.head);
  const merge = state.args.includes("--merge-result") ? await mergeInput(base, head) : undefined;
  const [findings, upgradeReview] = await Promise.all([
    diffRefs(root, `${base}..${head}`, builtInDetectors),
    inspectUpgradeRefs({ root, base, head, ...(merge ? { merge } : {}) }),
  ]);
  const result = { ...findings, ...names };
  const rendered = state.json
    ? JSON.stringify({ ...result, upgradeReview }, null, 2)
    : `${renderDiffText(result)}\n\n${renderUpgradeReview(upgradeReview)}`;
  process.stdout.write(`${rendered}\n`);
  return result.introduced.length ? ctx.exitCodes.policy : 0;
}

export const command: CliCommand = {
  name: "diff",
  flags: ["--json", "--data-version", "--replay", "--upgrades", "--merge-result", ...replayFlags, ...patchFlags],
  example: "offing diff main..HEAD",
  usage: [
    "  offing diff <base>..<head> [path] [--json]   # findings a change introduced or fixed; exit 1 only when it introduced some",
    "  offing diff <base>..<head> [path] --upgrades [--merge-result] [--json]",
    "  offing diff --replay [path] [--last <n>] [--protect <severity,...>] [--json]",
    "  offing diff --replay [--remote <provider:repo>] [--budget-ms <n>] [--concurrency <n>] [--compare <report.json>]",
    "  offing diff (--patch <file> | --stdin) --base <commit> [path] [--json]",
  ],
  usageSlots: [26],
  run(args, ctx) {
    return afterGates("diff", args, ctx, async (state) => {
      try {
        const mode = validateModes(state);
        const upgrades = state.args.includes("--upgrades");
        if (state.args.includes("--merge-result") && !upgrades)
          throw new DiffError("--merge-result requires --upgrades.");
        if (upgrades && mode !== "refs") throw new DiffError("--upgrades requires a ref range.");
        if (mode === "replay") return await replayHistory(state, ctx);
        if (mode === "patch") return await reviewInput(state, ctx);
        const range = state.positional[0];
        if (!range) return ctx.fail("usage", "Missing range. Use offing diff <base>..<head>.", `\n${ctx.help}`);
        if (upgrades) return await reviewRefRange(state, ctx, range);
        const result = await diffRefs(resolve(state.positional[1] ?? "."), range, builtInDetectors);
        process.stdout.write(`${state.json ? JSON.stringify(result, null, 2) : renderDiffText(result)}\n`);
        return result.introduced.length > 0 ? ctx.exitCodes.policy : 0;
      } catch (error) {
        return ctx.failError(error);
      }
    });
  },
};
