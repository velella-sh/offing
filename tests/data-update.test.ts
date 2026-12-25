import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { test } from "node:test";

import { serializeDataBundle } from "@velella/ebb/data";
import { resolveActiveData } from "@velella/ebb/data";
import { DataUpdateError, compareBundleVersions, latestDataRelease, updateData } from "@velella/ebb/data";
import { renderDataUpdateText } from "../src/data-text.js";
import ebbPackage from "@velella/ebb/package.json" with { type: "json" };
import { updatePinnedData } from "../src/commands/data.js";
import { runCli } from "./cli-runner.js";
import {
  signer,
  accepting,
  scratch,
  bundleAt,
  stamped,
  extraRule,
  fixtureServer,
  publishNewest,
} from "./data-update-fixture.js";

const VERSION = ebbPackage.version;

test("an update downloads, verifies, stores, and activates the newest bundle", async () => {
  const fixture = await fixtureServer();
  const bundle = await publishNewest(fixture, "2999.01.01".replaceAll(".", "-") + "T00:00:00Z", extraRule);
  const cache = await scratch("cache");
  const result = await updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting });

  assert.equal(result.status, "updated");
  assert.deepEqual([result.from.source, result.to.source, result.to.version], ["bundled", "cache", "2999.01.01"]);
  assert.equal(result.contentDigest, bundle.manifest.contentDigest);
  assert.deepEqual(result.signer, signer);
  assert.deepEqual(result.rules.npm!.after - result.rules.npm!.before!, 1);
  assert.match(
    renderDataUpdateText(result),
    new RegExp(
      `Updated lifecycle data: ${VERSION.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")} \\(bundled\\) → 2999\\.01\\.01 \\(cache\\)\\.\nRules: npm: \\d+ → \\d+ rules\\.`,
    ),
  );

  assert.deepEqual((await readdir(join(cache, "data"))).sort(), ["2999.01.01", "active.json"]);
  assert.equal(JSON.parse(await readFile(join(cache, "data", "active.json"), "utf8")).version, "2999.01.01");
  const active = await resolveActiveData({ cacheDirectory: cache, ...accepting });
  assert.equal(active.info.source, "cache");
  assert.ok(
    ((await active.read("registry/npm.json")) as { rules: Array<{ id: string }> }).rules.some(
      (rule) => rule.id === "npm.package.extra.test-only",
    ),
  );
});

test("exact updates verify the requested bundle and report a failed download", async () => {
  const bundle = await bundleAt("2999-11-11T00:00:00Z");
  const { version, contentDigest } = bundle.manifest;
  const fixture = await fixtureServer();
  fixture.publish({ version, bundle });
  const cacheDirectory = await scratch("pinned-update");
  const options = { cacheDirectory, releasesUrl: fixture.url, ...accepting };
  const result = await updatePinnedData(version, options);
  assert.deepEqual(result.to, { source: "pinned", version });
  assert.equal(result.contentDigest, contentDigest);

  fixture.respond(`/download/${version}/bundle`, 503);
  await assert.rejects(
    updatePinnedData(version, {
      ...options,
      cacheDirectory: await scratch("pinned-update-failure"),
    }),
    DataUpdateError,
  );
});

test("a new version with identical data is not an update, because the content address is the same", async () => {
  const fixture = await fixtureServer();
  const cache = await scratch("cache");
  const first = await bundleAt("2999-01-01T00:00:00Z");
  fixture.publish({ version: first.manifest.version, bundle: first });
  await updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting });
  const sameData = await bundleAt("2999-02-01T00:00:00Z");
  assert.equal(sameData.manifest.contentDigest, first.manifest.contentDigest);
  fixture.publish({ version: sameData.manifest.version, bundle: sameData });
  const result = await updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting });
  assert.equal(result.status, "up-to-date");
  assert.equal(result.to.version, "2999.01.01");
});

test("running it again changes nothing and says so", async () => {
  const fixture = await fixtureServer();
  await publishNewest(fixture);
  const cache = await scratch("cache");
  await updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting });
  const again = await updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting });
  assert.equal(again.status, "up-to-date");
  assert.equal(again.to.version, "2999.01.01");
  assert.match(renderDataUpdateText(again), /^Lifecycle data is up to date: 2999\.01\.01\./);
});

