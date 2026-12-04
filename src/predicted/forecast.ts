import { predictEol, predictions, type EolPrediction } from "@velella/ebb/predict";
import { formatPurl, parsePurl } from "@velella/ebb/purl";

import { driftCollectors } from "../drift/index.js";
import type { DriftCollector, RuntimePin } from "../drift/types.js";

export interface ForecastPrediction {
  purl: string;
  date: string;
  interval: { earliest: string; latest: string };
  confidence: EolPrediction["confidence"];
  method: string;
  sources: string[];
  modelVersion: string;
}

/** Preserve a declared patch where available, including version tags with a runtime or image suffix. */
function declaredVersion(pin: RuntimePin): string | undefined {
  if (pin.release === undefined) return undefined;
  const literal = /^(?:go|ruby-|v)?(\d+\.\d+(?:\.\d+)?)(?:$|[-+]|rc\d+$)/u.exec(pin.raw)?.[1];
  return literal?.startsWith(`${pin.release}.`) ? literal : pin.release;
}

function reportPrediction(prediction: EolPrediction): ForecastPrediction {
  const { purl, line, predictedEnd, confidence, method, evidence, modelVersion } = prediction;
  return {
    purl: formatPurl({ ...parsePurl(purl), version: line }),
    date: predictedEnd.date,
    interval: { earliest: predictedEnd.low, latest: predictedEnd.high },
    confidence,
    method,
    sources: [...new Set(evidence.map(({ url }) => url))].sort(),
    modelVersion,
  };
}

async function runtimePredictions(
  collector: DriftCollector,
  root: string,
  today: string,
): Promise<ForecastPrediction[]> {
  const runtime = collector.runtime === "go" ? "golang" : collector.runtime;
  const purl = `pkg:generic/${runtime}`;
  if (!predictions(purl).some(({ dataVersion }) => dataVersion.replaceAll(".", "-") <= today)) return [];
  const found: ForecastPrediction[] = [];
  for (const pin of await collector.collect(root)) {
    const version = declaredVersion(pin);
    if (version === undefined) continue;
    const prediction = predictEol(purl, version);
    if (prediction && prediction.dataVersion.replaceAll(".", "-") <= today) {
      found.push(reportPrediction(prediction));
    }
  }
  return found;
}

/** Forecast the runtime lines observed by existing repository collectors using Ebb's released estimates. */
export async function repositoryPredictions(root: string, today: string): Promise<ForecastPrediction[]> {
  const all = await Promise.all(driftCollectors.map((collector) => runtimePredictions(collector, root, today)));
  return [...new Map(all.flat().map((prediction) => [prediction.purl, prediction])).values()].sort(
    (left, right) => left.date.localeCompare(right.date) || left.purl.localeCompare(right.purl),
  );
}
