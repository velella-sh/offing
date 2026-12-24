#!/usr/bin/env node
// Checks an offing.merge-confidence.v1 document. No dependencies, so it runs outside the Offing repository.
//   node check.mjs <pull-request-body.md | offing-merge-confidence.json> [--fetch]
import assert from "node:assert/strict";
import { realpathSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";

const SCHEMA = "offing.merge-confidence.v1";
const MINIMUM = 5;
const day = (value) => Date.parse(`${value}T00:00:00Z`);
const https = (value) => assert.match(String(value), /^https:\/\//, "a source must be an https URL");

/** The document in a pull request body or an artifact file. */
export function readDocument(text) {
  if (text.trimStart().startsWith("{")) return JSON.parse(text);
  const block = text.split("<!-- offing-merge-confidence:v1 -->")[1]?.split("```json\n")[1]?.split("\n```")[0];
  assert.ok(block, "no inline merge confidence document; use the workflow artifact");
  return JSON.parse(block);
}

function checkVersion(entry, asOf) {
  https(entry.record);
  assert.match(entry.purl, /^pkg:(npm|pypi)\//);
  if (entry.status === "unknown") {
    return assert.ok(!("ageDays" in entry) && !("usage" in entry), "an unknown version carries no number");
  }
  assert.equal(entry.status, "known");
  https(entry.source.url);
  const age = Math.round((day(asOf) - day(entry.releasedAt)) / 86_400_000);
  assert.equal(entry.ageDays, age < 0 ? null : age, `${entry.purl}: ageDays`);
  if (entry.usage) https(entry.usage.source.url);
}

function checkMigration(entry) {
  assert.ok(Number.isInteger(entry.passed) && entry.passed >= 0 && entry.passed <= entry.total, `${entry.rule}: passed`);
  assert.equal(entry.total, entry.receipts.length, `${entry.rule}: one receipt per counted result`);
  entry.receipts.forEach(https);
  assert.equal(entry.minimum, MINIMUM);
  const measured = entry.total >= MINIMUM;
  assert.equal(entry.status, measured ? "measured" : "not-enough-data", `${entry.rule}: status`);
  assert.equal(entry.rate, measured ? entry.passed / entry.total : null, `${entry.rule}: rate`);
}

export function checkDocument(document) {
  assert.equal(document.schemaVersion, SCHEMA);
  assert.match(document.asOf, /^\d{4}-\d{2}-\d{2}$/);
  https(document.receiptIndex);
  for (const entry of document.versions) checkVersion(entry, document.asOf);
  for (const entry of document.migrations) checkMigration(entry);
}

/** Recounts each migration from the receipts it links. */
export async function checkReceipts(document, get = fetch) {
  for (const { rule, passed, receipts } of document.migrations) {
    let counted = 0;
    for (const url of receipts) {
      const response = await get(url);
      assert.ok(response.ok, `${url} is not readable`);
      const result = await response.json();
      assert.equal(result.schemaVersion, "offing.verify-result.v1", url);
      assert.ok([...result.resolved, ...result.remaining].some((finding) => finding.rule === rule), `${url}: ${rule}`);
      if (!result.remaining.some((finding) => finding.rule === rule) && result.introduced.length === 0) counted += 1;
    }
    assert.equal(counted, passed, `${rule}: passed receipts`);
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(realpathSync(process.argv[1])).href) {
  const [file, flag] = process.argv.slice(2);
  assert.ok(file, "usage: node check.mjs <file> [--fetch]");
  const document = readDocument(await readFile(file, "utf8"));
  checkDocument(document);
  if (flag === "--fetch") await checkReceipts(document);
  console.log(`${SCHEMA}: ${document.versions.length} version(s), ${document.migrations.length} migration(s) passed`);
}
