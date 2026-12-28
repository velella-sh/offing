import { t } from "../i18n.js";
import { useKubeVersionFlag } from "../kube-target.js";
import type { ReporterOptions } from "../reporters/shared.js";
import { identifyScan } from "../verify-result.js";
import { withJobDeadlines } from "../job-deadlines.js";
import { stat, writeFile } from "node:fs/promises";
import process from "node:process";
import { resolve } from "node:path";

import { applyAsOf } from "@velella/ebb/forecast";
import {
  DEFAULT_WARN_DAYS,
  createBaseline,
  debtTrendLine,
  evaluateBaseline,
  expiredPolicies,
  expiredSuppressionsFail,
  readBaseline,
  readBaselines,
  writeBaseline,
} from "../baseline.js";
import type { ExpiredPolicy } from "../baseline.js";
import { bundledRules } from "../ebb-data.js";
import { applyIgnore, ConfigError, loadConfig } from "../config.js";
import type { OffingConfig } from "../config.js";
import { configureActiveData, getActiveData } from "../ebb-data.js";
import { DataPinError } from "@velella/ebb/data";
import { scanDemo } from "../demo.js";
import { withEffort } from "../effort.js";
import { builtInDetectors } from "../detectors/index.js";
import { actionTreeRejection, scanCheckout } from "./internal/action-tree.js";
import type { Finding, ScanSelection, ScanResult, Severity } from "../domain.js";
import { severityValues } from "../domain.js";
import { applyScanSelection } from "../engine/index.js";
import { invalidConfig, unreadablePath, type ActionableMessage } from "../errors.js";
import { buildForecast } from "@velella/ebb/forecast";
import { hasPersonalConfig } from "../init-personal.js";
import { parseMinSupportDays } from "@velella/ebb/forecast";
import { applyRepositoryPolicy, policySuppressedFindings, policyViolationText, supportWarning } from "../policy.js";
import { createMigrationPacket } from "../migration-packet.js";
import { readPinnedRuntimes } from "../runtime-pin.js";
import { isIsoDate } from "@velella/ebb/registry";
import { createIssueReport, ReportIssueError } from "../report-issue.js";
import {
  formatCommandGates,
  formatExpectedList,
  getScanReporter,
  KNOWN_FORMAT_IDS,
  renderFindingText,
  renderJson,
  renderMigrationPacketText,
  renderText,
  scanOnlyFormatExtras,
} from "../reporters.js";
import { STATUS_FILE_NAME, writeStatusFile } from "../status-file.js";
import { browseFindings, canBrowse } from "../tui.js";
import { scanSbomFile } from "../sbom-scan.js";
import { selectorValuesSummary, unknownSelectors } from "../scan-selectors.js";
import { EXIT_CODES, type CommandContext, type FailureClass, type Gated, type Prepared } from "./types.js";
import { artifactFlag, artifactScanProblem } from "../cli-artifact-scan.js";
import { FleetHostError } from "../fleet/host.js";
import { isRemoteRepository, withRemoteRepository } from "./internal/remote-scan.js";
import { repositoryPredictions } from "../predicted/forecast.js";
import {
  checkLookahead,
  failOnSeverity,
  multiScanPhase,
  scanGateRules,
  checkFailWithin,
  resolveScanLifecyclePolicy,
  checkPolicyReference,
  scanIgnorePatterns,
  scanPolicyDay,
  scopeToPackages,
  printByOwner,
} from "./internal/scan-policy.js";
import { readRunEvidence, redCauses, whyRedText } from "../why-red.js";

export type { FailureClass, Gated, Prepared };
export { EXIT_CODES };
export { bindContext, createCommandContext, fail } from "./internal/failure.js";

export const valueOptions: ReadonlySet<string> = new Set([
  "--baseline",
  "--sbom",
  "--image",
  "--output",
  "--format",
  "--fail-on",
  "--data-version",
  "--today",
  "--as-of",
  "--min-support-days",
  "--lookahead",
  "--fail-within",
  "--policy",
  "--baseline-warn-days",
  "--on-expired",
  "--all",
  "--months",
  "--limit",
  "--wave",
  "--owners",
  "--ignore",
  "--only",
  "--exclude",
  "--report-base-url",
  "--before",
  "--runtime",
  "--kube-version",
  "--package",
  "--why-red",
]);

