import { execFile } from "node:child_process";
import process from "node:process";
import { promisify } from "node:util";

import { githubActionsDetector } from "../detectors/github-actions.js";
import { builtInDetectors } from "../detectors/index.js";
import { scanRepository } from "../engine/index.js";
import { evaluateFix } from "../fix-outcome-verification/verify.js";
import { fixVerified, renderFixEvaluation } from "../fix-outcome-verification/render.js";
import { recordFixTargets } from "../fix-outcome-verification/targets.js";
import { countFindingsAfter, playFixShow } from "../fix-show.js";
import { planCheckedFixes } from "../fix/action-inputs.js";
import { applyOnBranch } from "../fix/git.js";
import { planFixReport, renderPatches } from "../fix/index.js";
import { isUpgradeRuntime, planRuntimeUpgrade, UPGRADE_RUNTIMES } from "../fix/runtime-upgrade.js";
import type { UpgradeRuntime } from "../fix/runtime-upgrade.js";
import { addTransitiveOverrides } from "../fix/transitive.js";
import { githubFleetToken } from "../fleet/remote.js";
import { OffingError } from "../offing-error.js";
import { renderVerification, verifyFix } from "../fix/verify.js";
import { afterGates, preScanPhase, repositoryPhase } from "./runtime.js";
import type { ScanResult } from "../domain.js";
import type { FilePatch, FixPlan } from "../fix/types.js";
import type { CliCommand, CommandContext } from "./types.js";
import { buildReceipt } from "../receipt.js";
import { buildVerifyResult, identifyScan } from "../verify-result.js";
import { t } from "../i18n.js";

const execute = promisify(execFile);
const FIX_FLAGS = new Set([
  "--dry-run",
  "--verify",
  "--branch",
  "--data-version",
  "--json",
  "--show",
  "--no-animation",
  "--actions",
  "--pr",
  "--lockfile",
  "--runtime",
  "--kube-version",
  "--check-inputs",
]);

/** False for an unknown flag, a second path, or a flag combination `fix` does not define. */
function validFixArguments(args: readonly string[], positional: readonly string[]): boolean {
  const has = (flag: string): boolean => args.includes(flag);
  const unknownFlag = args.slice(1).find((argument) => argument.startsWith("-") && !FIX_FLAGS.has(argument));
  if (unknownFlag !== undefined || positional.length > 1) return false;
  return !conflictingFlags(has);
}

/** True for two flags that cannot be combined, or one that needs another. */
function conflictingFlags(has: (flag: string) => boolean): boolean {
  const printed = ["--dry-run", "--branch", "--json", "--show"].some(has);
  return (
    (has("--dry-run") && has("--branch")) ||
    (has("--json") && has("--show")) ||
    (has("--pr") && (printed || !(has("--actions") || has("--runtime")))) ||
    (has("--runtime") && ["--actions", "--check-inputs", "--lockfile", "--show"].some(has)) ||
    (has("--no-animation") && !has("--show")) ||
    (has("--lockfile") && has("--actions")) ||
    invalidVerificationMode(has)
  );
}

function invalidVerificationMode(has: (flag: string) => boolean): boolean {
  return has("--verify") && ["--json", "--pr", "--lockfile", "--show"].some(has);
}

interface FixRun {
  root: string;
  noCache: boolean;
  args: readonly string[];
  scanned: ScanResult;
  plan: FixPlan;
  patches: FilePatch[];
}

async function show(run: FixRun, after: number): Promise<void> {
  await playFixShow(
    run.plan,
    { before: run.scanned.findings.length, after },
    { noAnimation: run.args.includes("--no-animation") },
  );
}

/** `--actions` limits the scan, and so the fixes, to GitHub Actions workflows and action metadata. */
function detectorsFor(args: readonly string[]) {
  return args.includes("--actions") ? [githubActionsDetector] : builtInDetectors;
}

function upgradeRuntime(value: string | undefined): UpgradeRuntime | undefined {
  return value !== undefined && isUpgradeRuntime(value) ? value : undefined;
}

function usageProblem(
  args: readonly string[],
  positional: readonly string[],
  runtime: UpgradeRuntime | undefined,
): string | undefined {
  if (!validFixArguments(args, positional))
    return t("Usage: {command}", {
      command:
        "offing fix [path] [--actions [--pr] | --runtime <name> [--pr]] [--dry-run | --branch] [--json | --show [--no-animation]] [--lockfile] [--check-inputs] [--verify]",
    });
  if (args.includes("--runtime") && !runtime)
    return t("--runtime needs one of: {list}.", { list: UPGRADE_RUNTIMES.join(", ") });
  return undefined;
}

