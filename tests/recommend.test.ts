import assert from "node:assert/strict";
import { test } from "node:test";

import { recommendVersion } from "../src/recommend.js";
import { runtimeSchedule } from "../src/runtime-lines.js";

test("Node.js: the newest released line that stays supported long enough is recommended", async () => {
  const result = await recommendVersion({ name: "node", asOf: "2026-01-01" });
  assert.equal(result.status, "recommended");
  assert.equal(result.recommended, "24");
  assert.equal(result.supportedUntil, "2028-04-30");
  assert.equal(result.product?.purl, "pkg:generic/nodejs");
  assert.deepEqual(result.alternatives, [{ line: "22", supportedUntil: "2027-04-30" }]);
  assert.ok(result.sources.length > 0 && result.sources.every((source) => source.url.startsWith("https://")));
  const ended = result.avoid.find((entry) => entry.line === "18");
  assert.deepEqual({ reason: ended?.reason, endDate: ended?.endDate }, { reason: "ended", endDate: "2025-04-30" });
  const sooner = result.avoid.find((entry) => entry.line === "20");
  assert.deepEqual(
    { reason: sooner?.reason, endDate: sooner?.endDate },
    { reason: "ends-sooner", endDate: "2026-04-30" },
  );
  assert.ok(!result.avoid.some((entry) => entry.line === "22"));
  assert.doesNotMatch(JSON.stringify(result), /latest/i);
});

test("minimumSupportDays decides the boundary: exactly the minimum qualifies, one day less does not", async () => {
  // Node.js 22 ends 2027-04-30, which is exactly 180 days after 2026-11-01.
  const on = await recommendVersion({
    name: "nodejs",
    asOf: "2026-11-01",
    minimumSupportDays: 180,
  });
  assert.equal(on.recommended, "26");
  assert.ok(on.alternatives.some(({ line }) => line === "22"));
  const after = await recommendVersion({
    name: "nodejs",
    asOf: "2026-11-02",
    minimumSupportDays: 180,
  });
  assert.equal(after.recommended, "26");
  assert.ok(!after.alternatives.some(({ line }) => line === "22"));
  assert.equal(after.avoid.find((entry) => entry.line === "22")?.reason, "ends-sooner");
  const relaxed = await recommendVersion({
    name: "nodejs",
    asOf: "2026-11-02",
    minimumSupportDays: 90,
  });
  assert.equal(relaxed.recommended, "26");
  assert.ok(relaxed.alternatives.some(({ line }) => line === "22"));
  assert.equal(relaxed.query.minimumSupportDays, 90);
});

test("the answer is deterministic for a fixed date and defaults to 180 days", async () => {
  const first = await recommendVersion({ name: "node", asOf: "2026-01-01" });
  const second = await recommendVersion({
    name: "node",
    asOf: "2026-01-01",
    minimumSupportDays: 180,
  });
  assert.deepEqual(first, second);
  assert.equal(first.query.minimumSupportDays, 180);
});

test("Python: ranges that are not one release line are listed to avoid, never recommended", async () => {
  const result = await recommendVersion({ name: "python", asOf: "2026-11-08" });
  assert.equal(result.status, "recommended");
  assert.equal(result.recommended, "3.15");
  assert.ok(!result.alternatives.some(({ line }) => line === "3.16"));
  const older = result.avoid.find((entry) => entry.line === "<3.10");
  assert.deepEqual({ reason: older?.reason, endDate: older?.endDate }, { reason: "ended", endDate: "2025-10-31" });
});

test("a GitHub Action by package URL lists the ended majors to avoid", async () => {
  const result = await recommendVersion({
    name: "pkg:githubactions/actions/checkout",
    asOf: "2026-11-08",
  });
  assert.equal(result.product?.purl, "pkg:github/actions/checkout");
  assert.equal(result.status, "no-qualifying-line");
  const ended = result.avoid.find((entry) => entry.line === "<5.0.0");
  assert.deepEqual({ reason: ended?.reason, endDate: ended?.endDate }, { reason: "ended", endDate: "2026-09-23" });
  const sameProduct = await recommendVersion({
    name: "pkg:github/actions/checkout",
    asOf: "2026-11-08",
  });
  assert.deepEqual({ ...sameProduct, query: result.query }, result);
});

test("a container image package URL selects the image, not the runtime of the same name", async () => {
  const result = await recommendVersion({
    name: "pkg:docker/library/node",
    asOf: "2026-01-01",
  });
  assert.equal(result.product?.purl, "pkg:docker/library/node");
  assert.equal(result.recommended, "22");
  assert.equal(result.supportedUntil, "2027-04-30");
});

test("a product with no data says so and is not a statement that any version is safe", async () => {
  for (const name of ["no-such-product-anywhere", "pkg:npm/no-such-package-anywhere"]) {
    const result = await recommendVersion({ name, asOf: "2026-01-01" });
    assert.equal(result.status, "no-data");
    assert.equal(result.recommended, undefined);
    assert.deepEqual([result.alternatives, result.avoid, result.sources], [[], [], []]);
    assert.match(result.message, /not a statement that any version is safe/);
  }
});

test("invalid dates and minimums are rejected", async () => {
  await assert.rejects(recommendVersion({ name: "node", asOf: "yesterday" }), /Invalid asOf date/);
  await assert.rejects(recommendVersion({ name: "node", asOf: "2026-02-30" }), /Invalid asOf date/);
  await assert.rejects(recommendVersion({ name: "node", minimumSupportDays: -1 }), /non-negative integer/);
  await assert.rejects(recommendVersion({ name: "node", minimumSupportDays: 1.5 }), /non-negative integer/);
});

test("runtime line start dates come from Ebb", async () => {
  const start = async (key: "node" | "python", line: string) =>
    (await runtimeSchedule(key, "2027-12-31")).lines.find((entry) => entry.line === line)?.start;
  assert.equal(await start("node", "26"), "2026-05-05");
  assert.equal(await start("node", "27"), "2027-04-22");
  assert.equal(await start("python", "3.11"), "2022-10-24");
  assert.equal(await start("python", "3.16"), "2027-10-06");
  const before = await runtimeSchedule("python", "2027-10-05");
  assert.ok(!before.lines.some((entry) => entry.line === "3.16"));
});
