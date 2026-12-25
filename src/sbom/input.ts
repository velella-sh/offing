import { readFile } from "node:fs/promises";
import type { EolPrediction } from "@velella/ebb/forecast";
import { parsePurl } from "@velella/ebb/purl";
import { readSbom, type SbomComponent, type SbomFamily } from "@velella/ebb/sbom";
import { checkDependency, type CheckDependencyInput, type DependencyCheck } from "../check-dependency.js";
import { OffingError } from "../offing-error.js";

type JsonObject = Record<string, unknown>;

export interface SbomComponentCheck extends DependencyCheck {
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
    format: SbomFamily,
    predictions: readonly EolPrediction[],
  ) => void;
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

function atPointer(input: unknown, pointer: string): JsonObject {
  let value = input;
  for (const part of pointer.split("/").slice(1)) {
    const key = part.replaceAll("~1", "/").replaceAll("~0", "~");
    value = Array.isArray(value) ? value[Number(key)] : object(value) ? value[key] : undefined;
  }
  return object(value) ? value : {};
}

function validateStrings(owner: JsonObject, fields: string[], pointer: string): void {
  for (const key of fields) {
    if (owner[key] !== undefined && typeof owner[key] !== "string") {
      throw new Error(`${pointer}/${key} must be a string.`);
    }
  }
}

// Keep all SPDX 2.3 PURL references accepted by earlier Offing releases, including uppercase types.
function spdx2References(component: SbomComponent, owner: JsonObject): SbomComponent[] {
  validateStrings(owner, ["versionInfo", "SPDXID"], component.pointer);
  const refs: unknown[] = Array.isArray(owner.externalRefs) ? owner.externalRefs : [];
  return refs.flatMap((ref, index) => {
    const pointer = `${component.pointer}/externalRefs/${index}`;
    if (!object(ref) || typeof ref.referenceType !== "string") throw new Error(`${pointer} needs a referenceType.`);
    if (ref.referenceType.toLowerCase() !== "purl") return [];
    if (typeof ref.referenceLocator !== "string") throw new Error(`${pointer} needs a referenceLocator.`);
    return [{ ...component, purl: ref.referenceLocator, purlPointer: `${pointer}/referenceLocator` }];
  });
}

function validateCycloneDx(input: JsonObject): void {
  const metadata = input.metadata;
  if (typeof input.specVersion !== "string") throw new Error("CycloneDX specVersion must be a string.");
  if (metadata === undefined) return;
  if (!object(metadata) || (metadata.component !== undefined && !object(metadata.component))) {
    throw new Error("CycloneDX metadata and metadata.component must be objects.");
  }
}

async function checkComponent(
  component: SbomComponent,
  owner: JsonObject,
  format: SbomFamily,
  options: ScanInputOptions,
): Promise<SbomComponentCheck> {
  const { purl = "", id } = component;
  const location = componentLocation(component, format);
  try {
    const version = parsePurl(purl).version ?? component.version;
    const check = await (options.check ?? checkDependency)({ purl, ...(version ? { version } : {}) });
    const result = {
      ...check,
      location,
      ...(id === undefined ? {} : format === "cyclonedx" ? { bomRef: id } : { spdxId: id }),
    };
    options.onComponent?.(result, purl, owner, format, component.predictions);
    return result;
  } catch (error) {
    throw new Error(`Cannot check ${location}: ${error instanceof Error ? error.message : String(error)}`, {
      cause: error,
    });
  }
}

function componentLocation(component: SbomComponent, format: SbomFamily): string {
  if (format === "spdx2") return component.purlPointer?.replace(/\/referenceLocator$/, "") ?? component.pointer;
  // The existing report schema requires a nonempty pointer. For a standalone SPDX 3 package,
  // point to its identifying field rather than the empty pointer for the entire document.
  return component.pointer || component.purlPointer || "/type";
}

const pointerOrder = new Intl.Collator("en", { numeric: true });

