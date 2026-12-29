import process from "node:process";
import { relative, resolve } from "node:path";

import { builtInDetectors } from "../detectors/index.js";
import type { ScanResult, Severity } from "../domain.js";
import { severityValues } from "../domain.js";
import { scanRepository } from "../engine/index.js";
import { parseBoundedJson, readBoundedFile } from "../package-files.js";
import { buildReceipt, type Receipt } from "../receipt.js";
import { renderReceiptMarkdown } from "../receipt-markdown.js";
import { buildVerifyResult, identifyScan, isGitCommit } from "../verify-result.js";
import { afterGates, repositoryPhase, type Gated } from "./runtime.js";
import type { CliCommand } from "./types.js";
import { t } from "../i18n.js";

export const command: CliCommand = {
  name: "receipt",
  flags: ["--before", "--format", "--fail-on-introduced", "--json"],
  example: "offing receipt . --before before.json",
  usage: [
    "  offing receipt [path] --before <scan.json> [--format markdown|json|verify-result] [--fail-on-introduced]   # what a change resolved, left, or introduced; never runs a command",
  ],
  usageSlots: [29],
  run(args, ctx) {
    return afterGates("receipt", args, ctx, async (state) => {
      const early = await repositoryPhase(state, ctx);
      if (early !== undefined) return early;
      const receiptUsage = t("Usage: {command}", {
        command:
          "offing receipt [path] --before <scan.json> [--format markdown|json|verify-result] [--fail-on-introduced]",
      });
      const beforeIndex = state.args.indexOf("--before");
      const beforePath = beforeIndex === -1 ? undefined : state.args[beforeIndex + 1];
      if (beforePath === undefined || beforePath.startsWith("-")) return ctx.fail("usage", receiptUsage);
      if (state.positional.length > 1) return ctx.fail("usage", receiptUsage);
      const before = await readReceiptBaseline(resolve(beforePath));
      if (typeof before === "string")
        return ctx.fail("usage", t("Cannot use --before: {reason}", { reason: before }), `\n${receiptUsage}`);
      const after = await scanRepository(resolve(state.pathArgument), builtInDetectors, { noCache: state.noCache });
      const receipt = buildReceipt(before, after);
      process.stdout.write(await renderRequestedReceipt(state, beforePath, receipt, before, after));
      if (state.args.includes("--fail-on-introduced") && receipt.counts.introduced > 0) {
        return ctx.fail(
          "policy",
          receipt.counts.introduced === 1
            ? t("1 finding introduced (--fail-on-introduced).")
            : t("{count} findings introduced (--fail-on-introduced).", { count: receipt.counts.introduced }),
        );
      }
      return 0;
    });
  },
};

async function renderRequestedReceipt(
  state: Gated,
  beforePath: string,
  receipt: Receipt,
  before: ScanResult,
  after: ScanResult,
): Promise<string> {
  const verification = state.format === "verify-result";
  if (!verification && state.json) return `${JSON.stringify(receipt, null, 2)}\n`;
  const verifyResult = buildVerifyResult(receipt, before, await identifyScan(after));
  if (verification) return `${JSON.stringify(verifyResult, null, 2)}\n`;
  const reproduce = ["offing", "receipt", shellWord(state.pathArgument), "--before", shellWord(beforePath)].join(" ");
  return renderReceiptMarkdown(receipt, { reproduce, verifyResult });
}

/** A path as a shell word, relative to the working directory so the reproduce line never carries an absolute path. */
function shellWord(path: string): string {
  const relativePath = relative(process.cwd(), resolve(path)) || ".";
  return /^[\w@%+=:,./-]+$/.test(relativePath) ? relativePath : `'${relativePath.replaceAll("'", "'\\''")}'`;
}

function isJsonObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** The finding fields the scan output contract requires to be strings, in the order the contract reports them. */
const requiredFindingFields = ["id", "ruleId", "detector", "title", "summary"];

/** Why one finding's `location` breaks the scan output contract, or undefined when it does not. */
function findingLocationProblem(location: unknown): string | undefined {
  if (!isJsonObject(location) || typeof location.path !== "string") {
    return t('"{field}" is missing or not a string.', { field: "location.path" });
  }
  const line = location.line;
  if (line !== undefined && (!Number.isInteger(line) || (line as number) < 1)) {
    return t('"{field}" is not a positive integer.', { field: "location.line" });
  }
  return undefined;
}

/** Why one `migration.verification` entry breaks the scan output contract, or undefined when they all match. */
function verificationEntriesProblem(verification: unknown): string | undefined {
  if (!Array.isArray(verification)) return t('"{field}" is not an array.', { field: "migration.verification" });
  for (let index = 0; index < verification.length; index += 1) {
    const command = verification[index];
    if (!isJsonObject(command) || typeof command.command !== "string" || typeof command.purpose !== "string") {
      return t('"{field}" is not an object with command and purpose strings.', {
        field: `migration.verification[${index}]`,
      });
    }
  }
  return undefined;
}

