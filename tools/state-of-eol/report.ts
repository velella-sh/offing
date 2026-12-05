import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";
import { evidenceDigest, freezeStudyArchive, loadStudyArchive, type StudyArchive } from "./archive.js";
import { readCohort } from "./cohort.js";
import { imageBreakdown } from "./lineage.js";
import {
  actionBreakdown,
  attachRuleCatalog,
  coverageCounts,
  ecosystemBreakdown,
  headlines,
  measuredRows,
  upgradeBreakdown,
} from "./metrics.js";
import { loadStudyPredictionSupplement } from "./predictions.js";
import { defaultCohort } from "./scan.js";

export const defaultArchive = "benchmarks/state-of-eol/2027-raw.json.gz";
const dataDirectory = "docs/_data";
const reportId = "state-of-eol-2027";
const stringify = (value: unknown) => `${JSON.stringify(value, null, 2)}\n`;
const divide = (value: number, denominator: number) =>
  denominator === 0 ? "Unavailable" : `${value}/${denominator} (${((100 * value) / denominator).toFixed(1)}%)`;

function galleryProjects(rows: StudyArchive["rows"]) {
  const paths = /(?:^|\/)(?:package(?:-lock)?\.json|npm-shrinkwrap\.json|requirements\.txt|pyproject\.toml)$/u;
  return rows
    .filter(({ capture }) => capture?.coverage?.filesRead.some((path) => paths.test(path)))
    .slice(0, 50)
    .map(({ repository, commit }) => {
      const url = new URL("https://velella.sh/offing/forecast-web/app/");
      url.hash = `github/${repository}@${encodeURIComponent(commit)}`;
      return { repository, commit, forecast: `[${repository}](${url.href})` };
    });
}

export function evaluateStudy(archive: StudyArchive, cohort: number) {
  const plan = archive.scans[0]?.plan;
  if (!plan) throw new Error("The study has no scan metadata.");
  const rows = attachRuleCatalog(measuredRows(archive.rows), archive.rules);
  const retried = new Set(archive.retries.map(({ rank }) => rank)).size;
  return {
    schemaVersion: "offing.state-of-eol.report.v1",
    asOf: plan.asOf,
    scanStarted: plan.startedAt,
    scanFinished: archive.scans.reduce<string | null>(
      (latest, { finishedAt }) => (finishedAt && (latest === null || finishedAt > latest) ? finishedAt : latest),
      null,
    ),
    provenance: archive.scans,
    retries: {
      repositories: retried,
      attempts: archive.retries.length - retried,
      recovered: archive.retries.filter(({ status }) => status === "scanned").length,
    },
    gallery: galleryProjects(archive.rows),
    coverage: coverageCounts(archive, cohort),
    headlines: headlines(rows, cohort, plan.asOf),
    ecosystems: ecosystemBreakdown(rows, cohort),
    actions: actionBreakdown(rows, cohort),
    upgrades: upgradeBreakdown(rows, cohort),
    lineage: imageBreakdown(
      archive.lineage,
      cohort - rows.filter(({ capture }) => capture.lineage !== null).length,
      plan.asOf,
    ),
    predictions: { status: "unavailable", denominator: cohort, noData: null, unknown: cohort },
  };
}

type Report = ReturnType<typeof evaluateStudy>;
type Supplement = Awaited<ReturnType<typeof loadStudyPredictionSupplement>>;

function headlineRows(report: Report) {
  const { ended, median, common } = report.headlines;
  const { cohort } = report.coverage;
  return [
    {
      id: "ended-runtime",
      label: "Repositories with an ended runtime",
      result: divide(ended.count, ended.denominator),
      denominator: ended.denominator,
      noData: divide(ended.noData, cohort),
      unknown: divide(ended.unknown, cohort),
      scannedWithoutEvent: "—",
    },
    {
      id: "days-to-next",
      label: "Median days to the next dated support event",
      result: median.days ?? "Unavailable",
      denominator: median.denominator,
      noData: divide(median.noData, cohort),
      unknown: divide(median.unknown, cohort),
      scannedWithoutEvent: divide(median.scannedWithoutEvent, cohort),
    },
    {
      id: "leading-item",
      label: "Most common upcoming rule",
      result: common.rule ? `${common.rule} (${common.count} repositories)` : "Unavailable",
      denominator: common.denominator,
      noData: divide(common.noData, cohort),
      unknown: divide(common.unknown, cohort),
      scannedWithoutEvent: divide(common.scannedWithoutEvent, cohort),
    },
    {
      id: "predictions",
      label: "Predicted end-of-life lines",
      result: "Unavailable",
      denominator: cohort,
      noData: "Unmeasured",
      unknown: divide(report.predictions.unknown, cohort),
      scannedWithoutEvent: "—",
    },
  ];
}

function predictionSummary(supplement: Supplement, cohort: number): string {
  if (!supplement) return "This scan archive has no corresponding prediction supplement.";
  const { model, files, repositoriesWithFiles, repositoriesWithPins } = supplement;
  const unmeasured = cohort - repositoriesWithFiles;
  const release = `https://github.com/velella-sh/ebb/releases/tag/data-v${model.bundleVersion}`;
  return `The ${model.asOf} supplement reread ${files} Go, Ruby and Rust pin files at the study's exact commits. ${repositoriesWithPins} of the ${repositoriesWithFiles} repositories with recorded inputs contained an explicit version. The other ${unmeasured} cohort repositories had no applicable path recorded by the scan. [Signed Ebb bundle ${model.bundleVersion}](${release}) · [Normalized pin evidence](https://github.com/velella-sh/offing/blob/main/benchmarks/state-of-eol/2027-prediction-evidence.json)`;
}

