import { withEffort } from "../../effort.js";
import { groupScanByOwner, renderOwnerGroupsText } from "../../codeowners.js";
import { ConfigError, loadConfig, type OffingConfig } from "../../config.js";
import type { ScanResult } from "../../domain.js";
import { severityValues } from "../../domain.js";
import { artifactFlag } from "../../cli-artifact-scan.js";
import { selectPackage, withPackages } from "../../monorepo.js";
import { builtInDetectors } from "../../detectors/index.js";
import { applyScanSelection, findRepositories, renderMultiScanText, scanProjects } from "../../engine/index.js";
import { resolveLifecyclePolicy } from "../../fleet-policy/load.js";
import { fetchRemotePolicy } from "../../fleet-policy/remote.js";
import {
  applyRepositoryPolicy,
  DEFAULT_SCAN_SEVERITY,
  findingsAtSeverity,
  lifecycleGateRules,
  parseFailWithin,
  parseLookahead,
  policyViolationText,
} from "../../policy.js";
import type { CommandContext, Gated } from "../types.js";

export function scanIgnorePatterns(state: Gated, config: OffingConfig | undefined): readonly string[] {
  return state.args.includes("--ignore") ? state.optionValues("--ignore") : (config?.ignore ?? []);
}

export function scanPolicyDay(state: Gated): string {
  return state.optionValue("--as-of") ?? state.optionValue("--today") ?? new Date().toISOString().slice(0, 10);
}

function requestedLookahead(state: Gated): number | undefined {
  const option = state.optionValue("--lookahead");
  return option === undefined ? undefined : parseLookahead(option);
}

export function scanGateRules(state: Gated) {
  const lookahead = requestedLookahead(state);
  const rules = lifecycleGateRules(
    state.args.includes("--fail-on-eol"),
    parseFailWithin(state.optionValue("--fail-within") ?? ""),
  );
  if (lookahead !== undefined) rules.push({ id: "--lookahead", "days-left": lookahead });
  return rules;
}

export function checkFailWithin(state: Gated, ctx: CommandContext): number | undefined {
  const first = state.args.indexOf("--fail-within");
  if (first === -1) return undefined;
  if (first !== state.args.lastIndexOf("--fail-within") || parseFailWithin(state.args[first + 1] ?? "") === undefined) {
    return ctx.fail("usage", "--fail-within requires one whole number of days from 0 through 3650.");
  }
  return undefined;
}

export function checkLookahead(state: Gated, ctx: CommandContext): number | undefined {
  if (!state.args.includes("--lookahead")) return undefined;
  if (state.optionValues("--lookahead").length !== 1 || requestedLookahead(state) === undefined) {
    return ctx.fail("usage", "--lookahead requires one duration, such as 90d, 2w or 1y, up to 3650 days.");
  }
  return undefined;
}

export function checkPolicyReference(state: Gated, ctx: CommandContext): number | undefined {
  if (
    state.args.includes("--policy") &&
    (state.optionValues("--policy").length !== 1 || !state.optionValue("--policy"))
  ) {
    return ctx.fail("usage", "--policy expects one local policy path or remote policy reference.");
  }
  return undefined;
}

export async function resolveScanLifecyclePolicy(state: Gated, root: string, config: OffingConfig | undefined) {
  return resolveLifecyclePolicy({
    root,
    config,
    today: scanPolicyDay(state),
    reference: state.optionValue("--policy"),
    ...(state.args.includes("--policy-online") ? { fetchPolicy: fetchRemotePolicy } : {}),
  }).catch((error: unknown) => {
    if (error instanceof ConfigError) throw error;
    throw new ConfigError(`Cannot load fleet policy: ${error instanceof Error ? error.message : String(error)}`);
  });
}