/** Optional file operands end at the next flag. A lone dash represents stdout. */
export function optionalFileOperand(value: string | undefined): string | undefined {
  return value && !value.startsWith("-") ? value : undefined;
}

/** The operands left after every option and the value it takes. */
function positionalWords(args: readonly string[]): string[] {
  const positional: string[] = [];
  for (let index = 1; index < args.length; index += 1) {
    const argument = args[index];
    if (!argument) continue;
    if (valueOptions.has(argument) || (args[0] === "forecast" && argument === "--min-confidence")) {
      index += 1;
    } else if (args[0] === "forecast" && argument === "--ics" && optionalFileOperand(args[index + 1])) {
      index += 1;
    } else if (!argument.startsWith("-")) {
      positional.push(argument);
    }
  }
  return positional;
}

/** The repository configuration, or the usage failure for a configuration file that cannot be read. */
async function preparedConfig(
  command: string,
  demo: boolean,
  pathArgument: string,
  ctx: CommandContext,
): Promise<OffingConfig | number | undefined> {
  if (demo || command === "capabilities" || command === "data") return undefined;
  try {
    return await loadConfig(pathArgument);
  } catch (error) {
    if (error instanceof ConfigError) {
      // Doctor displays the located errors inside its own report.
      return command === "doctor" ? undefined : ctx.failError(error);
    }
    throw error;
  }
}

/** The index of `--data-version` in `args` and the value it takes. */
function dataVersionOption(args: readonly string[]): { index: number; value: string | undefined } {
  const index = args.indexOf("--data-version");
  return { index, value: index === -1 ? undefined : args[index + 1] };
}

/** The data version the run uses: the flag, the configuration, the environment, or none. */
function activeDataPin(
  isUpdate: boolean,
  flag: string | undefined,
  config: OffingConfig | undefined,
): string | undefined {
  if (isUpdate) return undefined;
  return flag ?? config?.dataVersion ?? (process.env.OFFING_DATA_VERSION || undefined);
}

/** Loading the pinned rule data, or the failure for a pin that is malformed or names nothing. */
async function pinnedData(
  command: string,
  isUpdate: boolean,
  dataPin: string | undefined,
  ctx: CommandContext,
): Promise<number | undefined> {
  if (command === "capabilities" || isUpdate) return undefined;
  configureActiveData(dataPin === undefined ? {} : { pinnedVersion: dataPin });
  try {
    await getActiveData();
  } catch (error) {
    if (error instanceof DataPinError) {
      if (!error.missing || dataPin === undefined) return ctx.failError(error);
      return ctx.failError(
        new DataPinError(
          `${error.message} Download it with: offing data update --data-version ${dataPin}`,
          false,
          true,
        ),
      );
    }
    throw error;
  }
  return undefined;
}

/** The `--data-version` value and the data it pins, or the failure that stops the command. */
async function dataPhase(
  command: string,
  args: readonly string[],
  config: OffingConfig | undefined,
  ctx: CommandContext,
): Promise<ReturnType<typeof dataVersionOption> | number> {
  const dataVersion = dataVersionOption(args);
  if (dataVersion.index !== -1 && (!dataVersion.value || dataVersion.value.startsWith("-"))) {
    return ctx.fail("usage", t('--data-version needs a version, for example 2026.10.01, or "bundled".'));
  }
  const isUpdate = command === "data" && args[1] === "update";
  const failure = await pinnedData(command, isUpdate, activeDataPin(isUpdate, dataVersion.value, config), ctx);
  return failure === undefined ? dataVersion : failure;
}

