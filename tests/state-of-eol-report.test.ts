import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { copyFile, mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test, type TestContext } from "node:test";
import { promisify } from "node:util";
import { gzipSync } from "node:zlib";
import { evidenceDigest, loadStudyArchive, type StudyArchive } from "../tools/state-of-eol/archive.js";
import { readCohort } from "../tools/state-of-eol/cohort.js";
import { loadStudyPredictionSupplement, summarizeStudyPredictions } from "../tools/state-of-eol/predictions.js";
import { defaultArchive, evaluateStudy, renderStudyCollections } from "../tools/state-of-eol/report.js";
import { defaultCohort } from "../tools/state-of-eol/scan.js";

const run = promisify(execFile);
const evidencePath = "benchmarks/state-of-eol/2027-prediction-evidence.json";
const reportScript = resolve("dist/tools/state-of-eol/report.js");

async function scratch(t: TestContext): Promise<string> {
  const directory = await mkdtemp(join(tmpdir(), "offing-study-report-"));
  t.after(() => rm(directory, { recursive: true, force: true }));
  return directory;
}

const parse = <T>(data: Record<string, string>, file: string): T =>
  JSON.parse(data[file] ?? assert.fail(`Missing ${file}`)) as T;

test("renders every published collection from the recorded archive with its prediction supplement", async () => {
  const data = await renderStudyCollections(".");
  assert.deepEqual(Object.keys(data).sort(), [
    "state-of-eol-2027-actions.json",
    "state-of-eol-2027-blockers.json",
    "state-of-eol-2027-ecosystems.json",
    "state-of-eol-2027-gallery.json",
    "state-of-eol-2027-headlines.json",
    "state-of-eol-2027-predictions.json",
    "state-of-eol-2027-run.json",
    "state-of-eol-2027-upgrade-coverage.json",
    "state-of-eol-2027.json",
  ]);
  for (const contents of Object.values(data)) assert.ok(contents.endsWith("}\n") || contents.endsWith("]\n"));

  const report = parse<{
    schemaVersion: string;
    asOf: string;
    rawDigest: string;
    coverage: { cohort: number; scanned: number };
    retries: { repositories: number; attempts: number; recovered: number };
    gallery: { repository: string; commit: string; forecast: string }[];
    predictionSupplement: { rankings: unknown[] } | null;
  }>(data, "state-of-eol-2027.json");
  assert.equal(report.schemaVersion, "offing.state-of-eol.report.v1");
  assert.equal(report.rawDigest, evidenceDigest(await readFile(defaultArchive)));
  assert.equal(report.coverage.cohort, 1000);
  assert.ok(report.retries.repositories <= report.retries.attempts + report.retries.repositories);
  assert.ok(report.retries.recovered <= report.retries.repositories);
  assert.ok(report.gallery.length > 0 && report.gallery.length <= 50);
  for (const { repository, commit, forecast } of report.gallery) {
    assert.ok(forecast.startsWith(`[${repository}](https://velella.sh/offing/forecast/app/#github/${repository}@`));
    assert.ok(forecast.endsWith(`${commit})`));
  }
  assert.ok(report.predictionSupplement && report.predictionSupplement.rankings.length > 0);

  const [record] = parse<Record<string, string | number>[]>(data, "state-of-eol-2027-run.json");
  assert.ok(record);
  assert.equal(record.id, "state-of-eol-2027");
  assert.equal(record.rawDigest, report.rawDigest);
  assert.match(
    String(record.scanner),
    /^\[[\da-f]{40}\]\(https:\/\/github\.com\/velella-sh\/offing\/commit\/[\da-f]{40}\)$/,
  );
  assert.match(String(record.lineage), /^\d+\/\d+ \(\d+\.\d%\)$/);
  assert.match(String(record.predictionSummary), /Go, Ruby and Rust pin files/);
  assert.match(String(record.predictionSummary), /releases\/tag\/data-v\d{4}\.\d{2}\.\d{2}/);
  assert.match(String(record.predictionSources), /^- (Go|Ruby|Rust) /);

  const headlines = parse<{ id: string; result: unknown; noData: string }[]>(data, "state-of-eol-2027-headlines.json");
  assert.deepEqual(
    headlines.map(({ id }) => id),
    ["ended-runtime", "days-to-next", "leading-item", "predictions"],
  );
  assert.match(String(headlines[0]?.result), /^\d+\/\d+ \(\d+\.\d%\)$/);
  assert.equal(headlines[3]?.noData, "Unmeasured");

  const predictions = parse<{ id: string; line: string; interval: string; repositories: number }[]>(
    data,
    "state-of-eol-2027-predictions.json",
  );
  assert.ok(predictions.length > 0);
  for (const row of predictions) {
    assert.match(row.line, /^(Go|Ruby|Rust) \S+$/);
    assert.match(row.interval, /^\d{4}-\d{2}-\d{2} to \d{4}-\d{2}-\d{2}$/);
  }
  const counts = predictions.map(({ repositories }) => repositories);
  assert.deepEqual(
    counts,
    [...counts].sort((a, b) => b - a),
  );

  const actions = parse<{ id: string; runtime: string }[]>(data, "state-of-eol-2027-actions.json");
  assert.deepEqual(
    actions.map(({ id }) => id),
    actions.map((_, index) => `runtime-${index + 1}`),
  );
  const blockers = parse<{ id: string; target: string; affected: number }[]>(data, "state-of-eol-2027-blockers.json");
  for (const row of blockers) assert.match(row.id, /^target-\d+-package-\d+$/);
  const upgrades = parse<{ id: string; target: string; packages: number }[]>(
    data,
    "state-of-eol-2027-upgrade-coverage.json",
  );
  assert.deepEqual(
    upgrades.map(({ id, target }) => [id, target]),
    [
      ["target-1", "Node.js 22"],
      ["target-2", "Python 3.13"],
    ],
  );
  assert.ok(upgrades.every(({ packages }) => Number.isInteger(packages)));
  const ecosystems = parse<{ id: string; unknown: string }[]>(data, "state-of-eol-2027-ecosystems.json");
  assert.ok(ecosystems.every(({ unknown }) => / \(\d+\.\d%\)$/.test(unknown)));
});

