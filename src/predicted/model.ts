import type { ActiveData } from "@velella/ebb/data-source";
import { predictEol } from "@velella/ebb/predict";
import { formatPurl, parsePurl } from "@velella/ebb/purl";
import { usesLegacyRegistry } from "../ebb-data.js";

import { reportPrediction, type ForecastPrediction } from "./presentation.js";

export { reportPrediction, type ForecastPrediction } from "./presentation.js";

/** Historical signed bundles cannot acquire predictions from a later package release. */
export function predictionAsOf(data: ActiveData, today: string): string | undefined {
  if (usesLegacyRegistry(data)) return undefined;
  const snapshot = data.info.createdAt?.slice(0, 10);
  return snapshot !== undefined && snapshot < today ? snapshot : today;
}

/** Preserve exact component identity for BOM annotations, including an explicit PURL version. */
export function predictComponent(purl: string, version: unknown, asOf: string): ForecastPrediction | undefined {
  const identity = parsePurl(purl);
  const resolved = identity.version ?? version;
  if (typeof resolved !== "string" || !resolved) return undefined;
  const prediction = predictEol(purl, resolved);
  if (!prediction || prediction.dataVersion.replaceAll(".", "-") > asOf) return undefined;
  return reportPrediction(prediction, formatPurl({ ...identity, version: resolved }));
}
