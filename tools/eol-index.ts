import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

import { dataInfoFrom } from "@velella/ebb/data-status";
import { z } from "zod";
import { PUBLIC_VALIDATION_SCHEMA_VERSION } from "../benchmarks/corpus-result.js";
import { renderBadgeSvg } from "../src/badge.js";
import { severityValues } from "../src/domain.js";
import { configureActiveData, getActiveData } from "../src/ebb-data.js";

const runPinSchema = z.object({
  scannedAt: z.string(),
  offingCommit: z.string(),
  ebbVersion: z.string(),
  stale: z.boolean(),
  runId: z.string(),
  attempt: z.string(),
});
type RunPin = z.infer<typeof runPinSchema>;

const corpusReportSchema = z.object({
  schemaVersion: z.string(),
  mode: z.string(),
  fullRun: z.boolean(),
  shard: z.unknown().optional(),
  filter: z.unknown().optional(),
  summary: z.object({ repositoryCount: z.number(), findingCount: z.number(), scanErrors: z.number() }),
  repositories: z.array(
    z.object({
      repository: z.string(),
      commit: z.string(),
      error: z.string().optional(),
      findings: z.array(z.object({ severity: z.enum(severityValues).optional() })),
    }),
  ),
});

const route = "/offing/eol-index/";
const sha = /^[a-f0-9]{40}$/;
const repoName = /^[a-z0-9-]+\/(?!\.{1,2}$)[a-z0-9_.-]+$/i;
const json = (value: unknown) => `${JSON.stringify(value, null, 2)}\n`;

export function buildIndex(bytes: string, pin: RunPin) {
  if (
    !sha.test(pin.offingCommit) ||
    !/^\d+\.\d+\.\d+(?:-[a-z0-9.-]+)?$/i.test(pin.ebbVersion) ||
    !/^\d+$/.test(pin.runId) ||
    !/^\d+$/.test(pin.attempt) ||
    new Date(pin.scannedAt).toISOString() !== pin.scannedAt ||
    typeof pin.stale !== "boolean"
  )
    throw new Error("Invalid EOL index run pin.");
  const report = corpusReportSchema.parse(JSON.parse(bytes));
  if (
    report.schemaVersion !== PUBLIC_VALIDATION_SCHEMA_VERSION ||
    report.mode !== "verify" ||
    !report.fullRun ||
    report.shard !== undefined ||
    report.filter !== undefined ||
    report.summary.scanErrors !== 0
  ) {
    throw new Error("The EOL index requires a complete, successful corpus verification.");
  }
  const seen = new Set<string>();
  const repositories = report.repositories.map((row) => {
    const id = row.repository.toLowerCase();
    if (!repoName.test(row.repository) || !sha.test(row.commit) || row.error !== undefined || seen.has(id)) {
      throw new Error(`Invalid or duplicate corpus repository: ${row.repository}`);
    }
    seen.add(id);
    const findings = row.findings.map(({ severity }) => {
      if (severity === undefined) throw new Error(`Missing severity for ${id}`);
      return { severity };
    });
    return { repository: row.repository, id, commit: row.commit, findings };
  });
  repositories.sort((left, right) => left.id.localeCompare(right.id, "en"));
  const findingCount = repositories.reduce((sum, row) => sum + row.findings.length, 0);
  if (
    repositories.length === 0 ||
    repositories.length !== report.summary.repositoryCount ||
    findingCount !== report.summary.findingCount
  ) {
    throw new Error("Corpus counts do not match the report summary.");
  }
  const index = {
    scannedAt: pin.scannedAt,
    offingCommit: pin.offingCommit,
    ebbVersion: pin.ebbVersion,
    stale: pin.stale,
    runId: pin.runId,
    attempt: pin.attempt,
    evidence: `https://github.com/velella-sh/offing/actions/runs/${pin.runId}/attempts/${pin.attempt}`,
    reportSha256: createHash("sha256").update(bytes).digest("hex"),
    repositoryCount: repositories.length,
    findingCount,
    repositories: repositories.map(({ id, repository, commit, findings }) => ({
      repository,
      commit,
      findingCount: findings.length,
      page: `${route}repositories/${id}/`,
      badge: `${route}repositories/${id}/badge.svg`,
    })),
  };
  return { index, repositories };
}

