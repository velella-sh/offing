import assert from "node:assert/strict";
import { test } from "node:test";

import { changes } from "../benchmarks/ci-incremental-review/fixtures.js";
import { measureFixture } from "../benchmarks/ci-incremental-review/run.js";

test("every fixture keeps its decision and evidence, and reports each cost apart", async () => {
  for (const name of Object.keys(changes)) {
    const result = await measureFixture(name, { sources: 5, workflows: 2, repetitions: 1 });
    assert.deepEqual(result.parity, true, name);
    assert.equal(result.mode, name === "unrelated" ? "full" : "incremental", name);
    assert.ok(result.checkout.transferredBytes > 0);
    for (const run of [result.full, result.incremental]) {
      for (const cache of [run.cold, run.warm]) assert.ok(cache.jobMs >= cache.scanMs && cache.scanMs > 0, name);
    }
  }
});
