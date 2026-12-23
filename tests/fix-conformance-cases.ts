import assert from "node:assert/strict";
import { join, resolve } from "node:path";

import { planFixture, testCases } from "../src/fix/kit/conformance.js";
import { fixers } from "../src/fix/index.js";

const PARTS = 3;

/**
 * One third of the fixers. One file for all of their conformance tests took minutes under coverage, longer than
 * a whole CI shard, and a test file cannot be split across runners. `fix-conformance-{1,2,3}.test.ts` cover the
 * list; each calls `test` itself so the time budget counts against that file.
 */
export function fixersInPart(part: number): string[] {
  return fixers.map(({ id }) => id).filter((_, index) => index % PARTS === part);
}

export async function assertConforms(id: string): Promise<void> {
  const directory = join(resolve("tests/fixtures/codemods"), id);
  const cases = await testCases(directory, planFixture({ builtIn: id }));
  assert.ok(cases.includes("idempotency") || cases.includes("example"));
}
