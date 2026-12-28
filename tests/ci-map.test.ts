import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import type { Finding, ScanResult } from "../src/domain.js";
import { withJobDeadlines } from "../src/job-deadlines.js";
import { renderHtml } from "../src/reporters/html.js";
import { renderText } from "../src/reporters/text.js";

const WORKFLOW = `env:
  OLD: "16"
jobs:
  fine:
    runs-on: ubuntu-latest
    steps: []
  later:
    strategy:
      matrix:
        node: [20]
    steps: []
  old:
    steps:
      - with:
          node-version: \${{ env.OLD }}
  <script>:
    runs-on: x
`;

function finding(line: number, deadline: string, title: string, summary = title): Finding {
  return {
    id: title,
    ruleId: title,
    detector: "github-actions",
    title,
    summary,
    severity: "high",
    confidence: "exact",
    location: { path: ".github/workflows/ci.yml", line },
    deadline,
    sources: [{ title: "source", url: "https://example.com/eol", accessedAt: "2026-12-01" }],
  } as Finding;
}

async function scan(extra: Partial<ScanResult> = {}): Promise<ScanResult> {
  const root = await mkdtemp(join(tmpdir(), "offing-ci-map-"));
  try {
    await mkdir(join(root, ".github", "workflows"), { recursive: true });
    await writeFile(join(root, ".github", "workflows", "ci.yml"), WORKFLOW);
    return await withJobDeadlines({
      schemaVersion: "offing.scan.v1",
      root,
      scannedAt: "2026-12-28T00:00:00.000Z",
      findings: [
        finding(2, "2024-04-30", "Node 16"),
        finding(10, "2028-04-30", "Later"),
        finding(10, "2027-06-01", "Sooner", "uses node (matrix: node=20)."),
      ],
      diagnostics: [],
      ...extra,
    });
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

test("each job gets its earliest cause; broken, dated and undated are separate", async () => {
  const { jobs = [] } = await scan();
  assert.deepEqual(
    jobs.map(({ job, state, date, reason }) => [job, state, date, reason]),
    [
      ["old", "broken", "2024-04-30", "Node 16"],
      ["later", "dated", "2027-06-01", "Sooner"],
      ["fine", "undated", undefined, "No finding with an end date."],
      ["<script>", "undated", undefined, "No finding with an end date."],
    ],
  );
  assert.equal(jobs[1]?.cause?.matrix, "node=20");
});

test("a filtered scan has no job list", async () => {
  assert.equal((await scan({ selection: { only: ["npm"] } })).jobs, undefined);
});

test("text and HTML say the state in words, and HTML escapes job ids", async () => {
  const result = await scan();
  const text = renderText(result);
  assert.match(text, /Broken \(1\)\n {2}X 2024-04-30 {2}\|X-+\| {2}\S+ci\.yml > old/);
  assert.match(text, /Dated \(1\)/);
  assert.match(text, /Undated \(2\)/);
  assert.match(text, /Source: https:\/\/example\.com\/eol/);
  const html = renderHtml(result);
  assert.match(html, /<td>X Broken<\/td><td>2024-04-30<\/td>/);
  assert.match(html, /&lt;script&gt;/);
  assert.doesNotMatch(html.split('<script type="application/json"')[0] ?? "", /<script>/i);
});

test("a large map keeps one aligned row per job", async () => {
  const result = await scan();
  const jobs = Array.from({ length: 200 }, (_, index) => ({
    path: ".github/workflows/ci.yml",
    job: `job-${index}`,
    line: index + 1,
    state: "dated" as const,
    date: "2027-06-01",
    reason: "Sooner",
  }));
  const rows = renderText({ ...result, jobs })
    .split("\n")
    .filter((line) => line.startsWith("  ! "));
  assert.equal(rows.length, 200);
  assert.equal(new Set(rows.map((row) => row.indexOf("|"))).size, 1);
});
