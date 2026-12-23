import assert from "node:assert/strict";
import { join, resolve } from "node:path";
import { test } from "node:test";

import { planFixture, testCases } from "../src/fix/kit/conformance.js";
import { fixers } from "../src/fix/index.js";

const PARTS = 3;

/**
 * Conformance for every third fixer. One file for all of them took minutes under coverage, longer than a whole
 * CI shard, and a test file cannot be split across runners. `fix-conformance-{1,2,3}.test.ts` cover the list.
 */
export function fixConformance(part: number): void {
  for (const { id } of fixers.filter((_, index) => index % PARTS === part)) {
    test(`${id}: fixtures conform under the planning guard`, async () => {
      const directory = join(resolve("tests/fixtures/codemods"), id);
      const cases = await testCases(directory, planFixture({ builtIn: id }));
      assert.ok(cases.includes("idempotency") || cases.includes("example"));
    });
  }
}