/** Option parsing, config loading, and the data pin. Returns an exit code when that setup fails. */
export async function prepare(
  command: string,
  commandArgs: readonly string[],
  ctx: CommandContext,
): Promise<Prepared | number> {
  const args = [command, ...commandArgs];
  const optionValue = (name: string): string | undefined => {
    const index = args.indexOf(name);
    return index === -1 ? undefined : args[index + 1];
  };
  const optionValues = (name: string): string[] => {
    const values: string[] = [];
    for (let index = 0; index < args.length; index += 1) {
      const value = args[index + 1];
      if (args[index] === name && value !== undefined) {
        values.push(value);
        index += 1;
      }
    }
    return values;
  };
  const positional = positionalWords(args);
  const takesFindingId = command === "explain" || command === "context" || command === "report-issue";
  const findingId = takesFindingId ? positional[0] : undefined;
  const pathArgument = command === "guard" ? "." : (positional[takesFindingId ? 1 : 0] ?? ".");
  if (!useKubeVersionFlag(args)) return ctx.fail("usage", t("--kube-version needs a Kubernetes version such as 1.29."));
  const demo = args.includes("--demo");
  const config = await preparedConfig(command, demo, pathArgument, ctx);
  if (typeof config === "number") return config;
  const dataVersion = await dataPhase(command, args, config, ctx);
  if (typeof dataVersion === "number") return dataVersion;
  const formatIndex = args.indexOf("--format");
  const format = formatIndex === -1 ? undefined : args[formatIndex + 1];
  return {
    command,
    args,
    positional,
    findingId,
    pathArgument,
    demo,
    config,
    dataVersionFlag: dataVersion.value,
    dataVersionIndex: dataVersion.index,
    format,
    formatIndex,
    optionValue,
    optionValues,
  };
}

/** Every `--format` value the reporters know; anything else is a usage error for any command. */
const KNOWN_FORMATS = new Set([...KNOWN_FORMAT_IDS, "verify-result"]);

/** The message a command with a narrow output set prints for a format outside it. */
// Maps, not objects: a plain object answers for inherited names such as `constructor`, so a lookup by user input needs a Map.
const COMMAND_FORMATS: ReadonlyMap<string, { readonly allowed: readonly string[]; readonly rejection: string }> =
  new Map([
    [
      "check-snippet",
      { allowed: ["text", "json"], rejection: "check-snippet supports --json and --format text|json only." },
    ],
    [
      "receipt",
      {
        allowed: ["markdown", "json", "verify-result"],
        rejection: "receipt supports --format markdown|json|verify-result only.",
      },
    ],
  ]);

/** Formats only `scan` renders, with the commands besides `scan` and `receipt` that take them too. */
const SCAN_ONLY_FORMATS = scanOnlyFormatExtras();

/** Formats whose list of commands is neither `scan` alone nor the scan set above. */
const FORMAT_COMMANDS = formatCommandGates();

/** Flags only `scan` accepts, and the message each prints for another command. */
const SCAN_ONLY_FLAGS: readonly { readonly taken: (state: Prepared) => boolean; readonly rejection: string }[] = [
  { taken: (state) => state.demo, rejection: "--demo is only available for the scan command." },
  {
    taken: (state) => state.args.includes("--lookahead"),
    rejection: "--lookahead is only available for the scan command.",
  },
  {
    taken: (state) => state.args.includes("--fail-on-eol") || state.args.includes("--fail-within"),
    rejection: "--fail-on-eol and --fail-within are only available for the scan command.",
  },
  {
    taken: (state) => state.args.includes("--write-status"),
    rejection: "--write-status is only available for the scan command.",
  },
  {
    taken: (state) => state.args.includes("--no-cache"),
    rejection: "--no-cache is only available for the scan command.",
  },
  {
    taken: (state) => state.args.includes("--package"),
    rejection: "--package is only available for the scan command.",
  },
  {
    taken: (state) => state.args.includes("--why-red"),
    rejection: "--why-red is only available for the scan command.",
  },
  {
    taken: (state) => hasSelectors(state),
    rejection: "--only and --exclude are only available for the scan command.",
  },
];

/** `--only` or `--exclude` anywhere in the arguments. */
function hasSelectors(state: Prepared): boolean {
  return state.optionValues("--only").length > 0 || state.optionValues("--exclude").length > 0;
}

