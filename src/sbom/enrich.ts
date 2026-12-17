import { readFile } from "node:fs/promises";

import { createEbb } from "@velella/ebb/create";
import { EbbError } from "@velella/ebb/errors";
import { enrichSbom } from "@velella/ebb/sbom";

import { getActiveData, usesLegacyRegistry } from "../ebb-data.js";
import { OffingError } from "../offing-error.js";
import { lifecycleRules } from "./lifecycle.js";

export async function enrichSbomFile(path: string) {
  let input: unknown;
  try {
    input = JSON.parse(await readFile(path, "utf8"));
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    throw new OffingError("invalid-sbom", `Cannot read SBOM ${path}: ${message}`);
  }
  const active = await getActiveData();
  // Historical pins have already been verified and normalized by Offing's data reader.
  const options = usesLegacyRegistry(active) ? { ebb: createEbb({ ecosystems: [await lifecycleRules(active)] }) } : {};
  try {
    return enrichSbom(input, undefined, undefined, { ...options, predictions: true }).document;
  } catch (error) {
    if (error instanceof EbbError && error.code === "data-unavailable") {
      throw new OffingError("invalid-sbom", error.message);
    }
    throw error;
  }
}
