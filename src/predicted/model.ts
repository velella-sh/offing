import type { ActiveData } from "@velella/ebb/data-source";
import { predictEol, type EolPrediction } from "@velella/ebb/predict";
import { formatPurl, parsePurl } from "@velella/ebb/purl";
import { usesLegacyRegistry } from "../ebb-data.js";

export interface ForecastPrediction {
  purl: string;
  date: string;
  interval: { earliest: string; latest: string };
  confidence: EolPrediction["confidence"];
  method: string;
  sources: string[];
  modelVersion: string;
}

/** Historical signed bundles cannot acquire predictions from a later package release. */
export function predictionAsOf(data: ActiveData, today: string): string | undefined {
  if (usesLegacyRegistry(data)) return undefined;
  const snapshot = data.info.createdAt?.slice(0, 10);
  return snapshot !== undefined && snapshot < today ? snapshot : today;
}

export function reportPrediction(prediction: EolPrediction, component?: string): ForecastPrediction {
  const { purl, line, predictedEnd, confidence, method, evidence, modelVersion } = prediction;
  return {
    purl: component ?? formatPurl({ ...parsePurl(purl), version: line }),
    date: predictedEnd.date,
    interval: { earliest: predictedEnd.low, latest: predictedEnd.high },
    confidence,
    method,
    sources: [...new Set(evidence.map(({ url }) => url))].sort(),
    modelVersion,
  };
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
