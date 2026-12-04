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
  SPDX_PREDICTION,
  predictionStatement,
  sbomPredictionContext,
  type SbomPredictionContext,
} from "./prediction.js";

type JsonObject = Record<string, unknown>;

export class SpdxError extends OffingError {
  constructor(message: string) {
    super("invalid-sbom", message);
    this.name = "SpdxError";
  }
}

function object(value: unknown): value is JsonObject {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

const ANNOTATOR = "Tool: offing";
const EVIDENCE_TYPE = "documentation";

/** Structured comment so re-enrichment can recognise Offing milestones without a clock. */
function milestoneComment(milestone: string, deadline: string): string {
  return `offing:lifecycle:milestone:${milestone}:${deadline}`;
}

/**
 * Enrich a copy, preserving every existing field and array entry. PURL identity and VERS
 * matching use the same offline rules as dependency checks. Undated, symbol-only and
 * version-dependent claims cannot establish a package milestone and are omitted.
 * Lifecycle facts are package annotations; evidence URLs are OTHER externalRefs.
 */
export function enrichSpdx(
  input: unknown,
  rules: readonly RegistryV2Rule[],
  context?: SbomPredictionContext,
): JsonObject {
  if (!object(input) || input.spdxVersion !== "SPDX-2.3") {
    throw new SpdxError('Expected an SPDX JSON document with spdxVersion "SPDX-2.3".');
  }
  const document = structuredClone(input);
  const candidates = milestoneCandidates(rules);

  if (document.packages === undefined) return document;
  if (!Array.isArray(document.packages) || !document.packages.every(object)) {
    throw new SpdxError("SPDX packages must be an array of objects.");
  }
  for (const [index, pkg] of document.packages.entries()) {
    enrichPackage(pkg, `/packages/${index}`, candidates, context);
  }
  return document;
}

function enrichPackage(
  pkg: JsonObject,
  location: string,
  candidates: readonly RegistryV2Rule[],
  context: SbomPredictionContext | undefined,
): void {
  assertPackageFields(pkg, location);
  const annotations = entries(pkg, "annotations", location);
  const externalRefs = entries(pkg, "externalRefs", location);
  let changed = false;

  for (const [referenceIndex, reference] of externalRefs.entries()) {
    const matched = purlFindings(reference, `${location}/externalRefs/${referenceIndex}`, pkg, candidates);
    if (!matched) continue;
    const { purl, findings } = matched;
    if (findings.length === 0 && context && addPredictionAnnotation(annotations, purl, pkg.versionInfo, context)) {
      pkg.annotations = annotations;
    }
    for (const finding of findings) {
      if (addMilestoneAnnotation(annotations, finding)) changed = true;
      if (addEvidenceReferences(externalRefs, finding)) changed = true;
    }
  }

  if (changed) {
    pkg.annotations = annotations;
    pkg.externalRefs = externalRefs;
  }
}

function assertPackageFields(pkg: JsonObject, location: string): void {
  if (
    (pkg.versionInfo !== undefined && typeof pkg.versionInfo !== "string") ||
    (pkg["SPDXID"] !== undefined && typeof pkg["SPDXID"] !== "string")
  ) {
    throw new SpdxError(`SPDX ${location} SPDXID and versionInfo must be strings.`);
  }
}

/** Findings for one external reference; only PURL references with a string locator are matched. */
function purlFindings(
  reference: JsonObject,
  location: string,
  pkg: JsonObject,
  candidates: readonly RegistryV2Rule[],
): { purl: string; findings: DependencyFinding[] } | undefined {
  if (typeof reference.referenceType !== "string") {
    throw new SpdxError(`SPDX ${location} referenceType must be a string.`);
  }
  if (reference.referenceType.toLowerCase() !== "purl") return undefined;
  if (typeof reference.referenceLocator !== "string") {
    throw new SpdxError(`SPDX ${location} referenceLocator must be a string.`);
  }

  let result;
  try {
    const version = parsePurl(reference.referenceLocator).version ?? pkg.versionInfo;
    result = checkAgainst(candidates, {
      purl: reference.referenceLocator,
      ...(typeof version === "string" && version ? { version } : {}),
    });
  } catch (error) {
    throw new SpdxError(
      `Cannot match package ${reference.referenceLocator}: ${error instanceof Error ? error.message : String(error)}`,
    );
  }
  return { purl: reference.referenceLocator, findings: result.status === "affected" ? result.findings : [] };
}

function addPredictionAnnotation(
  annotations: JsonObject[],
  purl: string,
  version: unknown,
  context: SbomPredictionContext,
): boolean {
  const statement = predictionStatement(purl, version, context);
  if (statement === undefined) return false;
  const comment = `${SPDX_PREDICTION}:${statement}`;
  if (annotations.some((annotation) => annotation.annotator === ANNOTATOR && annotation.comment === comment)) {
    return false;
  }
  annotations.push({ annotationDate: context.createdAt, annotationType: "OTHER", annotator: ANNOTATOR, comment });
  return true;
}

/** Adds the milestone annotation unless an identical one is present; returns whether it was added. */
function addMilestoneAnnotation(annotations: JsonObject[], finding: DependencyFinding): boolean {
  const milestone = required(milestoneNames[finding.event], "the milestone");
  const comment = milestoneComment(milestone, required(finding.deadline, "the deadline"));
  if (annotations.some((annotation) => annotation.comment === comment)) return false;
  annotations.push({
    annotationDate: `${required(finding.deadline, "the deadline")}T00:00:00Z`,
    annotationType: "OTHER",
    annotator: ANNOTATOR,
    comment,
  });
  return true;
}

/** Adds one evidence reference per source URL not already present; returns whether any was added. */
function addEvidenceReferences(externalRefs: JsonObject[], finding: DependencyFinding): boolean {
  let changed = false;
  for (const source of finding.sources) {
    if (externalRefs.some((ref) => ref.referenceLocator === source.url)) continue;
    externalRefs.push({
      referenceCategory: "OTHER",
      referenceType: EVIDENCE_TYPE,
      referenceLocator: source.url,
      comment: source.title,
    });
    changed = true;
  }
  return changed;
}

function entries(parent: JsonObject, key: string, location: string): JsonObject[] {
  const value = parent[key];
  if (value === undefined) return [];
  if (!Array.isArray(value) || !value.every(object)) {
    throw new SpdxError(`SPDX ${location}/${key} must be an array of objects.`);
  }
  return value;
}

/** Reads local JSON and the active (optionally pinned) lifecycle data; never writes the input. */
export async function enrichSpdxFile(path: string, data?: ActiveData): Promise<JsonObject> {
  let input: unknown;
  try {
    input = JSON.parse(await readFile(path, "utf8"));
  } catch (error) {
    throw new SpdxError(`Cannot read SPDX document ${path}: ${error instanceof Error ? error.message : String(error)}`);
  }
  const active = data ?? (await getActiveData());
  return enrichSpdx(
    input,
    await lifecycleRules(active),
    data === undefined ? sbomPredictionContext(active) : undefined,
  );
}
