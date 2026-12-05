import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { z } from "zod";
import { predictionConfidenceValues } from "../../src/domain.js";
import { browserPrediction } from "../../src/forecast-tool/predictions.js";
import type { ForecastPrediction } from "../../src/predicted/presentation.js";
import { evidenceDigest, type StudyArchive } from "./archive.js";

const date = z.iso.date();
const recordedInputs = new Set(["go.mod", "go.work", ".ruby-version", "rust-toolchain", "rust-toolchain.toml"]);
const identity = z.enum(["pkg:generic/golang", "pkg:generic/ruby", "pkg:generic/rust"]);
const snapshotSchema = z.object({
  sourceArchive: z.object({ asOf: date, sha256: z.hash("sha256") }),
  model: z.object({
    asOf: date,
    bundleVersion: z.string().regex(/^\d{4}\.\d{2}\.\d{2}$/u),
    runtimePackageVersion: z.string(),
    dataSha256: z.hash("sha256"),
    tableSha256: z.hash("sha256"),
    rankingSha256: z.hash("sha256"),
  }),
  projection: z
    .array(
      z.object({
        identity,
        datedRanges: z.array(z.string()),
        lineVers: z.string(),
        asOf: date,
        estimate: z.object({
          purl: z.string(),
          date,
          interval: z.object({ earliest: date, latest: date }),
          confidence: z.enum(predictionConfidenceValues),
          method: z.string(),
          sources: z.array(z.httpUrl()).min(1),
          modelVersion: z.string(),
        }),
      }),
    )
    .min(1),
  observations: z.array(
    z.object({
      repository: z.string().regex(/^[\w.-]+\/[\w.-]+$/u),
      commit: z.string().regex(/^[\da-f]{40}$/u),
      path: z.string().min(1),
      status: z.literal("ok"),
      sha256: z.hash("sha256"),
      pins: z.array(z.object({ purl: identity, version: z.string(), line: z.number().int().positive() })),
    }),
  ),
});

type Snapshot = z.infer<typeof snapshotSchema>;
const fileKey = (repository: string, commit: string, path: string) => JSON.stringify([repository, commit, path]);

function checkSnapshotSelection(observations: Snapshot["observations"], rows: StudyArchive["rows"]): void {
  const expected = new Set(
    rows.flatMap(({ repository, commit, capture }) =>
      (capture?.coverage?.filesRead ?? [])
        .filter((path) => recordedInputs.has(path.split("/").at(-1) ?? ""))
        .map((path) => fileKey(repository, commit, path)),
    ),
  );
  for (const { repository, commit, path } of observations) {
    if (!expected.delete(fileKey(repository, commit, path))) {
      throw new Error(`Unexpected or repeated prediction file: ${repository}@${commit}:${path}`);
    }
  }
  if (expected.size > 0) throw new Error(`Prediction evidence omits ${expected.size} recorded inputs.`);
}

export function summarizeStudyPredictions({ model, observations, projection }: Snapshot) {
  const pins = new Set<string>();
  const matches = new Map<string, { estimate: ForecastPrediction; repositories: Set<string> }>();
  for (const { repository, pins: declarations } of observations) {
    if (declarations.length > 0) pins.add(repository);
    for (const { purl, version } of declarations) {
      const estimate = browserPrediction(projection, purl, version, model.asOf);
      if (!estimate) continue;
      const row = matches.get(estimate.purl) ?? { estimate, repositories: new Set<string>() };
      row.repositories.add(repository);
      matches.set(estimate.purl, row);
    }
  }
  const rankings = [...matches.values()]
    .map(({ estimate, repositories }) => ({ ...estimate, repositories: repositories.size }))
    .sort((a, b) => b.repositories - a.repositories || a.purl.localeCompare(b.purl, "en"));
  return {
    model,
    files: observations.length,
    repositoriesWithFiles: new Set(observations.map(({ repository }) => repository)).size,
    repositoriesWithPins: pins.size,
    rankings,
  };
}

export async function loadStudyPredictionSupplement(root: string, archive: StudyArchive, digest: string) {
  const path = resolve(root, "benchmarks/state-of-eol/2027-prediction-evidence.json");
  const snapshot = snapshotSchema.parse(JSON.parse(await readFile(path, "utf8")));
  if (snapshot.sourceArchive.sha256 !== digest) return undefined;
  if (
    snapshot.sourceArchive.asOf !== archive.scans[0]?.plan.asOf ||
    snapshot.model.asOf <= snapshot.sourceArchive.asOf
  ) {
    throw new Error("Prediction supplement dates do not match the recorded study and later model snapshot.");
  }
  checkSnapshotSelection(snapshot.observations, archive.rows);
  const supplement = summarizeStudyPredictions(snapshot);
  if (evidenceDigest(Buffer.from(JSON.stringify(supplement.rankings))) !== snapshot.model.rankingSha256) {
    throw new Error("Prediction ranking no longer matches the recorded result.");
  }
  return supplement;
}
