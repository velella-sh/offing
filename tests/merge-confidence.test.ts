import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

import { Ajv2020 } from "ajv/dist/2020.js";

import {
  buildMergeConfidence,
  renderMergeConfidence,
  targetVersions,
  type MergeConfidence,
} from "../src/merge-confidence.js";
import type { PublicReceipt } from "../src/public-receipts.js";
import type { Receipt, ReceiptFinding } from "../src/receipt.js";

const checker = "docs/spec/merge-confidence/conformance/check.mjs";
const finding: ReceiptFinding = { id: "a", rule: "npm.package.x", title: "x", severity: "low", path: "package.json" };
const receipt = { resolved: [finding] } as Partial<Receipt> as Receipt;

function published(index: number, passed: boolean): PublicReceipt {
  const commit = (n: number) => n.toString(16).padStart(40, "0");
  const resolved = passed ? [finding] : [];
  const remaining = passed ? [] : [finding];
  return {
    url: `https://example.com/receipt-${index}.json`,
    result: {
      schemaVersion: "offing.verify-result.v1",
      before: { commit: commit(index), offingVersion: null, ebbDataVersion: null },
      after: { commit: commit(index + 100), offingVersion: null, ebbDataVersion: null },
      counts: { resolved: resolved.length, remaining: remaining.length, introduced: 0 },
      resolved,
      remaining,
      introduced: [],
      verdict: passed ? "passed" : "failed",
      commands: [],
    },
  };
}

const build = (receipts: PublicReceipt[]) =>
  buildMergeConfidence({
    asOf: "2026-12-20",
    targets: [
      { type: "npm", name: "is-number", version: "7.0.0" },
      { type: "npm", name: "@scope/absent", version: "1.0.0" },
    ],
    receipt,
    receipts,
  });

test("a rate needs five distinct, countable public receipts", () => {
  const four = [1, 2, 3, 4].map((index) => published(index, true));
  const ignored = [published(1, true), { ...published(9, true), url: "http://example.com/plain.json" }];
  assert.deepEqual(build([...four, ...ignored]).migrations[0], {
    rule: "npm.package.x",
    passed: 4,
    total: 4,
    minimum: 5,
    status: "not-enough-data",
    rate: null,
    receipts: four.map(({ url }) => url),
  });
  const five = build([...four, published(5, false)]).migrations[0];
  assert.equal(five?.rate, 0.8);
  assert.match(renderMergeConfidence(build(four)), /not enough data: 4 of 4 \[public receipts\]\(https:/);
});

test("versions carry Ebb's age and downloads with sources, or say there is no data", () => {
  const [known, unknown] = build([]).versions;
  assert.equal(known?.status, "known");
  assert.equal(unknown?.status, "unknown");
  assert.equal(unknown?.purl, "pkg:npm/%40scope/absent");
  const body = renderMergeConfidence(build([]));
  assert.match(body, /\[\d+ days\]\(https:\/\/registry\.npmjs\.org\/is-number\), released 2018-07-04/);
  // The count must stay reproducible: its link names the measured period, not npm's moving "last-week".
  assert.match(
    body,
    /downloads\]\(https:\/\/api\.npmjs\.org\/downloads\/point\/(\d{4}-\d\d-\d\d):(\d{4}-\d\d-\d\d)\/is-number\), package, \1 to \2/,
  );
  assert.match(body, /\| not enough data \| not enough data \| \[Ebb table\]\(https:\/\/unpkg\.com\//);
});

test("the checker runs on its own, on a body or an artifact, and rejects a wrong number", async () => {
  const document = build([1, 2, 3, 4, 5].map((index) => published(index, index !== 5)));
  const schema = JSON.parse(await readFile("schemas/merge-confidence.v1.schema.json", "utf8"));
  const validate = new Ajv2020({ validateFormats: false, allowUnionTypes: true }).compile(schema);
  assert.ok(validate(document), JSON.stringify(validate.errors));
  const directory = await mkdtemp(join(tmpdir(), "offing-confidence-"));
  try {
    const script = join(directory, "check.mjs");
    await writeFile(script, await readFile(checker));
    const run = async (content: string) => {
      const file = join(directory, "input");
      await writeFile(file, content);
      return execFileSync(process.execPath, [script, file], { encoding: "utf8", stdio: "pipe" });
    };
    assert.match(await run(renderMergeConfidence(document)), /1 migration\(s\) passed/);
    const wrong: MergeConfidence = structuredClone(document);
    assert.ok(wrong.migrations[0]);
    wrong.migrations[0].rate = 1;
    await assert.rejects(run(JSON.stringify(wrong)), /rate/);
    const { checkReceipts } = (await import(pathToFileURL(resolve(checker)).href)) as {
      checkReceipts(value: MergeConfidence, get: (url: string) => Promise<Response>): Promise<void>;
    };
    const receipts = new Map([1, 2, 3, 4, 5].map((i) => [published(i, i !== 5).url, published(i, i !== 5).result]));
    await checkReceipts(document, async (url) => Response.json(receipts.get(url)));
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});

test("target versions come only from newly declared dependencies", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-targets-"));
  try {
    await writeFile(join(root, "package.json"), JSON.stringify({ dependencies: { "new-name": "^2.1.0" } }));
    const manifest = [
      "--- a/package.json",
      "+++ b/package.json",
      "@@ -1,3 +1,3 @@",
      '-    "old-name": "^1.0.0"',
      '+    "new-name": "^2.1.0"',
      '+    "node": ">=22"',
      "",
    ].join("\n");
    const requirements = "--- a/requirements.txt\n+++ b/requirements.txt\n@@ -1 +1 @@\n-old==1\n+Py_Name==3.2\n";
    const patches = [
      { path: "package.json", diff: manifest },
      { path: "requirements.txt", diff: requirements },
      { path: "Dockerfile", diff: "+FROM node:22\n" },
    ];
    assert.deepEqual(await targetVersions(root, patches), [
      { type: "npm", name: "new-name", version: "2.1.0" },
      { type: "pypi", name: "Py_Name", version: "3.2" },
    ]);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
