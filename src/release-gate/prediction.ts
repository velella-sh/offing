import type { EolPrediction } from "@velella/ebb/predict";
import { formatPurl, parsePurl, purlIdentity } from "@velella/ebb/purl";
import { isIsoDate } from "@velella/ebb/registry";
import type { SbomFamily } from "@velella/ebb/sbom";
import { versContains } from "@velella/ebb/vers/index";
import { z } from "zod";
import { reportPrediction } from "../predicted/presentation.js";

const date = z.string().refine(isIsoDate);
const text = z.string().regex(/\S/);
const predictionSchema = z.strictObject({
  purl: z.string(),
  date,
  interval: z.strictObject({ earliest: date, latest: date }),
  confidence: z.union([z.number().min(0).max(1), z.enum(["low", "medium", "high"])]),
  method: text,
  sources: z
    .array(
      z
        .string()
        .regex(/^https:\/\/[^/\s?#@]+(?:[/?#][^\s]*)?$/)
        .refine((source) => URL.canParse(source)),
    )
    .min(1),
  modelVersion: text,
});

const CDX_PREDICTION = "offing:lifecycle:predictedEol:v1";
const SPDX_PREDICTION = "offing:predicted-eol:v1";

export type GatePrediction = z.infer<typeof predictionSchema>;

function object(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function payloads(owner: Readonly<Record<string, unknown>>, format: SbomFamily): string[] {
  if (format === "cyclonedx" && Array.isArray(owner.properties)) {
    return owner.properties.flatMap((entry: unknown) =>
      object(entry) && entry.name === CDX_PREDICTION && typeof entry.value === "string" ? [entry.value] : [],
    );
  }
  const prefix = `${SPDX_PREDICTION}:`;
  if (format !== "spdx2" || !Array.isArray(owner.annotations)) return [];
  return owner.annotations.flatMap((entry: unknown) =>
    object(entry) &&
    entry.annotator === "Tool: offing" &&
    entry.annotationType === "OTHER" &&
    typeof entry.comment === "string" &&
    entry.comment.startsWith(prefix)
      ? [entry.comment.slice(prefix.length)]
      : [],
  );
}

function fromEbb(prediction: EolPrediction, component: string, version: string): GatePrediction[] {
  try {
    if (purlIdentity(prediction.purl) !== purlIdentity(component) || !versContains(prediction.lineVers, version))
      return [];
    const result = predictionSchema.safeParse(reportPrediction(prediction, component));
    return result.success && withinInterval(result.data) ? [result.data] : [];
  } catch {
    return [];
  }
}

function withinInterval({ date, interval }: GatePrediction): boolean {
  return interval.earliest <= date && date <= interval.latest;
}

export function componentPredictions(
  purl: string,
  version: string,
  owner: Readonly<Record<string, unknown>>,
  format: SbomFamily,
  predictions: readonly EolPrediction[],
): GatePrediction[] {
  const legacy = payloads(owner, format);
  if (legacy.length === 0 && predictions.length === 0) return [];
  let component: string;
  try {
    component = formatPurl({ ...parsePurl(purl), version });
  } catch {
    return [];
  }
  const current = predictions.flatMap((prediction) => fromEbb(prediction, component, version));
  if (current.length > 0) return current;
  return legacy.flatMap((payload) => {
    try {
      const result = predictionSchema.safeParse(JSON.parse(payload));
      if (!result.success) return [];
      const prediction = result.data;
      if (prediction.purl !== component || !withinInterval(prediction)) return [];
      return [prediction];
    } catch {
      return [];
    }
  });
}