async function studyRoot(t: TestContext) {
  const root = await scratch(t);
  await mkdir(join(root, "benchmarks/state-of-eol"), { recursive: true });
  await copyFile(defaultCohort, join(root, defaultCohort));
  await copyFile(evidencePath, join(root, evidencePath));
  const cohort = await readCohort(defaultCohort);
  const cohortDigest = evidenceDigest(await readFile(defaultCohort));
  return { root, cohort, cohortDigest };
}

function syntheticArchive(cohort: Awaited<ReturnType<typeof readCohort>>, cohortDigest: string) {
  const asOf = cohort.retrievedAt.slice(0, 10);
  const startedAt = `${asOf}T12:00:00.000Z`;
  const pins = cohort.repositories.slice(0, 2);
  const rows = pins.map((pin, index) => ({
    rank: index + 1,
    repository: pin.repository,
    commit: pin.commit,
    state: {
      name: pin.repository,
      host: "https://github.com",
      defaultBranch: pin.branch,
      commit: pin.commit,
      status: "scanned",
      reason: null,
      bytesFetched: 10,
    },
    capture: {
      findings: [],
      coverage: {
        ecosystems: ["nodejs"],
        filesRead: index === 0 ? ["web/package.json", "go.mod"] : ["README.md"],
        unsupportedFiles: [],
      },
      scannerDiagnostics: 0,
      noData: {},
      actions: [],
      upgrade: [
        { status: "failed", target: { runtime: "nodejs", version: "22" } },
        { status: "failed", target: { runtime: "python", version: "3.13" } },
      ],
      lineage: null,
    },
  }));
  return {
    schemaVersion: "offing.state-of-eol.evidence.v1",
    scans: [
      {
        plan: {
          schemaVersion: "offing.state-of-eol.scan.v1",
          cohortDigest,
          sourceCommit: "c".repeat(40),
          offing: "0.0.0-fixture",
          data: { version: "0.0.0", digest: null },
          packageLockDigest: "d".repeat(64),
          node: process.version,
          platform: process.platform,
          asOf,
          startedAt,
          start: 1,
          end: 2,
          jobs: 1,
        },
        finishedAt: null,
      },
    ],
    rows,
    retries: [],
    lineage: { files: [], chains: [] },
    rules: [],
  };
}