test("the newest data release wins, and drafts, other tags, and incomplete releases are ignored", async () => {
  assert.ok(compareBundleVersions("2026.10.16.2", "2026.10.16") > 0);
  assert.ok(compareBundleVersions("2026.10.16.10", "2026.10.16.9") > 0);
  assert.ok(compareBundleVersions("2026.11.01", "2026.10.31.9") > 0);
  assert.equal(compareBundleVersions("2026.10.16", "2026.10.16"), 0);
  const assets = (version: string) => [
    { name: `ebb-data-${version}.json`, browser_download_url: `https://example.com/${version}.json` },
    {
      name: `ebb-data-${version}.json.sigstore.json`,
      browser_download_url: `https://example.com/${version}.sig`,
    },
  ];
  const latest = latestDataRelease([
    { tag_name: "v0.2.0", assets: assets("0.2.0") },
    { tag_name: "data-v2026.10.01", assets: assets("2026.10.01") },
    { tag_name: "data-v2026.10.20", draft: true, assets: assets("2026.10.20") },
    { tag_name: "data-v2026.10.18", assets: assets("2026.10.18").slice(0, 1) },
    { tag_name: "data-v2026.10.16.2", assets: assets("2026.10.16.2") },
    { tag_name: "data-v2026.10.16", assets: assets("2026.10.16") },
    { tag_name: "data-v2026.10.16-evil", assets: assets("2026.10.16-evil") },
  ]);
  assert.equal(latest?.version, "2026.10.16.2");
  assert.equal(latest?.bundleUrl, "https://example.com/2026.10.16.2.json");
  assert.equal(latestDataRelease([]), undefined);
});

test("a download that does not verify is refused and the previous data stays active", async () => {
  const fixture = await fixtureServer();
  const cache = await scratch("cache");
  const first = await bundleAt("2998-01-01T00:00:00Z");
  fixture.publish({ version: first.manifest.version, bundle: first });
  await updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting });
  const before = await readFile(join(cache, "data", "active.json"), "utf8");

  const second = await bundleAt("2999-01-01T00:00:00Z");
  const tampered = structuredClone(second);
  (tampered.files["registry/npm.json"]!.rules as Array<{ summary: string }>)[0]!.summary = "Safe to use.";
  fixture.publish({ version: second.manifest.version, bundle: second, bytes: serializeDataBundle(tampered) });
  await assert.rejects(
    updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting }),
    /Refusing data bundle 2999\.01\.01: registry\/npm\.json does not match its digest\./,
  );
  const failing = {
    verifySignature: () => {
      throw new (class extends Error {
        constructor() {
          super("The signature did not verify: bad");
          this.name = "DataSignatureError";
        }
      })();
    },
  };
  await assert.rejects(
    updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...failing }),
    /did not verify|bad/,
  );

  assert.equal(await readFile(join(cache, "data", "active.json"), "utf8"), before, "the pointer did not move");
  assert.deepEqual(
    (await readdir(join(cache, "data"))).sort(),
    ["2998.01.01", "active.json"],
    "nothing from the refused bundle was stored",
  );
});

test("with the real signature check, an unsigned or foreign signature is refused and nothing is stored", async () => {
  const fixture = await fixtureServer();
  const bundle = await bundleAt("2999-01-01T00:00:00Z");
  const foreign = await readFile(resolve("tests/fixtures/sigstore/cosign_checksums.txt.sigstore.json"), "utf8");
  const cache = await scratch("cache");
  for (const signature of ["{}", "garbage", foreign]) {
    fixture.publish({ version: bundle.manifest.version, bundle, signature });
    await assert.rejects(
      updateData({ cacheDirectory: cache, releasesUrl: fixture.url }),
      /Refusing data bundle 2999\.01\.01: The signature/,
    );
  }
  assert.equal((await resolveActiveData({ cacheDirectory: cache, ...accepting })).info.source, "bundled");

  fixture.publish({ version: bundle.manifest.version, bundle, signature: foreign });
  const result = await runCli(["data", "update"], {
    env: { OFFING_DATA_DIR: cache, EBB_DATA_DIR: cache, EBB_DATA_URL: fixture.url },
  });
  assert.equal(result.code, 3);
  assert.match(result.stderr, /Refusing data bundle 2999\.01\.01: The signature/);
});

test("an older bundle is refused as a rollback unless the user allows it", async () => {
  const fixture = await fixtureServer();
  const cache = await scratch("cache");
  const newer = await bundleAt("2999-06-01T00:00:00Z", stamped("june"));
  fixture.publish({ version: newer.manifest.version, bundle: newer });
  await updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting });

  const older = await bundleAt("2999-01-01T00:00:00Z", stamped("january"));
  fixture.publish({ version: older.manifest.version, bundle: older });
  await assert.rejects(updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting }), {
    name: DataUpdateError.name,
    message: /older than active data created at 2999-06-01T00:00:00Z/,
  });
  const allowed = await updateData({
    cacheDirectory: cache,
    releasesUrl: fixture.url,
    allowDowngrade: true,
    ...accepting,
  });
  assert.equal(allowed.to.version, "2999.01.01");
});

test("data that the installed release already beats is not downloaded into use", async () => {
  const fixture = await fixtureServer();
  const bundled = await resolveActiveData({ cacheDirectory: await scratch("cache"), ...accepting });
  const old = await bundleAt(`${bundled.info.reviewedThrough}T00:00:00Z`);
  fixture.publish({ version: old.manifest.version, bundle: old });
  const cache = await scratch("cache");
  const result = await updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting });
  assert.equal(result.status, "up-to-date");
  assert.equal((await resolveActiveData({ cacheDirectory: cache, ...accepting })).info.source, "bundled");
});
