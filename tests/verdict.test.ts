import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

import type { RegistryV2Rule } from "@velella/ebb/registry";

import { ruleCovers } from "../src/verdict.js";

const rule: RegistryV2Rule = {
  id: "verdict.example",
  ecosystem: "npm",
  purl: "pkg:npm/example",
  vers: "vers:npm/>=1.0.0|<2.0.0",
  event: "end-of-life",
  title: "Example",
  summary: "Example",
  severity: "high",
  usage: [{ kind: "symbol", language: "javascript", shape: "call", symbol: "example" }],
  sources: [{ title: "Example", url: "https://example.com", accessedAt: "2026-01-01" }],
  provenance: { observedAt: "2026-01-01", reviewedAt: "2026-01-01", reviewer: "test", method: "manual" },
};

test("Ebb judges one rule's range, including a rule that only names a symbol", () => {
  assert.equal(ruleCovers(rule, "1.5.0"), true);
  assert.equal(ruleCovers(rule, "2.0.0"), false);
});

test("no detector judges a lifecycle range itself", async () => {
  const root = "src/detectors";
  const sources = (await readdir(root, { recursive: true })).filter((name) => name.endsWith(".ts"));
  assert.ok(sources.length > 0);
  for (const name of sources) assert.doesNotMatch(await readFile(join(root, name), "utf8"), /\bversContains\b/, name);
});
