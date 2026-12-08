import { readFile } from "node:fs/promises";

import { checkDependency } from "../check-dependency.js";
import type { CheckDependencyInput, DependencyCheck } from "../check-dependency.js";
import { parsePurl } from "@velella/ebb/purl";
import { required } from "../required.js";
import { OffingError } from "../offing-error.js";

type JsonObject = Record<string, unknown>;

export interface SbomComponentCheck extends DependencyCheck {
  /** JSON Pointer to the component or external reference in the input BOM. */
  location: string;
  bomRef?: string;
  spdxId?: string;
}

interface ScanInputOptions {
  check?: (input: CheckDependencyInput) => DependencyCheck | Promise<DependencyCheck>;
  onMissingPurl?: (component: string, pointer: string) => void;
  onComponent?: (
    check: SbomComponentCheck,
    purl: string,
    owner: Readonly<JsonObject>,
    format: "cyclonedx" | "spdx",
  ) => void;
}

function missingPurl(value: JsonObject, pointer: string, options: ScanInputOptions): void {
  const name = typeof value.name === "string" && value.name.trim() ? value.name : pointer;
  options.onMissingPurl?.(name, pointer);
}

export class CycloneDxError extends OffingError {
  constructor(message: string) {
    super("invalid-sbom", message);
    this.name = "CycloneDxError";
  }
}

export class SpdxError extends OffingError {
  constructor(message: string) {
    super("invalid-sbom", message);
    this.name = "SpdxError";
  }
}

