import type { ActiveData } from "@velella/ebb/data-source";
import { predictComponent, predictionAsOf } from "../predicted/model.js";

export const CDX_PREDICTION = "offing:lifecycle:predictedEol:v1";
export const SPDX_PREDICTION = "offing:predicted-eol:v1";

export interface SbomPredictionContext {
  asOf: string;
  createdAt: string;
}

export function sbomPredictionContext(data: ActiveData, now = new Date()): SbomPredictionContext | undefined {
  const createdAt = `${now.toISOString().slice(0, 19)}Z`;
  const asOf = predictionAsOf(data, createdAt.slice(0, 10));
  return asOf ? { asOf, createdAt } : undefined;
}

export function predictionStatement(
  purl: string,
  version: unknown,
  context: SbomPredictionContext | undefined,
): string | undefined {
  if (!context) return undefined;
  const prediction = predictComponent(purl, version, context.asOf);
  return prediction ? JSON.stringify(prediction) : undefined;
}