/** The fixers' plan, or the runtime upgrade that replaces it, whose choice of line is said out loud. */
async function planFor(
  scanned: ScanResult,
  runtime: UpgradeRuntime | undefined,
  checkInputs: boolean,
): Promise<FixPlan> {
  if (checkInputs) return (await planCheckedFixes(scanned, { token: await githubFleetToken() })).plan;
  if (!runtime) return planFixReport(scanned);
  const upgrade = await planRuntimeUpgrade(scanned.root, runtime, scanned.asOf ?? scanned.scannedAt.slice(0, 10));
  process.stderr.write(`${upgrade.note}\n`);
  return upgrade;
}

/** Actions with no automatic upgrade are reported with the reason, never dropped silently. */
function reportRefusals(args: readonly string[], refusals: FixPlan["refusals"]): void {
  if (!["--actions", "--check-inputs", "--lockfile", "--runtime"].some((flag) => args.includes(flag))) return;
  for (const { path, line, reason } of refusals)
    process.stderr.write(`${t("warning: {message}", { message: `${path}${line ? `:${line}` : ""}: ${reason}` })}\n`);
}

function reportWarnings(patches: FixPlan["patches"]): void {
  for (const warning of patches.flatMap((patch) => patch.warnings ?? []))
    process.stderr.write(`${t("warning: {message}", { message: warning })}\n`);
}

function committedLine(count: number, branch: string, commit: string): string {
  return count === 1
    ? t("Committed 1 file on branch {branch} ({commit}). Nothing was pushed; undo with: git branch -D {branch}", {
        branch,
        commit,
      })
    : t(
        "Committed {count} files on branch {branch} ({commit}). Nothing was pushed; undo with: git branch -D {branch}",
        { count, branch, commit },
      );
}

async function fixOnBranch(run: FixRun): Promise<number> {
  const applied = await applyOnBranch(run.root, run.patches);
  const rescanned = await scanRepository(run.root, detectorsFor(run.args), { noCache: run.noCache });
  if (run.args.includes("--show")) await show(run, rescanned.findings.length);
  process.stderr.write(`${committedLine(applied.files.length, applied.branch, applied.commit)}\n`);
  if (run.args.includes("--json")) printVerificationResult(run.scanned, await identifyScan(rescanned));
  else process.stderr.write(renderVerification(verifyFix(run.scanned, rescanned)));
  return 0;
}

/** Publishes the rescue or runtime upgrade pull request; the token stays in the environment. */
async function fixWithPullRequest(root: string, ctx: CommandContext, runtime?: UpgradeRuntime): Promise<number> {
  const { describeRescue, originRepository, rescueCheckout } = await import("../actions-rescue.js");
  const token = await githubFleetToken();
  if (!token) return ctx.fail("usage", t("Set GITHUB_TOKEN or GH_TOKEN, or run gh auth login."));
  try {
    // The configured address still names the repository when a `url.insteadOf` rule routes it through a mirror.
    const urls = await Promise.all(
      [
        ["remote", "get-url", "origin"],
        ["config", "--get", "remote.origin.url"],
      ].map(async (args) => (await execute("git", args, { cwd: root })).stdout.trim()),
    );
    const repository = urls.map((url) => originRepository(url)).find(Boolean);
    if (!repository) return ctx.fail("usage", t("--pr needs a github.com origin remote."));
    const outcome = runtime
      ? await (await import("../runtime-upgrade-pr.js")).upgradeCheckout(root, repository, runtime, { token })
      : await rescueCheckout(root, repository, { token });
    process.stdout.write(`${describeRescue(outcome)}\n`);
    return 0;
  } catch (error) {
    if (error instanceof OffingError) return ctx.failError(error);
    return ctx.fail("usage", error instanceof Error ? error.message : String(error));
  }
}

function printVerificationResult(before: ScanResult, after: ScanResult): void {
  process.stdout.write(`${JSON.stringify(buildVerifyResult(buildReceipt(before, after), before, after), null, 2)}\n`);
}

async function fixDryRun(run: FixRun): Promise<number> {
  if (run.args.includes("--show")) {
    await show(run, await countFindingsAfter(run.root, run.patches, { noCache: run.noCache }));
    process.stderr.write(
      `${
        run.patches.length === 1
          ? t("1 patch shown; nothing was written.")
          : t("{count} patches shown; nothing was written.", { count: run.patches.length })
      }\n`,
    );
    return 0;
  }
  process.stdout.write(renderPatches(run.patches));
  process.stderr.write(
    `${
      run.patches.length === 1
        ? t("1 patch printed; nothing was written. Apply with: offing fix | git apply")
        : t("{count} patches printed; nothing was written. Apply with: offing fix | git apply", {
            count: run.patches.length,
          })
    }\n`,
  );
  return 0;
}