/** The one usage rejection the first failing gate asks for, in the order the checks have always run. */
const USAGE_GATES: readonly ((state: Prepared) => string | undefined)[] = [
  (state) => {
    if (state.formatIndex === -1 || (state.format !== undefined && KNOWN_FORMATS.has(state.format))) return undefined;
    return `Unknown format: ${state.format ?? ""} (expected ${formatExpectedList()}).`;
  },
  (state) => {
    if (state.format === "verify-result" && state.command !== "receipt")
      return "--format verify-result is only available for the receipt command.";
    const rule = COMMAND_FORMATS.get(state.command);
    return rule && state.format !== undefined && !rule.allowed.includes(state.format) ? rule.rejection : undefined;
  },
  (state) => {
    const { format } = state;
    if (format === undefined || state.command === "scan" || state.command === "receipt") return undefined;
    const extra = SCAN_ONLY_FORMATS.get(format);
    if (extra === undefined) return undefined;
    if (extra.includes(state.command)) return undefined;
    return `--format ${format} is only available for the scan command.`;
  },
  (state) => {
    const rule = state.format === undefined ? undefined : FORMAT_COMMANDS.get(state.format);
    return rule && !rule.commands.includes(state.command) ? rule.rejection : undefined;
  },
  actionTreeRejection,
  (state) => {
    if (!state.args.includes("--why-red")) return undefined;
    const files = state.optionValues("--why-red");
    if (files.length === 0 || files.some((file) => file.startsWith("-")))
      return "--why-red needs a run log or annotation file.";
    const other = state.args.includes("--json") || (state.format !== undefined && state.format !== "text");
    return other || state.args.includes("--by-owner") ? "--why-red supports text output only." : undefined;
  },
  (state) => SCAN_ONLY_FLAGS.find((flag) => flag.taken(state) && state.command !== "scan")?.rejection,
];

/** The `--only`/`--exclude` document, or `undefined` when the scan is unfiltered. */
function scanSelection(only: string[], exclude: string[]): ScanSelection | undefined {
  if (only.length === 0 && exclude.length === 0) return undefined;
  return { ...(only.length > 0 ? { only } : {}), ...(exclude.length > 0 ? { exclude } : {}) };
}

/** Format and scan-only flag checks that used to run before any of the later commands. */
export async function sharedGates(state: Prepared, ctx: CommandContext): Promise<Gated | number> {
  const rejection = USAGE_GATES.map((gate) => gate(state)).find((message) => message !== undefined);
  if (rejection !== undefined) return ctx.fail("usage", rejection);
  const only = state.optionValues("--only");
  const exclude = state.optionValues("--exclude");
  const selection = scanSelection(only, exclude);
  if (selection) {
    const invalid = await unknownSelectors([...only, ...exclude]);
    if (invalid.length > 0)
      return ctx.fail(
        "usage",
        t("Unknown selector: {list}. Use an ecosystem or a rule-id prefix (for example npm.package.request).", {
          list: invalid.join(", "),
        }),
        `\n${await selectorValuesSummary()}\n`,
      );
  }
  const json = state.args.includes("--json") || state.format === "json";
  const noCache = state.args.includes("--no-cache") || process.env.OFFING_NO_CACHE === "1";
  return { ...state, json, noCache, selection };
}

/** The index of `--all` in `args` and the directory it names. */
function allDirectoriesOption(args: readonly string[]): { index: number; directory: string | undefined } {
  const index = args.indexOf("--all");
  return { index, directory: index === -1 ? undefined : args[index + 1] };
}

type AllDirectories = ReturnType<typeof allDirectoriesOption>;

/** The `--all` and `--demo` combinations that cannot mean one scan, in the order the command refuses them. */
function repositoryFlagProblem(state: Gated, all: AllDirectories, ctx: CommandContext): number | undefined {
  const { command, args, demo, positional } = state;
  if (all.index !== -1 && (command !== "scan" || !all.directory || all.directory.startsWith("-"))) {
    return ctx.fail("usage", t("--all needs a directory of repositories and is only available for the scan command."));
  }
  if (demo && all.index !== -1) return ctx.fail("usage", t("--all is not available with --demo."));
  if (demo && positional.length > 0) return ctx.fail("usage", t("--demo does not take a path argument."));
  if (demo && (args.includes("--baseline") || args.includes("--write-status"))) {
    return ctx.fail("usage", t("--baseline and --write-status are not available with --demo."));
  }
  return undefined;
}