/** Why one finding's `migration` block breaks the scan output contract, or undefined when it does not. */
function findingMigrationProblem(migration: unknown): string | undefined {
  if (!isJsonObject(migration)) return t('"{field}" is not an object.', { field: "migration" });
  const verification = migration.verification;
  return verification === undefined ? undefined : verificationEntriesProblem(verification);
}

/** Why one entry of a saved scan's `findings` does not match the scan output contract, or undefined when it does. */
function scanFindingProblem(value: unknown): string | undefined {
  if (!isJsonObject(value)) return t("the entry is not an object.");
  for (const field of requiredFindingFields) {
    if (typeof value[field] !== "string") return t('"{field}" is missing or not a string.', { field });
  }
  if (!severityValues.includes(value.severity as Severity))
    return t('"{field}" is not one of {list}.', { field: "severity", list: severityValues.join(", ") });
  const location = findingLocationProblem(value.location);
  if (location !== undefined) return location;
  if (!Array.isArray(value.sources)) return t('"{field}" is missing or not an array.', { field: "sources" });
  return value.migration === undefined ? undefined : findingMigrationProblem(value.migration);
}

/** Why the saved scan's `data` does not match the scan output contract, or undefined when it does. */
function scanDataProblem(value: unknown): string | undefined {
  if (!isJsonObject(value)) return t('"{field}" is not an object.', { field: "data" });
  if (value.source !== "bundled" && value.source !== "cache" && value.source !== "pinned")
    return t('"data.source" is not bundled, cache, or pinned.');
  if (typeof value.version !== "string") return t('"{field}" is missing or not a string.', { field: "data.version" });
  if (value.createdAt !== null && typeof value.createdAt !== "string")
    return t('"{field}" is neither a string nor null.', { field: "data.createdAt" });
  if (typeof value.reviewedThrough !== "string")
    return t('"{field}" is missing or not a string.', { field: "data.reviewedThrough" });
  if (!Number.isInteger(value.ageDays) || (value.ageDays as number) < 0)
    return t('"{field}" is not a non-negative integer.', { field: "data.ageDays" });
  if (typeof value.stale !== "boolean") return t('"{field}" is missing or not a boolean.', { field: "data.stale" });
  return undefined;
}

function isScanIdentity(value: unknown): boolean {
  return (
    isJsonObject(value) &&
    (value.commit === null || isGitCommit(value.commit)) &&
    (value.offingVersion === null || (typeof value.offingVersion === "string" && value.offingVersion.length > 0))
  );
}

/** Why a document is not an `offing.scan.v1` report, or undefined when it matches the contract. */
function scanReportProblem(value: unknown): string | undefined {
  if (!isJsonObject(value)) return t("the document is not a JSON object.");
  if (value.schemaVersion !== "offing.scan.v1") return t('"schemaVersion" is not "offing.scan.v1".');
  if (typeof value.root !== "string") return t('"{field}" is missing or not a string.', { field: "root" });
  if (typeof value.scannedAt !== "string") return t('"{field}" is missing or not a string.', { field: "scannedAt" });
  if (!Array.isArray(value.diagnostics) || value.diagnostics.some((entry) => typeof entry !== "string")) {
    return t('"diagnostics" is missing or not an array of strings.');
  }
  if (!Array.isArray(value.findings)) return t('"{field}" is missing or not an array.', { field: "findings" });
  for (let index = 0; index < value.findings.length; index += 1) {
    const problem = scanFindingProblem(value.findings[index]);
    if (problem !== undefined) return `findings[${index}] ${problem}`;
  }
  if (value.identity !== undefined && !isScanIdentity(value.identity))
    return t('"{field}" is not a scan identity.', { field: "identity" });
  if (value.data !== undefined) {
    const problem = scanDataProblem(value.data);
    if (problem !== undefined) return problem;
  }
  return undefined;
}

/**
 * Reads the `--before` file as untrusted input: the same size and nesting bounds the package-file parsers
 * apply, then a check against the scan output contract. Returns the reason it cannot be used, or the report.
 */
async function readReceiptBaseline(path: string): Promise<ScanResult | string> {
  let read: Awaited<ReturnType<typeof readBoundedFile>>;
  try {
    read = await readBoundedFile(path);
  } catch (error) {
    return t("{path} could not be read ({error}).", { path, error: (error as Error).message });
  }
  if (read === undefined) return t("{path} does not exist.", { path });
  if (read.skipped) return `${path}: ${read.skipped.detail}.`;
  const parsed = parseBoundedJson(read.contents);
  if (parsed === undefined) return t("{path} is not valid JSON.", { path });
  if (parsed.skipped) return `${path}: ${parsed.skipped.detail}.`;
  const problem = scanReportProblem(parsed.value);
  return problem === undefined
    ? (parsed.value as ScanResult)
    : t("{path} is not an offing.scan.v1 report: {problem}", { path, problem });
}