function metadata(index: ReturnType<typeof buildIndex>["index"]) {
  return [
    `- Scan date (UTC): ${index.scannedAt.slice(0, 10)}`,
    `- Ebb data: [${index.ebbVersion}](https://github.com/velella-sh/ebb/releases/tag/v${index.ebbVersion})`,
    `- [Pinned Offing commit and corpus](https://github.com/velella-sh/offing/tree/${index.offingCommit}/benchmarks/public-repositories)`,
    `- [Corpus CI run and artifacts](${index.evidence})`,
  ].join("\n");
}

async function writeRepository(
  root: string,
  index: ReturnType<typeof buildIndex>["index"],
  row: ReturnType<typeof buildIndex>["repositories"][number],
) {
  const dir = join(root, "eol-index/repositories", row.id);
  const page = `${route}repositories/${row.id}/`;
  await mkdir(dir, { recursive: true });
  await writeFile(
    join(dir, "index.md"),
    [
      "---",
      `title: "${row.repository} — End-of-life index"`,
      "layout: doc",
      `permalink: ${page.slice("/offing".length)}`,
      "---",
      "",
      `# ${row.repository}`,
      "",
      `![Offing status for ${row.repository}](${page}badge.svg)`,
      "",
      `Reported lifecycle findings: **${row.findings.length}**`,
      "",
      metadata(index),
      `- [Repository commit](https://github.com/${row.repository}/commit/${row.commit})`,
      "",
      `[Back to the end-of-life index](${route})`,
      "",
    ].join("\n"),
  );
  await writeFile(
    join(dir, "badge.svg"),
    `${renderBadgeSvg({ findings: row.findings, data: { stale: index.stale } })}\n`,
  );
}

export async function writeIndex(root: string, bytes: string, pin: RunPin) {
  const { index, repositories } = buildIndex(bytes, pin);
  await mkdir(join(root, "_data"), { recursive: true });
  await mkdir(join(root, "eol-index"), { recursive: true });
  await writeFile(join(root, "eol-index/snapshot.json"), json(index));
  await writeFile(
    join(root, "_data/eol-index.html"),
    [
      `<p>Scanned <strong>${index.repositoryCount}</strong> pinned repositories. Reported lifecycle findings: <strong>${index.findingCount}</strong>.</p>`,
      `<p>Scan date (UTC): ${index.scannedAt.slice(0, 10)}. <a href="${index.evidence}">Corpus CI run and artifacts</a> · <a href="${route}snapshot.json">Download the snapshot</a>.</p>`,
      '<h2 id="repositories">Repositories</h2>',
      '<table><caption>Pinned public repositories</caption><thead><tr><th scope="col">Repository</th><th scope="col">Findings</th></tr></thead><tbody>',
      ...index.repositories.map(
        (row) =>
          `<tr><th scope="row"><a href="${row.page}">${row.repository}</a></th><td>${row.findingCount}</td></tr>`,
      ),
      "</tbody></table>",
      "",
    ].join("\n"),
  );
  for (const row of repositories) await writeRepository(root, index, row);
}

async function main([command, reportPath, pinPath, root]: string[]) {
  if (!reportPath || !pinPath) throw new Error("Usage: eol-index <record|build> <corpus-report> <run-pin> [docs-root]");
  const bytes = await readFile(reportPath, "utf8");
  if (command === "record") {
    const { OFFING_CORPUS_SCANNED_AT, GITHUB_SHA, GITHUB_RUN_ID, GITHUB_RUN_ATTEMPT } = process.env;
    if (!OFFING_CORPUS_SCANNED_AT || !GITHUB_SHA || !GITHUB_RUN_ID || !GITHUB_RUN_ATTEMPT)
      throw new Error("Missing corpus CI run metadata.");
    const date = new Date(OFFING_CORPUS_SCANNED_AT);
    configureActiveData({ pinnedVersion: "bundled" });
    const data = dataInfoFrom(await getActiveData(), date);
    const pin = {
      scannedAt: date.toISOString(),
      offingCommit: GITHUB_SHA,
      ebbVersion: data.version,
      stale: data.stale,
      runId: GITHUB_RUN_ID,
      attempt: GITHUB_RUN_ATTEMPT,
    };
    const { index } = buildIndex(bytes, pin);
    await writeFile(pinPath, json(pin));
    console.log(
      `EOL index: ${index.repositoryCount} repositories, ${index.findingCount} findings, Ebb ${pin.ebbVersion}, report SHA-256 ${index.reportSha256}`,
    );
  } else if (command === "build" && root) {
    await writeIndex(root, bytes, runPinSchema.parse(JSON.parse(await readFile(pinPath, "utf8"))));
  } else {
    throw new Error("Expected record or build (with a docs-root).");
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main(process.argv.slice(2));
