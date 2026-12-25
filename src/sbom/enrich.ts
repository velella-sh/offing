import { readFile } from "node:fs/promises";

import { EbbError } from "@velella/ebb/errors";
import { enrichSbom } from "@velella/ebb/sbom";

import { OffingError } from "../offing-error.js";

export async function enrichSbomFile(
  path: string,
  enrich: typeof enrichSbom = enrichSbom,
): Promise<ReturnType<typeof enrichSbom>["document"]> {
  let input: unknown;
  try {
    input = JSON.parse(await readFile(path, "utf8"));
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    throw new OffingError("invalid-sbom", `Cannot read SBOM ${path}: ${message}`);
  }
  try {
    return enrich(input, undefined, undefined, { predictions: true }).document;
  } catch (error) {
    if (error instanceof EbbError && error.code === "data-unavailable") {
      throw new OffingError("invalid-sbom", error.message);
    }
    throw error;
  }
}
