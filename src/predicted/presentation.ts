import type { EolPrediction } from "@velella/ebb/forecast";
import { formatPurl, parsePurl } from "@velella/ebb/purl";

export interface ForecastPrediction {
  purl: string;
  date: string;
  interval: { earliest: string; latest: string };
  confidence: EolPrediction["confidence"];
  method: string;
  sources: string[];
  modelVersion: string;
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