async function verifyPlannedFix(run: FixRun): Promise<boolean> {
  const targets = recordFixTargets(run.scanned.findings, run.plan);
  const detectors = detectorsFor(run.args);
  const evaluation = await evaluateFix(run.scanned, targets, run.patches, (root) =>
    scanRepository(root, detectors, { noCache: true, scannedAt: run.scanned.scannedAt }),
  );
  process.stderr.write(`${renderFixEvaluation(evaluation)}\n`);
  return fixVerified(evaluation);
}

async function finishFix(run: FixRun, branch: boolean, ctx: CommandContext): Promise<number> {
  const verify = run.args.includes("--verify");
  if (verify && !(await verifyPlannedFix(run))) return ctx.exitCodes.policy;
  if (run.patches.length === 0) {
    if (branch && run.args.includes("--json")) printVerificationResult(run.scanned, run.scanned);
    process.stderr.write(`${t("No deterministic fixes found.")}\n`);
    return 0;
  }
  return branch ? fixOnBranch(run) : fixDryRun(run);
}

export const command: CliCommand = {
  name: "fix",
  flags: [
    "--dry-run",
    "--verify",
    "--show",
    "--no-animation",
    "--data-version",
    "--actions",
    "--pr",
    "--lockfile",
    "--runtime",
    "--kube-version",
    "--check-inputs",
  ],
  example: "offing fix . --dry-run",
  usage: [
    "  offing fix [path] [--dry-run] [--json]   # print patches for deterministic fixes; nothing is written",
    "  offing fix [path] --branch [--json]      # apply the fixes on a local offing/fix branch and commit; never pushes",
    "  offing fix [path] --verify [--branch]    # verify the selected findings against an isolated patch result",
    "  offing fix [path] --show [--branch] [--no-animation]   # play the fixes as a before-and-after view; nothing is written without --branch",
    "  offing fix [path] --lockfile             # also override transitive end-of-life npm packages; runs npm, pnpm or yarn and uses the network",
    "  offing fix [path] --check-inputs         # compare action.yml of both action versions; holds a bump that drops a used input; uses the network",
    "  offing fix [path] --kube-version <1.29>  # fix only the Kubernetes APIs removed by that cluster version",
    "  offing fix [path] --actions              # only GitHub Actions workflows: actions, workflow commands, job images",
    "  offing fix --actions --pr                # push the workflow fixes and open or update one pull request",
    "  offing fix [path] --runtime <node|python|go> [--branch | --pr]   # move every version pin to one LTS or supported line",
  ],
  usageSlots: [34, 35, 35.25, 35.5, 35.55, 35.58, 35.6, 35.7, 35.8],
  run(args, ctx) {
    return afterGates("fix", args, ctx, async (state) => {
      const early = await repositoryPhase(state, ctx);
      if (early !== undefined) return early;
      const pre = preScanPhase(state, ctx);
      if (pre !== undefined) return pre;
      // Patches are printed unless --branch asks for a local, reviewable commit; nothing is ever pushed.
      const upgrade = upgradeRuntime(state.optionValue("--runtime"));
      const problem = usageProblem(state.args, state.positional, upgrade);
      if (problem) return ctx.fail("usage", problem);
      if (state.args.includes("--pr")) return fixWithPullRequest(state.pathArgument, ctx, upgrade);
      const branch = state.args.includes("--branch");
      const json = state.args.includes("--json");
      const scan = await scanRepository(state.pathArgument, detectorsFor(state.args), {
        noCache: state.noCache || state.args.includes("--verify"),
      });
      const scanned = branch && json ? await identifyScan(scan) : scan;
      const plan = await planFor(scanned, upgrade, state.args.includes("--check-inputs"));
      if (state.args.includes("--lockfile")) await addTransitiveOverrides(scanned, plan);
      if (json && !branch) {
        process.stdout.write(`${JSON.stringify({ schemaVersion: "offing.fix.v1", ...plan }, null, 2)}\n`);
        return 0;
      }
      reportRefusals(state.args, plan.refusals);
      reportWarnings(plan.patches);
      const patches = plan.patches.map(({ path, diff }) => ({ path, diff }));
      const run: FixRun = {
        root: state.pathArgument,
        noCache: state.noCache,
        args: state.args,
        scanned,
        plan,
        patches,
      };
      return finishFix(run, branch, ctx);
    });
  },
};
