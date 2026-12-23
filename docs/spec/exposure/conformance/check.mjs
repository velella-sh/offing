#!/usr/bin/env node

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const vectors = JSON.parse(await readFile(new URL("fixtures.json", import.meta.url), "utf8"));
const STATES = ["exploitable", "in_triage", "not_affected"];
const SEVERITIES = ["info", "low", "medium", "high", "critical"];

function referenceState({ usages, pulledIn = false }) {
  if (usages === undefined) return "in_triage";
  if (usages > 0) return "exploitable";
  return pulledIn ? "in_triage" : "not_affected";
}

function referenceOrder(findings) {
  return [...findings]
    .sort(
      (a, b) =>
        STATES.indexOf(referenceState(a)) - STATES.indexOf(referenceState(b)) ||
        (a.deadline ?? "9999").localeCompare(b.deadline ?? "9999") ||
        SEVERITIES.indexOf(b.severity) - SEVERITIES.indexOf(a.severity),
    )
    .map(({ id }) => id);
}

function checkDocument(document) {
  assert.equal(document.bomFormat, "CycloneDX");
  assert.equal(document.specVersion, "1.5");
  let previous = 0;
  for (const { id, analysis, properties } of document.vulnerabilities) {
    const rank = STATES.indexOf(analysis.state);
    assert.ok(rank >= previous, `${id}: statements are not in state order`);
    previous = rank;
    const expected = analysis.state === "not_affected" ? "code_not_reachable" : undefined;
    assert.equal(analysis.justification, expected, `${id}: justification`);
    const locations = properties.filter(({ name }) => name === "offing:evidence:location");
    assert.ok(locations.some(({ value }) => value.startsWith("declaration:")), `${id}: no declaration`);
    const used = locations.some(({ value }) => value.startsWith("usage:"));
    assert.equal(used, analysis.state === "exploitable", `${id}: usage evidence disagrees with the state`);
  }
}

/** A repository with one used and one unused deprecated package, scanned by the given CLI. */
async function checkCli(cli) {
  const root = await mkdtemp(join(tmpdir(), "offing-exposure-"));
  try {
    const manifest = { name: "sample", private: true, dependencies: { request: "^2.88.2", "node-sass": "^9.0.0" } };
    await writeFile(join(root, "package.json"), `${JSON.stringify(manifest, null, 2)}\n`);
    await writeFile(join(root, "app.js"), 'const request = require("request");\nrequest.get("https://example.com");\n');
    const scan = (...args) =>
      execFileSync(process.execPath, [cli, "scan", root, "--no-cache", ...args], {
        encoding: "utf8",
        env: { ...process.env, OFFING_DATA_VERSION: "bundled" },
      });
    const document = JSON.parse(scan("--format", "vex"));
    checkDocument(document);
    const stateOf = (rule) => document.vulnerabilities.find(({ affects }) => affects[0].ref.startsWith(rule));
    assert.equal(stateOf("npm.package.request")?.analysis.state, "exploitable", "request is used");
    assert.equal(stateOf("npm.package.node-sass")?.analysis.state, "not_affected", "node-sass is unused");
    const compact = scan("--format", "compact");
    assert.match(compact, /npm\.package\.request/);
    assert.doesNotMatch(compact, /npm\.package\.node-sass/);
    assert.match(compact, /findings? omitted: no source usage found \(code_not_reachable\)/);
    assert.match(scan("--format", "compact", "--show-all"), /npm\.package\.node-sass/);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

for (const { name, finding, state } of vectors.states) assert.equal(referenceState(finding), state, name);
assert.deepEqual(referenceOrder(vectors.order.findings), vectors.order.expected);

const [first, second] = process.argv.slice(2);
if (first === "--cli") await checkCli(resolve(second));
else if (first) checkDocument(JSON.parse(await readFile(first, "utf8")));
console.log(`exposure v1: ${vectors.states.length + 1} vectors passed${first ? `, ${first} passed` : ""}`);
