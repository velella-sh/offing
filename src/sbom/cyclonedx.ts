import { readFile } from "node:fs/promises";

import { getActiveData } from "../ebb-data.js";
import { checkAgainst } from "../check-dependency.js";
import type { DependencyFinding } from "../check-dependency.js";
import type { ActiveData } from "@velella/ebb/data-source";
import { parsePurl } from "@velella/ebb/purl";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import { required } from "../required.js";
import "@velella/ebb/vers/index";
import { OffingError } from "../offing-error.js";
import { lifecycleRules, milestoneCandidates, milestoneNames } from "./lifecycle.js";
import {
  CDX_PREDICTION,
  predictionStatement,
  sbomPredictionContext,
  type SbomPredictionContext,
} from "./prediction.js";

type JsonObject = Record<string, unknown>;

export class CycloneDxError extends OffingError {
  constructor(message: string) {
    super("invalid-sbom", message);
    this.name = "CycloneDxError";
  }
}

function object(value: unknown): value is JsonObject {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/**
 * Enrich a copy, preserving every existing field and array entry. PURL identity and VERS
 * matching use the same offline rules as dependency checks. Undated, symbol-only and
 * version-dependent claims cannot establish a component milestone and are omitted.
 */
export function enrichCycloneDx(
  input: unknown,
  rules: readonly RegistryV2Rule[],
  context?: SbomPredictionContext,
): JsonObject {
  if (
    !object(input) ||
    input.bomFormat !== "CycloneDX" ||
    typeof input.specVersion !== "string" ||
    !["1.3", "1.4", "1.5", "1.6"].includes(input.specVersion)
  ) {
    throw new CycloneDxError("Expected a CycloneDX JSON BOM with specVersion 1.3, 1.4, 1.5 or 1.6.");
  }
  const bom = structuredClone(input);
  const candidates = milestoneCandidates(rules);

  for (const value of entries(bom, "components")) enrichComponent(value, candidates, context);
  if (bom.metadata !== undefined) {
    if (!object(bom.metadata)) throw new CycloneDxError("CycloneDX metadata must be an object.");
    if (bom.metadata.component !== undefined) enrichComponent(bom.metadata.component, candidates, context);
  }
  return bom;
}

function entries(parent: JsonObject, key: string): JsonObject[] {
  const value = parent[key];
  if (value === undefined) return [];
  if (!Array.isArray(value) || !value.every(object)) {
    throw new CycloneDxError(`CycloneDX ${key} must be an array of objects.`);
  }
  return value;
}

/** Enriches a component and, depth first, its nested components. */
function enrichComponent(
  value: unknown,
  candidates: readonly RegistryV2Rule[],
  context: SbomPredictionContext | undefined,
): void {
  if (!object(value)) throw new CycloneDxError("CycloneDX component must be an object.");
  const children = entries(value, "components");
  const properties = entries(value, "properties");
  const references = entries(value, "externalReferences");
  if (value.purl !== undefined) enrichPurlComponent(value, properties, references, candidates, context);
  for (const child of children) enrichComponent(child, candidates, context);
}

function enrichPurlComponent(
  value: JsonObject,
  properties: JsonObject[],
  references: JsonObject[],
  candidates: readonly RegistryV2Rule[],
  context: SbomPredictionContext | undefined,
): void {
  const { purl } = value;
  if (typeof purl !== "string" || (value.version !== undefined && typeof value.version !== "string")) {
    throw new CycloneDxError("CycloneDX component purl and version must be strings.");
  }
  const result = checkComponentPurl(purl, value.version, candidates);
  if (result.status !== "affected") {
    const statement = predictionStatement(purl, value.version, context);
    if (statement !== undefined) {
      addProperty(properties, CDX_PREDICTION, statement);
      value.properties = properties;
    }
    return;
  }

  for (const finding of result.findings) {
    addLifecycleProperties(properties, finding);
    addEvidenceReferences(references, finding);
  }
  value.properties = properties;
  if (references.length > 0) value.externalReferences = references;
}

function checkComponentPurl(
  purl: string,
  version: unknown,
  candidates: readonly RegistryV2Rule[],
): ReturnType<typeof checkAgainst> {
  try {
    const resolved = parsePurl(purl).version ?? version;
    return checkAgainst(candidates, {
      purl,
      ...(typeof resolved === "string" && resolved ? { version: resolved } : {}),
    });
  } catch (error) {
    throw new CycloneDxError(
      `Cannot match component ${purl}: ${error instanceof Error ? error.message : String(error)}`,
    );
  }
}

function addProperty(properties: JsonObject[], name: string, value: string): void {
  if (properties.some((property) => property.name === name && property.value === value)) return;
  properties.push({ name, value });
}

function addLifecycleProperties(properties: JsonObject[], finding: DependencyFinding): void {
  const milestone = required(milestoneNames[finding.event], "the milestone");
  addProperty(properties, `cdx:lifecycle:milestone:${milestone}`, required(finding.deadline, "the deadline"));
  addProperty(properties, "offing:lifecycle:ruleId", finding.ruleId);
  for (const { url } of finding.sources) addProperty(properties, "offing:lifecycle:source", url);
  if (finding.replacement) addProperty(properties, "offing:lifecycle:replacement", finding.replacement);
}

/** Adds one documentation reference per source URL not already present. */
function addEvidenceReferences(references: JsonObject[], finding: DependencyFinding): void {
  for (const source of finding.sources) {
    if (references.some((reference) => reference.url === source.url)) continue;
    references.push({ type: "documentation", url: source.url, comment: source.title });
  }
}

/** Reads local JSON and the active (optionally pinned) lifecycle data; never writes the input. */
export async function enrichCycloneDxFile(path: string, data?: ActiveData): Promise<JsonObject> {
  let input: unknown;
  try {
    input = JSON.parse(await readFile(path, "utf8"));
  } catch (error) {
    throw new CycloneDxError(
      `Cannot read CycloneDX BOM ${path}: ${error instanceof Error ? error.message : String(error)}`,
    );
  }
  const active = data ?? (await getActiveData());
  return enrichCycloneDx(
    input,
    await lifecycleRules(active),
    data === undefined ? sbomPredictionContext(active) : undefined,
  );
}
