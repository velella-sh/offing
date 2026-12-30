import assert from "node:assert/strict";
import { test } from "node:test";

import { compareVerificationJob, verificationJobs } from "../src/migration-evidence-review/config.js";

function job(version: string, steps: string) {
  const [verification] = verificationJobs({
    path: ".github/workflows/ci.yml",
    contents:
      "on: [pull_request, schedule]\njobs:\n  test:\n    strategy:\n      matrix:\n        node: [" +
      version +
      "]\n    steps:\n" +
      steps,
  });
  assert.ok(verification);
  return verification;
}

test("recognizes reordered commands, removed commands, advisory and conditional checks, and matrix shrink", () => {
  const before = job("20, 22", "      - run: npm test\n      - run: npm run verify\n      - run: npm run check\n");
  const after = job(
    "22",
    "      - run: npm run check\n      - run: npm test\n        if: false\n        continue-on-error: true\n",
  );
  const changes = compareVerificationJob(before, after);
  assert.deepEqual(
    changes.map(({ reason }) => reason),
    ["validation-advisory", "validation-removed", "matrix-shrunk"],
  );
  assert.equal(changes[0]?.line, 9);
  const conditional = job(
    "20, 22",
    "      - run: npm test\n        if: false\n      - run: npm run verify\n      - run: npm run check\n",
  );
  assert.deepEqual(
    compareVerificationJob(before, conditional).map(({ reason }) => reason),
    ["validation-conditional"],
  );
  assert.deepEqual(
    compareVerificationJob(
      before,
      job("22, 20", "      - run: npm run check\n      - run: npm test\n      - run: npm run verify\n"),
    ),
    [],
  );
  assert.equal(compareVerificationJob(before).length, 3);
  assert.deepEqual(
    compareVerificationJob(before, { ...after, reusable: true }).map(({ reason }) => reason),
    ["configuration-unknown"],
  );
  assert.ok(
    compareVerificationJob(before, { ...before, matrix: null }).some(
      ({ reason }) => reason === "configuration-unknown",
    ),
  );
  assert.deepEqual(verificationJobs({ path: "action.yml", contents: "" }), []);
  assert.deepEqual(verificationJobs({ path: ".github/workflows/broken.yml", contents: "jobs: [" }), []);
});
