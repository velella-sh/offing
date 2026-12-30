import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

import { createDataDelta, serializeDataBundle, serializeDataDelta, updateData } from "@velella/ebb/data";
import { configureActiveData } from "@velella/ebb/data";
import { updatePinnedData } from "../src/commands/data.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import { accepting, bundleAt, fixtureServer, scratch, stamped } from "./data-update-fixture.js";

/** A cache that already holds yesterday's bundle, and today's release published with a delta against it. */
async function yesterdayThenToday() {
  const fixture = await fixtureServer();
  const cacheDirectory = await scratch("delta-cache");
  const options = { cacheDirectory, releasesUrl: fixture.url, ...accepting };
  const base = await bundleAt("2999-01-01T00:00:00Z", stamped("yesterday"));
  fixture.publish({ version: base.manifest.version, bundle: base });
  await updateData(options);

  const target = await bundleAt("2999-01-02T00:00:00Z", stamped("today"));
  const delta = createDataDelta(
    Buffer.from(serializeDataBundle(base)),
    Buffer.from(serializeDataBundle(target)),
    // The fixture serves the signature at .../signature, and a delta names that asset.
    { signature: { name: "signature", bytes: Buffer.from("{}") } },
  );
  assert.ok(delta, "a one-line change is smaller as a delta");
  fixture.requests.length = 0;
  const publish = (bytes: string) =>
    fixture.publish({ version: target.manifest.version, bundle: target, delta: bytes });
  return { fixture, cacheDirectory, options, delta, publish, version: target.manifest.version };
}

test("data update applies the signed delta without downloading the full bundle, and scans stay offline", async () => {
  const { fixture, cacheDirectory, options, delta, publish, version } = await yesterdayThenToday();
  publish(serializeDataDelta(delta));
  const result = await updatePinnedData(undefined, options);
  assert.deepEqual([result.status, result.to.version], ["updated", version]);
  assert.deepEqual(
    fixture.requests.filter((path) => path.startsWith("/download/")),
    [`/download/${version}/delta`, `/download/${version}/signature`],
  );

  const fetchBefore = globalThis.fetch;
  globalThis.fetch = () => assert.fail("a scan reached the network");
  fixture.requests.length = 0;
  try {
    configureActiveData({ cacheDirectory, ...accepting });
    await scanRepository(await scratch("delta-project"), builtInDetectors);
  } finally {
    globalThis.fetch = fetchBefore;
  }
  assert.deepEqual(fixture.requests, []);
});

test("an invalid delta leaves the previous data in place", async () => {
  const { cacheDirectory, options, delta, publish } = await yesterdayThenToday();
  const stored = async () => [
    await readFile(join(cacheDirectory, "data", "active.json"), "utf8"),
    (await readdir(join(cacheDirectory, "data"))).sort(),
  ];
  const before = await stored();
  const wrongTarget = structuredClone(delta);
  wrongTarget.manifest.target.sha256 = "0".repeat(64);
  const wrongSignature = structuredClone(delta);
  wrongSignature.manifest.target.signature.sha256 = "0".repeat(64);
  for (const bytes of ["not json", serializeDataDelta(wrongTarget), serializeDataDelta(wrongSignature)]) {
    publish(bytes);
    await assert.rejects(updatePinnedData(undefined, options), { name: "DataDeltaError" });
    assert.deepEqual(await stored(), before);
  }
});
