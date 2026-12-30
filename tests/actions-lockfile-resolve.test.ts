import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

import { parseActionsLockfile } from "../src/actions-lockfile/reader.js";
import { resolveActionLock } from "../src/actions-lockfile/resolve.js";
import type { UpgradeOccurrence } from "../src/upgrade-completeness/scope.js";

test("pins each covered workflow independently and conservatively follows ref-bound local composites", async () => {
  const text = await readFile("tests/fixtures/actions-lockfile/official/actions.lock.fixture", "utf8");
  const lock = parseActionsLockfile(text);
  const a: UpgradeOccurrence = {
    ecosystem: "actions",
    identity: "actions/checkout",
    workspace: ".",
    slot: "a",
    declared: "v4.2.2",
    source: "workflow",
    location: { path: ".github/workflows/ci.yml", line: 7 },
  };
  assert.equal(resolveActionLock(a, lock).lock?.line, 11);
  const local = { ...a, location: { path: "embedded/action.yml", line: 4 }, via: [a.location.path, "$/embedded"] };
  assert.equal(resolveActionLock(local, lock).lock?.edge, "indirect");
  assert.equal(resolveActionLock({ ...local, via: [a.location.path, "./embedded"] }, lock).effective, undefined);
  assert.equal(
    resolveActionLock({ ...a, identity: "owner/repo/.github/workflows/deploy.yml" }, lock).effective,
    undefined,
  );
  assert.equal(
    resolveActionLock({ ...a, location: { ...a.location, path: ".github/workflows/other.yml" } }, lock).effective,
    undefined,
  );
  assert.equal(resolveActionLock({ ...a, declared: "v4" }, lock).unresolved, "missing-evidence");
  assert.equal(resolveActionLock(a, { status: "invalid" }).unresolved, "missing-evidence");
});
