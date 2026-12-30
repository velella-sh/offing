import assert from "node:assert/strict";
import { test } from "node:test";
import { renderCompanion } from "../src/dependency-bot-companion/summary.js";
import { reviewUpgrades } from "../src/upgrade-completeness/review.js";
import { occurrence } from "./dependency-bot-companion-fixture.js";

test("renders bounded counts and keeps repository text inert in Markdown", () => {
  const before = Array.from({ length: 14 }, (_, i) =>
    occurrence(`actions/test-${i}`, "v4", "<img>|[click](https://bad.test)\r\n.md"),
  );
  const after = before.map((item) => ({ ...item, declared: "v5" }));
  const groups = reviewUpgrades(before, after);
  const absent = before[0];
  assert.ok(absent);
  const report = {
    schemaVersion: "offing.upgrade-review.v1" as const,
    base: "a",
    head: "b",
    groups,
    consistency: [],
    unmatched: [{ head: absent, decision: { status: "unresolved", reason: "expression" } } as const],
    lockfile: { base: "missing" as const, head: "missing" as const, changes: [] },
  };
  const rendered = renderCompanion(report);
  assert.equal(rendered.match(/1\/1 updated/g)?.length, 12);
  assert.match(rendered, /2 more upgrades omitted/);
  assert.match(rendered, /Unmatched evidence/);
  assert.doesNotMatch(rendered, /<img>|\[click\]|https:\/\/bad/);
  assert.match(rendered, /&#60;img&#62;&#124;/);
  assert.match(renderCompanion({ ...report, groups: [], unmatched: [] }), /No comparable upgrade transitions/);
  assert.match(
    renderCompanion({ ...report, merge: { status: "unknown", reason: "result-object-unavailable" } }),
    /Merge result unknown/,
  );
});