test("a different archive renders without a prediction supplement and reports an unfinished scan", async (t) => {
  const { root, cohort, cohortDigest } = await studyRoot(t);
  const archivePath = join(root, "fixture.json.gz");
  await writeFile(archivePath, gzipSync(JSON.stringify(syntheticArchive(cohort, cohortDigest))));
  const data = await renderStudyCollections(root, archivePath);

  const report = parse<{
    scanFinished: string | null;
    coverage: { cohort: number };
    gallery: { repository: string }[];
    predictionSupplement: unknown;
  }>(data, "state-of-eol-2027.json");
  assert.equal(report.scanFinished, null);
  assert.equal(report.predictionSupplement, null);
  assert.deepEqual(
    report.gallery.map(({ repository }) => repository),
    [cohort.repositories[0]?.repository],
  );
  const [record] = parse<Record<string, unknown>[]>(data, "state-of-eol-2027-run.json");
  assert.equal(record?.scanFinished, "Unfinished");
  assert.equal(record?.scanner, `[${"c".repeat(40)}](https://github.com/velella-sh/offing/commit/${"c".repeat(40)})`);
  assert.equal(record?.ebb, "0.0.0");
  assert.equal(record?.predictionSummary, "This scan archive has no corresponding prediction supplement.");
  assert.equal(record?.predictionSources, "Model sources are unavailable for this scan archive.");
  assert.deepEqual(parse(data, "state-of-eol-2027-predictions.json"), []);
  const [gallery] = parse<{ forecasts: string }[]>(data, "state-of-eol-2027-gallery.json");
  assert.match(gallery?.forecasts ?? "", /^- \[[^\]]+\]\(https:\/\/velella\.sh\/offing\/forecast\/app\/#github\//);
  const headlines = parse<{ id: string; result: unknown }[]>(data, "state-of-eol-2027-headlines.json");
  assert.equal(headlines.find(({ id }) => id === "leading-item")?.result, "Unavailable");
  assert.equal(headlines.find(({ id }) => id === "days-to-next")?.result, "Unavailable");
  const upgrades = parse<{ denominator: number; packages: number }[]>(data, "state-of-eol-2027-upgrade-coverage.json");
  assert.deepEqual(
    upgrades.map(({ denominator, packages }) => [denominator, packages]),
    [
      [0, 0],
      [0, 0],
    ],
  );
});

test("evaluating a study without scan metadata fails loudly", () => {
  const archive = { scans: [], rows: [], retries: [], lineage: { files: [], chains: [] }, rules: [] };
  assert.throws(() => evaluateStudy(archive as unknown as StudyArchive, 1), /no scan metadata/);
});

type Snapshot = Parameters<typeof summarizeStudyPredictions>[0];

async function supplementFixture(t: TestContext) {
  const { root, cohort, cohortDigest } = await studyRoot(t);
  const archivePath = join(root, "fixture.json.gz");
  await writeFile(archivePath, gzipSync(JSON.stringify(syntheticArchive(cohort, cohortDigest))));
  const archive = await loadStudyArchive(archivePath, cohort, cohortDigest);
  const digest = evidenceDigest(await readFile(archivePath));
  const pin = cohort.repositories[0];
  assert.ok(pin);
  const sha256 = "e".repeat(64);
  const purl = "pkg:generic/golang";
  const base: Snapshot = {
    sourceArchive: { asOf: cohort.retrievedAt.slice(0, 10), sha256: digest },
    model: {
      asOf: "2026-12-04",
      bundleVersion: "2026.12.04",
      runtimePackageVersion: "0.2.1",
      dataSha256: sha256,
      tableSha256: sha256,
      rankingSha256: sha256,
    },
    observations: [
      {
        repository: pin.repository,
        commit: pin.commit,
        path: "go.mod",
        status: "ok",
        sha256,
        pins: [{ purl, version: "1.26.1", line: 3 }],
      },
    ],
    projection: [
      {
        identity: purl,
        asOf: "2026-11-28",
        datedRanges: ["vers:golang/>=1.26.3|<1.27.0"],
        lineVers: "vers:golang/>=1.26.0|<1.27.0",
        estimate: {
          purl: `${purl}@1.26`,
          date: "2027-02-15",
          interval: { earliest: "2027-01-25", latest: "2027-03-07" },
          confidence: "medium",
          method: "policy",
          sources: ["https://go.dev/doc/devel/release", "https://go.dev/doc/devel/release#policy"],
          modelVersion: "1.0.0",
        },
      },
    ],
  };
  const rankingSha256 = evidenceDigest(Buffer.from(JSON.stringify(summarizeStudyPredictions(base).rankings)));
  const snapshot: Snapshot = { ...base, model: { ...base.model, rankingSha256 } };
  const save = (value: Snapshot) => writeFile(join(root, evidencePath), JSON.stringify(value));
  await save(snapshot);
  return { root, archivePath, snapshot, archive, digest, save };
}

test("the prediction supplement only applies to its own archive and rejects inconsistent evidence", async (t) => {
  const { root, snapshot, archive, digest, save } = await supplementFixture(t);
  const supplement = await loadStudyPredictionSupplement(root, archive, digest);
  assert.ok(supplement);
  assert.equal(supplement.files, 1);
  assert.equal(supplement.repositoriesWithFiles, 1);
  assert.equal(supplement.repositoriesWithPins, 1);
  assert.deepEqual(
    supplement.rankings.map(({ purl, repositories }) => [purl, repositories]),
    [["pkg:generic/golang@1.26", 1]],
  );

  assert.equal(await loadStudyPredictionSupplement(root, archive, "0".repeat(64)), undefined);

  await save({ ...snapshot, model: { ...snapshot.model, asOf: snapshot.sourceArchive.asOf } });
  await assert.rejects(loadStudyPredictionSupplement(root, archive, digest), /dates do not match/);

  await save({ ...snapshot, sourceArchive: { ...snapshot.sourceArchive, asOf: "2026-11-26" } });
  await assert.rejects(loadStudyPredictionSupplement(root, archive, digest), /dates do not match/);

  const [first] = snapshot.observations;
  assert.ok(first);
  await save({ ...snapshot, observations: [] });
  await assert.rejects(loadStudyPredictionSupplement(root, archive, digest), /omits 1 recorded inputs/);

  await save({ ...snapshot, observations: [first, first] });
  await assert.rejects(loadStudyPredictionSupplement(root, archive, digest), /Unexpected or repeated prediction file/);

  await save({ ...snapshot, observations: [{ ...first, path: "README.md" }] });
  await assert.rejects(loadStudyPredictionSupplement(root, archive, digest), /Unexpected or repeated prediction file/);

  await save({ ...snapshot, model: { ...snapshot.model, rankingSha256: "0".repeat(64) } });
  await assert.rejects(loadStudyPredictionSupplement(root, archive, digest), /no longer matches the recorded result/);
});

test("a matching supplement adds prediction rows, sources and a summary to the collections", async (t) => {
  const { root, archivePath } = await supplementFixture(t);
  const data = await renderStudyCollections(root, archivePath);
  assert.deepEqual(parse(data, "state-of-eol-2027-predictions.json"), [
    {
      id: "pkg:generic/golang@1.26",
      line: "Go 1.26",
      repositories: 1,
      date: "2027-02-15",
      interval: "2027-01-25 to 2027-03-07",
      confidence: "medium",
      method: "policy",
      modelVersion: "1.0.0",
    },
  ]);
  const [record] = parse<Record<string, string>[]>(data, "state-of-eol-2027-run.json");
  assert.equal(
    record?.predictionSources,
    "- Go 1.26 · [Source 1](https://go.dev/doc/devel/release) · [Source 2](https://go.dev/doc/devel/release#policy)",
  );
  assert.match(
    record?.predictionSummary ?? "",
    /^The 2026-12-04 supplement reread 1 Go, Ruby and Rust pin files at the study's exact commits\. 1 of the 1 repositories with recorded inputs contained an explicit version\. The other 999 cohort repositories/,
  );
});

test("the report command writes every collection for the chosen archive", async (t) => {
  const { root, cohort, cohortDigest } = await studyRoot(t);
  const archivePath = join(root, "fixture.json.gz");
  await writeFile(archivePath, gzipSync(JSON.stringify(syntheticArchive(cohort, cohortDigest))));
  const out = join(root, "data");
  const { stdout } = await run(process.execPath, [reportScript, "--archive", archivePath, "--out", out]);
  assert.equal(stdout, `acc-state-of-eol: produced 9 collections from ${archivePath}.\n`);
  const files = (await readdir(out)).sort();
  assert.equal(files.length, 9);
  const [record] = JSON.parse(await readFile(join(out, "state-of-eol-2027-run.json"), "utf8")) as { id: string }[];
  assert.equal(record?.id, "state-of-eol-2027");
});

test("the report command reports a missing archive as an error", async (t) => {
  const directory = await scratch(t);
  const archive = join(directory, "missing.json.gz");
  await assert.rejects(
    run(process.execPath, [reportScript, "--archive", archive, "--out", join(directory, "out")]),
    (error: { code?: number; stderr?: string }) => error.code === 1 && /ENOENT/.test(error.stderr ?? ""),
  );
});