/** `--fail-on`: the policy gate on the scan's own severity floor. */
export function failOnSeverity(state: Gated, result: ScanResult, ctx: CommandContext): number {
  if (state.command !== "scan") return 0;
  const scanGate = state.optionValue("--fail-on") ?? state.config?.failOn ?? DEFAULT_SCAN_SEVERITY;
  const severity = severityValues.find((value) => value === scanGate);
  if (severity === undefined) return 0;
  const blocking = findingsAtSeverity(result.findings, severity);
  if (blocking.length === 0) return 0;
  return ctx.fail(
    "policy",
    `${blocking.length} finding${blocking.length === 1 ? "" : "s"} at ${scanGate} or above (--fail-on ${scanGate}).`,
  );
}

/** Monorepo counts on a repository scan, narrowed to one package by `--package`; a string is the usage error. */
export async function scopeToPackages(state: Gated, result: ScanResult): Promise<ScanResult | string> {
  const wanted = state.optionValue("--package");
  const repository = !state.demo && artifactFlag(state) === undefined;
  if (!state.args.includes("--package")) return repository ? withPackages(result) : result;
  if (!wanted || wanted.startsWith("--") || !repository) return "--package needs a package name and a repository scan.";
  return selectPackage(result, wanted);
}

/** One project of a multi-path scan, judged by its own repository's policy and ignores. */
async function judgeProject(
  state: Gated,
  project: Awaited<ReturnType<typeof scanProjects>>["projects"][number],
  today: string,
  rules: ReturnType<typeof scanGateRules>,
) {
  const estimated = await withPackages(withEffort(project.result));
  const selected = state.selection ? applyScanSelection(estimated, state.selection) : estimated;
  const config = await loadConfig(project.result.root);
  const result = await applyRepositoryPolicy(
    selected,
    await resolveScanLifecyclePolicy(state, project.result.root, config),
    today,
    rules,
    { ignore: scanIgnorePatterns(state, config) },
  );
  return { ...project, findings: result.findings.length, result };
}

/** `--by-owner`: the findings grouped by the CODEOWNER of each affected file. */
export async function printByOwner(state: Gated, result: ScanResult, ctx: CommandContext): Promise<number | undefined> {
  const { format, json } = state;
  if (format !== undefined && format !== "text" && format !== "json")
    return ctx.fail("usage", "--by-owner supports --json and --format text|json only.");
  const groups = await groupScanByOwner(result);
  process.stdout.write(`${json ? JSON.stringify(groups, null, 2) : renderOwnerGroupsText(groups)}\n`);
  return undefined;
}

/** Several paths, or every repository under `--all`, scanned and printed as one document. */
export async function multiScanPhase(
  state: Gated,
  allDirectory: string | undefined,
  ctx: CommandContext,
): Promise<number> {
  if (state.format !== undefined && state.format !== "text" && state.format !== "json") {
    return ctx.fail("usage", "Scanning several paths supports --json and --format text|json only.");
  }
  if (["--baseline", "--write-status", "--package"].some((flag) => state.args.includes(flag))) {
    return ctx.fail(
      "usage",
      "--baseline, --write-status, and --package are not available when scanning several paths.",
    );
  }
  let found: string[] = [];
  if (allDirectory !== undefined) {
    try {
      found = await findRepositories(allDirectory);
    } catch (error) {
      return ctx.fail(
        "usage",
        `Cannot read ${allDirectory}: ${error instanceof Error ? error.message : String(error)}`,
      );
    }
  }
  const paths = [...state.positional, ...found];
  if (paths.length === 0) return ctx.fail("usage", `No Git repositories found in ${allDirectory}.`);
  const multi = await scanProjects(paths, builtInDetectors, { noCache: state.noCache });
  const today = scanPolicyDay(state);
  const rules = scanGateRules(state);
  multi.projects = await Promise.all(multi.projects.map((project) => judgeProject(state, project, today, rules)));
  multi.total = {
    projects: multi.projects.length,
    findings: multi.projects.reduce((sum, project) => sum + project.findings, 0),
  };
  process.stdout.write(`${state.json ? JSON.stringify(multi, null, 2) : renderMultiScanText(multi)}\n`);
  const first = multi.projects.flatMap((project) => project.result.policy?.violations ?? [])[0];
  return first ? ctx.fail("policy", policyViolationText(first)) : 0;
}