/** `--all`, `--demo`, and the repository-root check. A multi-path scan is handled here and returns its exit code. */
export async function repositoryPhase(state: Gated, ctx: CommandContext): Promise<number | undefined> {
  const all = allDirectoriesOption(state.args);
  const refusal = repositoryFlagProblem(state, all, ctx);
  if (refusal !== undefined) return refusal;
  if (state.command === "scan" && (state.positional.length > 1 || all.directory !== undefined)) {
    return preScanPhase(state, ctx) ?? multiScanPhase(state, all.directory, ctx);
  }
  if (await isRemoteScan(state)) return preScanPhase(state, ctx) ?? runRemoteScan(state, ctx);
  if (!state.demo) {
    const rootProblem = await repositoryRootProblem(state.pathArgument);
    if (rootProblem) return ctx.failActionable("usage", rootProblem);
  }
  return undefined;
}

/** Scan severity gate syntax and `--as-of` / `--today`, checked before forecast, plan, fix, and the scan family. */
export function preScanPhase(state: Gated, ctx: CommandContext): number | undefined {
  const scanGate = state.optionValue("--fail-on") ?? state.config?.failOn ?? "none";
  if (state.command === "scan" && scanGate !== "none" && !severityValues.includes(scanGate as Severity)) {
    return ctx.fail(
      "usage",
      t("Unknown severity for --fail-on: {value} (expected none, {list}).", {
        value: scanGate,
        list: severityValues.join(", "),
      }),
    );
  }
  const asOfValue = state.optionValue("--as-of") ?? state.optionValue("--today");
  if (asOfValue !== undefined && !isIsoDate(asOfValue)) {
    return ctx.fail("usage", t("--as-of (or --today) must be a date (YYYY-MM-DD)."));
  }
  return undefined;
}

export async function afterGates(
  command: string,
  args: readonly string[],
  ctx: CommandContext,
  handler: (state: Gated) => Promise<number>,
): Promise<number> {
  const prepared = await prepare(command, args, ctx);
  if (typeof prepared === "number") return prepared;
  const gated = await sharedGates(prepared, ctx);
  if (typeof gated === "number") return gated;
  return handler(gated);
}

export async function withPrepared(
  command: string,
  args: readonly string[],
  ctx: CommandContext,
  handler: (state: Prepared) => Promise<number>,
): Promise<number> {
  const prepared = await prepare(command, args, ctx);
  if (typeof prepared === "number") return prepared;
  return handler(prepared);
}

/** scan, baseline, explain, context, and report-issue share one scan and then branch. */
export async function runScanPipeline(command: string, args: readonly string[], ctx: CommandContext): Promise<number> {
  const prepared = await prepare(command, args, ctx);
  if (typeof prepared === "number") return prepared;
  const gated = await sharedGates(prepared, ctx);
  if (typeof gated === "number") return gated;
  const takesFindingId = command === "explain" || command === "context" || command === "report-issue";
  if (takesFindingId && !gated.findingId) return ctx.fail("usage", t("Missing finding ID."), `\n${ctx.help}`);
  const lookaheadError = checkLookahead(gated, ctx) ?? checkFailWithin(gated, ctx) ?? checkPolicyReference(gated, ctx);
  if (lookaheadError !== undefined) return lookaheadError;
  const artifact = artifactFlag(gated);
  if (artifact || gated.args.includes("--image-pull")) {
    return preScanPhase(gated, ctx) ?? runArtifactScan(gated, artifact, ctx);
  }
  const early = await repositoryPhase(gated, ctx);
  if (early !== undefined) return early;
  const pre = preScanPhase(gated, ctx);
  if (pre !== undefined) return pre;
  return runScanFamily(gated, ctx);
}

async function isRemoteScan(state: Gated): Promise<boolean> {
  if (state.command !== "scan" || state.demo || state.args.includes("--all")) return false;
  return state.positional.length === 1 && isRemoteRepository(state.pathArgument);
}

/** `scan owner/repo`: the only form of `scan` that uses the network. */
async function runRemoteScan(state: Gated, ctx: CommandContext): Promise<number> {
  if (state.args.includes("--write-status")) return ctx.fail("usage", "--write-status needs a local path.");
  const name = state.pathArgument;
  try {
    return await withRemoteRepository(name, (directory) =>
      // The cache is off so that nothing about the temporary copy stays on disk.
      runScanFamily({ ...state, pathArgument: directory, rootLabel: name, noCache: true }, ctx),
    );
  } catch (error) {
    if (error instanceof FleetHostError) return ctx.fail("data", error.message);
    throw error;
  }
}