function predictionLine(purl: string): string {
  return purl.replace(/^pkg:generic\/(golang|ruby|rust)@/u, (_, name: string) => {
    if (name === "golang") return "Go ";
    return `${name.charAt(0).toUpperCase()}${name.slice(1)} `;
  });
}

function predictionSources(supplement: Supplement): string {
  return (
    supplement?.rankings
      .map(
        ({ purl, sources }) =>
          `- ${predictionLine(purl)} · ${sources.map((url, index) => `[Source ${index + 1}](${url})`).join(" · ")}`,
      )
      .join("\n") ?? "Model sources are unavailable for this scan archive."
  );
}

function predictionRows(supplement: Supplement) {
  return (supplement?.rankings ?? []).map(
    ({ purl, interval, confidence, date, method, modelVersion, repositories }) => ({
      id: purl,
      line: predictionLine(purl),
      repositories,
      date,
      interval: `${interval.earliest} to ${interval.latest}`,
      confidence,
      method,
      modelVersion,
    }),
  );
}

function documentationRecord(report: Report, rawDigest: string, supplement: Supplement) {
  const plan = report.provenance[0]?.plan;
  return [
    {
      id: reportId,
      asOf: report.asOf,
      until: report.headlines.until,
      scanStarted: report.scanStarted,
      scanFinished: report.scanFinished ?? "Unfinished",
      scanner: plan
        ? `[${plan.sourceCommit}](https://github.com/velella-sh/offing/commit/${plan.sourceCommit})`
        : "Unavailable",
      ebb: plan?.data.version ?? "Unavailable",
      rawDigest,
      ...report.coverage,
      retried: report.retries.repositories,
      retryAttempts: report.retries.attempts,
      recovered: report.retries.recovered,
      lineage: divide(report.lineage.lineageOnly, report.lineage.denominator),
      lineageNoData: divide(report.lineage.noData, report.lineage.denominator),
      lineageUnknown: divide(report.lineage.unknown, report.lineage.denominator),
      lineageUnavailable: report.lineage.unavailableRepositories,
      predictionSummary: predictionSummary(supplement, report.coverage.cohort),
      predictionSources: predictionSources(supplement),
    },
  ];
}

function collectionSources(report: Report, rawDigest: string, supplement: Supplement) {
  const { cohort } = report.coverage;
  const ecosystems = report.ecosystems.map(({ unknown, noData, ...row }) => ({
    ...row,
    noData: divide(noData, row.denominator),
    unknown: divide(unknown, cohort),
  }));
  const actions = report.actions.map(({ id, unknown, noData, ...row }, index) => ({
    ...row,
    id: `runtime-${index + 1}`,
    runtime: id,
    noData: divide(noData, row.denominator),
    unknown: divide(unknown, cohort),
  }));
  const blockers = report.upgrades.flatMap(({ id, denominator, noData, unknown, packages }, targetIndex) =>
    packages.slice(0, 25).map(([packageName, affected], packageIndex) => ({
      id: `target-${targetIndex + 1}-package-${packageIndex + 1}`,
      target: id,
      packageName,
      affected,
      denominator,
      noData: divide(noData, cohort),
      unknown: divide(unknown, cohort),
    })),
  );
  return {
    [`${reportId}.json`]: stringify({ ...report, rawDigest, predictionSupplement: supplement ?? null }),
    [`${reportId}-run.json`]: stringify(documentationRecord(report, rawDigest, supplement)),
    [`${reportId}-gallery.json`]: stringify([
      { id: reportId, forecasts: report.gallery.map(({ forecast }) => `- ${forecast}`).join("\n") },
    ]),
    [`${reportId}-headlines.json`]: stringify(headlineRows(report)),
    [`${reportId}-predictions.json`]: stringify(predictionRows(supplement)),
    [`${reportId}-ecosystems.json`]: stringify(ecosystems),
    [`${reportId}-actions.json`]: stringify(actions),
    [`${reportId}-blockers.json`]: stringify(blockers),
    [`${reportId}-upgrade-coverage.json`]: stringify(
      report.upgrades.map(({ id, packages, ...target }, index) => ({
        ...target,
        id: `target-${index + 1}`,
        target: id,
        packages: packages.length,
        noData: divide(target.noData, cohort),
        unknown: divide(target.unknown, cohort),
      })),
    ),
  };
}

export async function renderStudyCollections(root: string, archivePath = resolve(root, defaultArchive)) {
  const cohortPath = resolve(root, defaultCohort);
  const cohort = await readCohort(cohortPath);
  const archive = await loadStudyArchive(archivePath, cohort, evidenceDigest(await readFile(cohortPath)));
  const report = evaluateStudy(archive, cohort.repositories.length);
  const rawDigest = evidenceDigest(await readFile(archivePath));
  const supplement = await loadStudyPredictionSupplement(root, archive, rawDigest);
  return collectionSources(report, rawDigest, supplement);
}

async function main(args: string[]): Promise<void> {
  const { values } = parseArgs({
    args,
    options: {
      archive: { type: "string", default: defaultArchive },
      scan: { type: "string", multiple: true },
      out: { type: "string", default: dataDirectory },
    },
  });
  if (values.scan) {
    const cohort = await readCohort(defaultCohort);
    await freezeStudyArchive(values.scan, values.archive, cohort, evidenceDigest(await readFile(defaultCohort)));
  }
  const sources = await renderStudyCollections(".", resolve(values.archive));
  await mkdir(values.out, { recursive: true });
  await Promise.all(Object.entries(sources).map(([file, contents]) => writeFile(join(values.out, file), contents)));
  process.stdout.write(
    `acc-state-of-eol: produced ${Object.keys(sources).length} collections from ${values.archive}.\n`,
  );
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  await main(process.argv.slice(2)).catch((error: unknown) => {
    process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
    process.exitCode = 1;
  });
}
