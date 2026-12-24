import { resolve } from "node:path";

import { evaluateBaseline, expiredSuppressionsFail, readBaseline } from "./baseline.js";
import type { ExpiredPolicy } from "./baseline.js";
import type { Finding, ScanResult } from "./domain.js";
import { withEffort } from "./effort.js";
import type { ScanOptions } from "./engine/index.js";
import { withPackages } from "./monorepo.js";
import { supportWarning } from "./policy.js";
import { scanSbomFile } from "./sbom-scan.js";
import type { ImageInput } from "./image-scan/input.js";
import { scanWithBuiltIns } from "./scan-builtins.js";

/** One scan as an interface asks for it: the repository and the policies applied to what the engine finds. */
export interface ScanRequest {
  root: string;
  sbom?: string;
  image?: ImageInput;
  /** A baseline file, relative to `root`, whose suppressions are applied. */
  baselinePath?: string;
  /** The reference day (YYYY-MM-DD) for baseline expiry and minimum support. Defaults to today in UTC. */
  today?: string;
  baselineWarnDays?: number;
  onExpired?: ExpiredPolicy;
  /** Warn on lines whose support ends within this many days. */
  minSupportDays?: number;
  engine?: ScanOptions;
}

export interface ScanRequestOutcome {
  result: ScanResult;
  /** True when `onExpired` is `fail` and a suppression has expired. */
  expiredFailure: boolean;
  suppressed: Finding[];
}

/**
 * The one place a request becomes findings: scan with the built-in detectors, then apply minimum support and the
 * baseline in that order. The CLI, MCP server, language server, and GitHub Action all call this, so the same
 * request returns the same findings through each. Adapters only translate their input into a request and the
 * outcome into their output.
 */
export async function runScanRequest(request: ScanRequest): Promise<ScanRequestOutcome> {
  let result = await scanRequestInput(request);
  const today = request.today ?? new Date().toISOString().slice(0, 10);
  result = withEffort(supportWarning(result, request.minSupportDays, today));
  if (!request.image && !request.sbom) result = await withPackages(result);
  if (!request.baselinePath) return { result, expiredFailure: false, suppressed: [] };
  const evaluated = evaluateBaseline(result, await readBaseline(resolve(request.root, request.baselinePath)), {
    today,
    ...(request.baselineWarnDays === undefined ? {} : { warnWithinDays: request.baselineWarnDays }),
    ...(request.onExpired === undefined ? {} : { onExpired: request.onExpired }),
  });
  return {
    result: evaluated.result,
    suppressed: evaluated.suppressed,
    expiredFailure: expiredSuppressionsFail(request.onExpired, evaluated.expired),
  };
}

async function scanRequestInput(request: ScanRequest): Promise<ScanResult> {
  if (request.image) {
    const { scanImage } = await import("./image-scan/index.js");
    return scanImage(request.image, request.root, true);
  }
  if (request.sbom) return scanSbomFile(request.sbom, request.root, true);
  return scanWithBuiltIns(request.root, request.engine);
}
