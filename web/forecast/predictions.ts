import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { BUNDLE_FILE, SIGNATURE_FILE, cachedBundleDirectory, configureActiveData } from "@velella/ebb/data-source";
import { isDatedEnd, predictions, type PredictionTable } from "@velella/ebb/predict";
import { rulesFor } from "@velella/ebb/rules-for";
import { verifyArtifactSignature } from "@velella/ebb/verify";

import type { BrowserPrediction } from "../../src/forecast-tool/predictions.js";
import { reportPrediction } from "../../src/predicted/presentation.js";

interface SignedLifecycleRelease {
  version: string;
  bytes: Uint8Array;
  signature: string;
}

export function projectPredictions(identities: readonly string[]): BrowserPrediction[] {
  return [...new Set(identities)].flatMap((identity) => {
    const datedRanges = rulesFor(identity)
      .filter(isDatedEnd)
      .map(({ vers }) => vers);
    return predictions(identity).map((prediction) => ({
      identity,
      datedRanges,
      lineVers: prediction.lineVers,
      asOf: prediction.dataVersion.replaceAll(".", "-"),
      estimate: reportPrediction(prediction),
    }));
  });
}

/** The npm table can enter the site only when its bytes match the Ebb-signed dataset manifest. */
export async function buildPredictions(
  release: SignedLifecycleRelease,
  sums: Uint8Array,
  signature: Uint8Array,
): Promise<BrowserPrediction[]> {
  verifyArtifactSignature(sums, signature);
  const checksums = new Map(
    new TextDecoder()
      .decode(sums)
      .split("\n")
      .map((line) => {
        const [digest, name] = line.split("  ", 2);
        return [name, digest];
      }),
  );
  if (checksums.get(`ebb-data-${release.version}.json`) !== createHash("sha256").update(release.bytes).digest("hex")) {
    throw new Error("The signed Ebb dataset manifest does not describe this lifecycle bundle.");
  }
  const digest = checksums.get("prediction-table.json");
  if (digest === undefined) return [];
  const table = await readFile(new URL(import.meta.resolve("@velella/ebb/registry/tables/predictions.json")));
  if (createHash("sha256").update(table).digest("hex") !== digest) {
    throw new Error("The installed Ebb prediction table does not match the signed release.");
  }
  const records = (JSON.parse(new TextDecoder().decode(table)) as PredictionTable).predictions;
  const cacheDirectory = await mkdtemp(join(tmpdir(), "offing-forecast-ebb-"));
  try {
    const directory = cachedBundleDirectory(cacheDirectory, release.version);
    await mkdir(directory, { recursive: true });
    await Promise.all([
      writeFile(join(directory, BUNDLE_FILE), release.bytes),
      writeFile(join(directory, SIGNATURE_FILE), release.signature),
    ]);
    configureActiveData({ pinnedVersion: release.version, cacheDirectory });
    return projectPredictions(records.map(({ purl }) => purl));
  } finally {
    configureActiveData({});
    await rm(cacheDirectory, { force: true, recursive: true });
  }
}