function runArtifactScan(state: Gated, artifact: ReturnType<typeof artifactFlag>, ctx: CommandContext) {
  if (artifact !== "--image" && state.args.includes("--image-pull")) {
    return ctx.fail("usage", t("--image-pull requires --image image:<ref>."));
  }
  const problem = artifact && artifactScanProblem(state, artifact);
  return problem ? ctx.fail("usage", problem) : runScanFamily(state, ctx);
}

async function runScanFamily(state: Gated, ctx: CommandContext): Promise<number> {
  const scanned = await scanWithFilters(state, ctx);
  if (typeof scanned === "number") return scanned;
  const { result, asOfValue } = scanned;
  if (state.command === "baseline") return writeBaselineFile(state, result);
  const suppressed = await suppressFromBaselines(state, result, asOfValue, ctx);
  if (typeof suppressed === "number") return suppressed;
  const policy =
    state.command === "scan" ? await resolveScanLifecyclePolicy(state, result.root, state.config) : undefined;
  const today = scanPolicyDay(state);
  const rules = scanGateRules(state);
  const reviewed =
    state.command === "scan"
      ? await applyRepositoryPolicy(
          suppressed.result,
          policy,
          today,
          rules,
          state.demo || artifactFlag(state) !== undefined
            ? undefined
            : { ignore: scanIgnorePatterns(state, state.config) },
        )
      : suppressed.result;
  const sarifSuppressions =
    state.format === "sarif"
      ? {
          baseline: suppressed.suppressed,
          policy: policySuppressedFindings(reviewed.findings, policy, today, rules),
        }
      : undefined;
  const early = await printFindings(state, reviewed, asOfValue, ctx, sarifSuppressions);
  if (early !== undefined) return early;
  if (suppressed.expiredFailure) {
    return ctx.fail("policy", t("Failing because a baseline suppression has expired (--on-expired fail)."));
  }
  const first = reviewed.policy?.violations[0];
  return first ? ctx.fail("policy", policyViolationText(first)) : failOnSeverity(state, reviewed, ctx);
}

/** The scan every `scan`-family command reads, with the date, support, ignore, and selector filters in that order. */
async function scanWithFilters(
  state: Gated,
  ctx: CommandContext,
): Promise<{ result: ScanResult; asOfValue: string | undefined } | number> {
  const minSupportValue = state.optionValue("--min-support-days");
  const minSupportDays = minSupportValue === undefined ? undefined : parseMinSupportDays(minSupportValue);
  if (minSupportValue !== undefined && minSupportDays === undefined) {
    return ctx.fail("usage", t("--min-support-days must be a whole number of days (0 to 3650)."));
  }
  const asOfValue = state.optionValue("--as-of") ?? state.optionValue("--today");
  let result = await scanInput(state);
  if (asOfValue !== undefined) result = await applyAsOf(result, asOfValue);
  result = supportWarning(result, minSupportDays, scanPolicyDay(state));
  const ignorePatterns = scanIgnorePatterns(state, state.config);
  if (ignorePatterns.length > 0) result = applyIgnore(result, ignorePatterns);
  if (state.selection) result = applyScanSelection(result, state.selection);
  const scoped = await scopeToPackages(state, withEffort(result));
  return typeof scoped === "string" ? ctx.fail("usage", scoped) : { result: scoped, asOfValue };
}

async function scanInput(state: Gated): Promise<ScanResult> {
  const image = state.optionValue("--image");
  if (image !== undefined) {
    const { scanImage } = await import("../image-scan/index.js");
    return scanImage({ target: image, pull: state.args.includes("--image-pull") });
  }
  const sbom = state.optionValue("--sbom");
  if (sbom !== undefined) return scanSbomFile(sbom);
  if (state.demo) return scanDemo(builtInDetectors);
  return scanCheckout(state);
}

/** `baseline`: writes the current findings as suppressions, carrying the history of the file it replaces. */
async function writeBaselineFile(state: Gated, result: ScanResult): Promise<number> {
  const output = resolve(state.optionValue("--output") ?? ".offing-baseline.json");
  // A missing or unreadable earlier file just means there is no history to carry forward.
  const previous = await readBaseline(output).catch(() => undefined);
  const baseline = createBaseline(
    result,
    {},
    previous ?? {
      schemaVersion: "offing.baseline.v1",
      createdAt: "",
      findings: [],
    },
  );
  await writeBaseline(output, baseline);
  process.stdout.write(
    `Wrote ${baseline.findings.length} findings to ${output}\n${debtTrendLine(baseline.history ?? [])}\n`,
  );
  return 0;
}