function object(value: unknown): value is JsonObject {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/**
 * Check CycloneDX JSON components using the offline dependency API. Components without
 * PURLs are skipped; no-data and version-dependent results remain explicit.
 * Results follow document order, including nested and metadata components.
 */
export async function scanCycloneDx(input: unknown, options: ScanInputOptions = {}): Promise<SbomComponentCheck[]> {
  if (
    !object(input) ||
    input.bomFormat !== "CycloneDX" ||
    typeof input.specVersion !== "string" ||
    !["1.3", "1.4", "1.5", "1.6", "1.7"].includes(input.specVersion)
  ) {
    throw new CycloneDxError("Expected a CycloneDX JSON BOM with specVersion 1.3 through 1.7.");
  }

  // Depth-first traversal with an explicit stack, so deep nesting cannot grow the call stack.
  const pending: Array<{ value: unknown; location: string }> = [];
  if (input.metadata !== undefined) {
    if (!object(input.metadata)) throw new CycloneDxError("CycloneDX metadata must be an object.");
    if (input.metadata.component !== undefined) {
      pending.push({ value: input.metadata.component, location: "/metadata/component" });
    }
  }
  queueChildren(input, "", pending);

  const results: SbomComponentCheck[] = [];
  while (pending.length > 0) {
    const { value, location } = required(pending.pop(), "the queued component");
    await checkCycloneDxComponent(value, location, pending, results, options);
  }
  return results;
}

/** Pushes a parent's children in reverse, so popping visits them in document order. */
function queueChildren(
  parent: JsonObject,
  location: string,
  pending: Array<{ value: unknown; location: string }>,
): void {
  if (parent.components === undefined) return;
  if (!Array.isArray(parent.components)) {
    throw new CycloneDxError(`CycloneDX ${location}/components must be an array of objects.`);
  }
  for (let index = parent.components.length - 1; index >= 0; index--) {
    pending.push({ value: parent.components[index], location: `${location}/components/${index}` });
  }
}

async function checkCycloneDxComponent(
  value: unknown,
  location: string,
  pending: Array<{ value: unknown; location: string }>,
  results: SbomComponentCheck[],
  options: ScanInputOptions,
): Promise<void> {
  if (!object(value)) throw new CycloneDxError(`CycloneDX ${location} must be an object.`);
  queueChildren(value, location, pending);
  if (value.purl === undefined || (options.onMissingPurl && value.purl === "")) {
    missingPurl(value, location, options);
    return;
  }
  if (
    typeof value.purl !== "string" ||
    (value.version !== undefined && typeof value.version !== "string") ||
    (value["bom-ref"] !== undefined && typeof value["bom-ref"] !== "string")
  ) {
    throw new CycloneDxError(`CycloneDX ${location} purl, version and bom-ref must be strings.`);
  }
  const check = await checkComponentPurl(
    value.purl,
    value.version,
    location,
    {
      ...(typeof value["bom-ref"] === "string" ? { bomRef: value["bom-ref"] } : {}),
    },
    options,
  );
  results.push(check);
  options.onComponent?.(check, value.purl, value, "cyclonedx");
}

async function checkComponentPurl(
  purl: string,
  version: unknown,
  location: string,
  identity: Pick<SbomComponentCheck, "bomRef">,
  options: ScanInputOptions,
): Promise<SbomComponentCheck> {
  try {
    // An explicit PURL version takes precedence over the component's version field.
    const resolved = parsePurl(purl).version ?? version;
    const check = await (options.check ?? checkDependency)({
      purl,
      ...(typeof resolved === "string" && resolved ? { version: resolved } : {}),
    });
    return { ...check, location, ...identity };
  } catch (error) {
    throw new CycloneDxError(
      `Cannot check CycloneDX ${location}: ${error instanceof Error ? error.message : String(error)}`,
    );
  }
}

/** Read a local CycloneDX JSON file without changing it or accessing the network. */
export async function scanCycloneDxFile(path: string): Promise<SbomComponentCheck[]> {
  let input: unknown;
  try {
    input = JSON.parse(await readFile(path, "utf8"));
  } catch (error) {
    throw new CycloneDxError(
      `Cannot read CycloneDX BOM ${path}: ${error instanceof Error ? error.message : String(error)}`,
    );
  }
  return scanCycloneDx(input);
}

/**
 * Check SPDX 2.3 JSON package external references of type purl using the offline dependency
 * API. Packages and references without PURLs are skipped; no-data and version-dependent
 * results remain explicit. Results follow document order.
 */
export async function scanSpdx(input: unknown, options: ScanInputOptions = {}): Promise<SbomComponentCheck[]> {
  if (!object(input) || input.spdxVersion !== "SPDX-2.3") {
    throw new SpdxError('Expected an SPDX JSON document with spdxVersion "SPDX-2.3".');
  }

  const results: SbomComponentCheck[] = [];
  if (input.packages === undefined) return results;
  if (!Array.isArray(input.packages)) throw new SpdxError("SPDX packages must be an array of objects.");
  for (const [index, pkg] of input.packages.entries()) {
    await scanSpdxPackage(pkg, `/packages/${index}`, results, options);
  }
  return results;
}

async function scanSpdxPackage(
  pkg: unknown,
  location: string,
  results: SbomComponentCheck[],
  options: ScanInputOptions,
): Promise<void> {
  if (!object(pkg)) throw new SpdxError(`SPDX ${location} must be an object.`);
  if (pkg.externalRefs === undefined) {
    missingPurl(pkg, location, options);
    return;
  }
  if (!Array.isArray(pkg.externalRefs)) {
    throw new SpdxError(`SPDX ${location}/externalRefs must be an array of objects.`);
  }
  if (
    (pkg.versionInfo !== undefined && typeof pkg.versionInfo !== "string") ||
    (pkg["SPDXID"] !== undefined && typeof pkg["SPDXID"] !== "string")
  ) {
    throw new SpdxError(`SPDX ${location} SPDXID and versionInfo must be strings.`);
  }
  const before = results.length;
  for (const [referenceIndex, reference] of pkg.externalRefs.entries()) {
    await scanSpdxReference(reference, `${location}/externalRefs/${referenceIndex}`, pkg, results, options);
  }
  if (before === results.length) missingPurl(pkg, location, options);
}

async function scanSpdxReference(
  reference: unknown,
  location: string,
  pkg: JsonObject,
  results: SbomComponentCheck[],
  options: ScanInputOptions,
): Promise<void> {
  if (!object(reference)) throw new SpdxError(`SPDX ${location} must be an object.`);
  if (typeof reference.referenceType !== "string") {
    throw new SpdxError(`SPDX ${location} referenceType must be a string.`);
  }
  if (reference.referenceType.toLowerCase() !== "purl") return;
  if (typeof reference.referenceLocator !== "string") {
    throw new SpdxError(`SPDX ${location} referenceLocator must be a string.`);
  }
  if (options.onMissingPurl && reference.referenceLocator === "") return;
  const check = await checkSpdxPurl(
    reference.referenceLocator,
    pkg,
    location,
    {
      ...(typeof pkg["SPDXID"] === "string" ? { spdxId: pkg["SPDXID"] } : {}),
    },
    options,
  );
  results.push(check);
  options.onComponent?.(check, reference.referenceLocator, pkg, "spdx");
}

async function checkSpdxPurl(
  purl: string,
  pkg: JsonObject,
  location: string,
  identity: Pick<SbomComponentCheck, "spdxId">,
  options: ScanInputOptions,
): Promise<SbomComponentCheck> {
  try {
    // An explicit PURL version takes precedence over the package's versionInfo field.
    const version = parsePurl(purl).version ?? pkg.versionInfo;
    const check = await (options.check ?? checkDependency)({
      purl,
      ...(typeof version === "string" && version ? { version } : {}),
    });
    return { ...check, location, ...identity };
  } catch (error) {
    throw new SpdxError(`Cannot check SPDX ${location}: ${error instanceof Error ? error.message : String(error)}`);
  }
}

/** Read a local SPDX JSON document without changing it or accessing the network. */
export async function scanSpdxFile(path: string): Promise<SbomComponentCheck[]> {
  let input: unknown;
  try {
    input = JSON.parse(await readFile(path, "utf8"));
  } catch (error) {
    throw new SpdxError(`Cannot read SPDX document ${path}: ${error instanceof Error ? error.message : String(error)}`);
  }
  return scanSpdx(input);
}

/** Detect and scan a JSON SBOM without invoking its generator. */
export async function scanSbomInput(input: unknown, options: ScanInputOptions): Promise<SbomComponentCheck[]> {
  if (object(input)) {
    if (input.bomFormat === "CycloneDX") return scanCycloneDx(input, options);
    if (typeof input.spdxVersion === "string") return scanSpdx(input, options);
    if (object(input.descriptor) && input.descriptor.name === "syft") return scanSyft(input.artifacts, options);
  }
  throw new OffingError("invalid-sbom", "Expected a CycloneDX, SPDX 2.3 or Syft JSON SBOM.");
}

async function scanSyft(artifacts: unknown, options: ScanInputOptions): Promise<SbomComponentCheck[]> {
  if (!Array.isArray(artifacts)) throw new OffingError("invalid-sbom", "Syft artifacts must be an array.");
  const results: SbomComponentCheck[] = [];
  for (const [index, value] of artifacts.entries()) {
    const location = `/artifacts/${index}`;
    if (!object(value)) throw new OffingError("invalid-sbom", `Syft ${location} must be an object.`);
    if (value.purl === undefined || value.purl === "") {
      missingPurl(value, location, options);
      continue;
    }
    if (typeof value.purl !== "string" || (value.version !== undefined && typeof value.version !== "string")) {
      throw new OffingError("invalid-sbom", `Syft ${location} purl and version must be strings.`);
    }
    try {
      const version = parsePurl(value.purl).version ?? value.version;
      const check = await (options.check ?? checkDependency)({ purl: value.purl, ...(version ? { version } : {}) });
      results.push({ ...check, location });
    } catch (error) {
      throw new OffingError(
        "invalid-sbom",
        `Cannot check Syft ${location}: ${error instanceof Error ? error.message : String(error)}`,
      );
    }
  }
  return results;
}