async function scanEbb(input: unknown, options: ScanInputOptions, expected: "cyclonedx" | "spdx") {
  const errorType = expected === "cyclonedx" ? CycloneDxError : SpdxError;
  try {
    if (!object(input)) throw new Error("Expected a JSON object.");
    if (expected === "cyclonedx") validateCycloneDx(input);
    const { components, format } = readSbom(input, { format: expected });
    const ordered =
      format === "cyclonedx" ? [...components].sort((a, b) => pointerOrder.compare(a.pointer, b.pointer)) : components;
    const results: SbomComponentCheck[] = [];
    for (const component of ordered) {
      const owner = atPointer(input, component.pointer);
      if (format === "cyclonedx") validateStrings(owner, ["purl", "version", "bom-ref"], component.pointer);
      const references = format === "spdx2" ? spdx2References(component, owner) : [component];
      const usable = references.filter(({ purl }) => purl !== undefined && (purl !== "" || !options.onMissingPurl));
      if (usable.length === 0) missingPurl(component, options, componentLocation(component, format));
      for (const reference of usable) results.push(await checkComponent(reference, owner, format, options));
    }
    return results;
  } catch (error) {
    throw new errorType(
      `Expected ${expected === "cyclonedx" ? "a CycloneDX" : "an SPDX"} SBOM: ${error instanceof Error ? error.message : String(error)}`,
    );
  }
}

function missingPurl(
  component: Pick<SbomComponent, "name" | "pointer">,
  options: ScanInputOptions,
  pointer = component.pointer,
): void {
  options.onMissingPurl?.(component.name?.trim() ? component.name : pointer, pointer);
}

export function scanCycloneDx(input: unknown, options: ScanInputOptions = {}): Promise<SbomComponentCheck[]> {
  return scanEbb(input, options, "cyclonedx");
}

export function scanSpdx(input: unknown, options: ScanInputOptions = {}): Promise<SbomComponentCheck[]> {
  return scanEbb(input, options, "spdx");
}

async function readFileInput(path: string, format: "CycloneDX BOM" | "SPDX document"): Promise<unknown> {
  try {
    return JSON.parse(await readFile(path, "utf8"));
  } catch (error) {
    const errorType = format === "CycloneDX BOM" ? CycloneDxError : SpdxError;
    throw new errorType(`Cannot read ${format} ${path}: ${error instanceof Error ? error.message : String(error)}`);
  }
}

export async function scanCycloneDxFile(path: string): Promise<SbomComponentCheck[]> {
  return scanCycloneDx(await readFileInput(path, "CycloneDX BOM"));
}

export async function scanSpdxFile(path: string): Promise<SbomComponentCheck[]> {
  return scanSpdx(await readFileInput(path, "SPDX document"));
}

export async function scanSbomInput(input: unknown, options: ScanInputOptions): Promise<SbomComponentCheck[]> {
  if (object(input)) {
    if (input.bomFormat === "CycloneDX") return scanCycloneDx(input, options);
    if (typeof input.spdxVersion === "string" || input["@context"] !== undefined) return scanSpdx(input, options);
    if (object(input.descriptor) && input.descriptor.name === "syft") return scanSyft(input.artifacts, options);
  }
  throw new OffingError("invalid-sbom", "Expected a CycloneDX, SPDX 2.3/3.0 or Syft JSON SBOM.");
}

async function scanSyft(artifacts: unknown, options: ScanInputOptions): Promise<SbomComponentCheck[]> {
  if (!Array.isArray(artifacts)) throw new OffingError("invalid-sbom", "Syft artifacts must be an array.");
  const results: SbomComponentCheck[] = [];
  for (const [index, value] of artifacts.entries()) {
    const location = `/artifacts/${index}`;
    if (!object(value)) throw new OffingError("invalid-sbom", `Syft ${location} must be an object.`);
    if (value.purl === undefined || value.purl === "") {
      const name = typeof value.name === "string" ? value.name : location;
      missingPurl({ name, pointer: location }, options);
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