/** `--baseline`: the suppressed result and whether an expired suppression must fail the run. */
async function suppressFromBaselines(
  state: Gated,
  result: ScanResult,
  asOfValue: string | undefined,
  ctx: CommandContext,
): Promise<{ result: ScanResult; expiredFailure: boolean; suppressed: Finding[] } | number> {
  const paths = state.args.includes("--baseline") ? state.optionValues("--baseline") : (state.config?.baseline ?? []);
  if (paths.length === 0) return { result, expiredFailure: false, suppressed: [] };
  const today = asOfValue ?? new Date().toISOString().slice(0, 10);
  const warnValue = state.optionValue("--baseline-warn-days");
  const warnWithinDays = warnValue === undefined ? DEFAULT_WARN_DAYS : Number(warnValue);
  const onExpired = (state.optionValue("--on-expired") ?? "resurface") as ExpiredPolicy;
  if (
    !isIsoDate(today) ||
    !Number.isInteger(warnWithinDays) ||
    warnWithinDays < 0 ||
    warnWithinDays > 365 ||
    !expiredPolicies.includes(onExpired)
  ) {
    return ctx.fail(
      "usage",
      t(
        "--today must be a date (YYYY-MM-DD), --baseline-warn-days a whole number from 0 to 365, and --on-expired one of {list}.",
        { list: expiredPolicies.join(", ") },
      ),
    );
  }
  let baseline: Awaited<ReturnType<typeof readBaselines>>;
  try {
    baseline = await readBaselines(paths.map((path) => resolve(path)));
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    return ctx.failActionable("parse", invalidConfig(detail));
  }
  const evaluated = evaluateBaseline(result, baseline, { today, warnWithinDays, onExpired });
  return {
    result: evaluated.result,
    suppressed: evaluated.suppressed,
    expiredFailure: expiredSuppressionsFail(onExpired, evaluated.expired),
  };
}

/** What the command prints. A number is the exit code for the whole run; `undefined` means the gates still apply. */
async function printFindings(
  state: Gated,
  result: ScanResult,
  asOfValue: string | undefined,
  ctx: CommandContext,
  sarifSuppressions: ReporterOptions["sarifSuppressions"],
): Promise<number | undefined> {
  if (state.command === "context") return printContextPacket(state, result, ctx);
  if (state.command === "report-issue") return printIssueReport(state, result, ctx);
  if (state.command === "explain") return printExplainedFinding(state, result, ctx);
  const { args, json, format } = state;
  if (args.includes("--interactive") && !json && format === "text" && canBrowse(process.stdin, process.stdout)) {
    await browseFindings(result, { input: process.stdin, output: process.stdout });
    return undefined;
  }
  if (args.includes("--why-red")) {
    const files = await readRunEvidence(state.optionValues("--why-red"));
    process.stdout.write(`${whyRedText(redCauses(files, result.findings))}\n\n`);
  }
  if (state.command === "scan" && args.includes("--by-owner")) return printByOwner(state, result, ctx);
  const identified = await identifyJsonScan(state, result);
  const report = state.command === "scan" && !artifactFlag(state) ? await withJobDeadlines(identified) : identified;
  const output = await renderScanReport(state, report, asOfValue, sarifSuppressions);
  process.stdout.write(`${output}\n`);
  if (!args.includes("--write-status")) return undefined;
  const statusRoot = resolve(state.pathArgument);
  await writeStatusFile(statusRoot, result);
  process.stderr.write(`Wrote ${STATUS_FILE_NAME} in ${statusRoot}.\n`);
  return undefined;
}

/** `context`: the migration packet for the one finding named on the command line. */
async function printContextPacket(state: Gated, result: ScanResult, ctx: CommandContext): Promise<number | undefined> {
  try {
    // findingId is required for context; runScanPipeline rejects a missing id before this runs.
    const packet = createMigrationPacket(
      result,
      requireFindingId(state.findingId),
      await bundledRules(),
      await readPinnedRuntimes(result.root),
    );
    process.stdout.write(`${state.json ? JSON.stringify(packet, null, 2) : renderMigrationPacketText(packet)}\n`);
  } catch (error) {
    return ctx.fail("data", error instanceof Error ? error.message : String(error));
  }
  return undefined;
}

