import { predictEol, predictions } from "@velella/ebb/forecast";

import { driftCollectors } from "../drift/index.js";
import type { DriftCollector, RuntimePin } from "../drift/types.js";
import { getActiveData } from "../ebb-data.js";
import { predictionAsOf, reportPrediction, type ForecastPrediction } from "./model.js";

export type { ForecastPrediction } from "./model.js";

export interface RuntimePrediction {
  estimate: ForecastPrediction;
  runtime: string;
  path: string;
  line: number;
}

/** Preserve a declared patch where available, including version tags with a runtime or image suffix. */
function declaredVersion(pin: RuntimePin): string | undefined {
  if (pin.release === undefined) return undefined;
  const literal = /^(?:go|ruby-|v)?(\d+\.\d+(?:\.\d+)?)(?:$|[-+]|rc\d+$)/u.exec(pin.raw)?.[1];
  return literal?.startsWith(`${pin.release}.`) ? literal : pin.release;
}

async function runtimePredictions(
  collector: DriftCollector,
  root: string,
  today: string,
): Promise<RuntimePrediction[]> {
  const runtime = collector.runtime === "go" ? "golang" : collector.runtime;
  const purl = `pkg:generic/${runtime}`;
  if (!predictions(purl).some(({ dataVersion }) => dataVersion.replaceAll(".", "-") <= today)) return [];
  const found: RuntimePrediction[] = [];
  for (const pin of await collector.collect(root)) {
    const version = declaredVersion(pin);
    if (version === undefined) continue;
    const prediction = predictEol(purl, version);
    if (prediction && prediction.dataVersion.replaceAll(".", "-") <= today) {
      found.push({
        estimate: reportPrediction(prediction),
        runtime: collector.runtime,
        path: pin.path,
        line: pin.line,
      });
    }
  }
  return found;
}

/** Forecast the runtime lines observed by existing repository collectors using Ebb's released estimates. */
export async function repositoryPredictionEvidence(root: string, today: string): Promise<RuntimePrediction[]> {
  const asOf = predictionAsOf(await getActiveData(), today);
  if (!asOf) return [];
  const all = await Promise.all(driftCollectors.map((collector) => runtimePredictions(collector, root, asOf)));
  return all.flat();
}

export async function repositoryPredictions(root: string, today: string): Promise<ForecastPrediction[]> {
  const all = await repositoryPredictionEvidence(root, today);
  const estimates = all.map(({ estimate }) => estimate);
  return [...new Map(estimates.map((prediction) => [prediction.purl, prediction])).values()].sort(
    (left, right) => left.date.localeCompare(right.date) || left.purl.localeCompare(right.purl),
  );
}