/** `report-issue`: the issue text, printed or written where the user can review it. */
async function printIssueReport(state: Gated, result: ScanResult, ctx: CommandContext): Promise<number | undefined> {
  const finding = result.findings.find((candidate) => candidate.id === state.findingId);
  if (!finding)
    return ctx.fail("data", t("Finding not found: {id}", { id: state.findingId ?? "" }), "", "finding-not-found");
  try {
    const report = await createIssueReport(state.pathArgument, finding);
    const output = state.optionValue("--output");
    if (!output) {
      process.stdout.write(`${report}\n`);
      return undefined;
    }
    const destination = resolve(output);
    await writeFile(destination, report);
    process.stdout.write(
      `Wrote the report to ${destination}. Review it before you open an issue; Offing never opens one.\n`,
    );
  } catch (error) {
    if (error instanceof ReportIssueError) return ctx.failError(error);
    throw error;
  }
  return undefined;
}

/** `explain`: the one finding named on the command line, as text or as the JSON document. */
function printExplainedFinding(state: Gated, result: ScanResult, ctx: CommandContext): number | undefined {
  const finding = result.findings.find((candidate) => candidate.id === state.findingId);
  if (!finding)
    return ctx.fail("data", t("Finding not found: {id}", { id: state.findingId ?? "" }), "", "finding-not-found");
  process.stdout.write(`${state.json ? JSON.stringify(finding, null, 2) : renderFindingText(finding)}\n`);
  return undefined;
}

async function identifyJsonScan(state: Gated, result: ScanResult): Promise<ScanResult> {
  const format = state.format ?? (state.json ? "json" : "text");
  return state.command === "scan" && !state.demo && format === "json" ? identifyScan(result) : result;
}

/** The scan report in the format asked for; text and JSON are the fallback. */
async function renderScanReport(
  state: Gated,
  result: ScanResult,
  asOfValue: string | undefined,
  sarifSuppressions: ReporterOptions["sarifSuppressions"],
): Promise<string> {
  const { format, json, command } = state;
  const asOf = asOfValue ?? new Date().toISOString().slice(0, 10);
  const artifact = artifactFlag(state);
  const showAll = state.args.includes("--show-all");
  const firstRun = command === "scan" && !artifact && !(await hasPersonalConfig());
  const shown = state.rootLabel === undefined ? result : { ...result, root: state.rootLabel };
  if (format !== undefined) {
    const reporter = getScanReporter(format);
    if (reporter) {
      if (format === "html") {
        return reporter.render(shown, {
          // Only the shareable HTML report carries a forecast; building it would otherwise slow every other format down.
          forecast: command === "scan" ? buildForecast(result, await bundledRules(), asOf) : undefined,
        });
      }
      if (format === "sarif") {
        const sarifCategory = artifact ? `offing-${artifact.slice(2)}` : state.demo ? "offing-demo" : undefined;
        return reporter.render(shown, {
          sarifCategory,
          sarifSuppressions,
          predictions: sarifCategory === undefined ? await repositoryPredictions(result.root, asOf) : undefined,
        });
      }
      if (format === "mermaid") return reporter.render(shown, { asOf });
      return reporter.render(shown, { firstRun, showAll });
    }
  }
  if (json) return renderJson(shown);
  return renderText(shown, { firstRun, showAll });
}

/** Context always has a finding id by the time runScanFamily runs; this keeps TypeScript aligned. */
function requireFindingId(findingId: string | undefined): string {
  if (findingId === undefined) throw new Error(t("Missing finding ID."));
  return findingId;
}

/** Returns why `path` cannot be scanned as a repository root, or undefined when it is an existing directory. */
export async function repositoryRootProblem(path: string): Promise<ActionableMessage | undefined> {
  try {
    return (await stat(path)).isDirectory() ? undefined : unreadablePath(path, "not-directory");
  } catch (error) {
    return unreadablePath(path, (error as NodeJS.ErrnoException).code === "ENOENT" ? "missing" : "unreadable");
  }
}
