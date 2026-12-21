import assert from "node:assert/strict";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { enrichSbomFile } from "../src/sbom/enrich.js";
import { runCli } from "./cli-runner.js";

test("sbom enrich reports usage, unreadable input and invalid document errors", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-sbom-enrich-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const path = join(root, "bom.json");
  const args = ["sbom", "enrich", path, "--data-version", "bundled"];
  for (const argv of [["sbom"], ["sbom", "enrich"], ["sbom", "other", path], [...args, "extra"]]) {
    const failure = await runCli(argv);
    assert.equal(failure.code, 2, failure.stderr);
  }
  const missing = await runCli(args);
  assert.equal(missing.code, 4, missing.stderr);
  assert.match(missing.stderr, /Cannot read SBOM/);
  for (const input of [
    "{",
    '{"spdxVersion":"SPDX-2.2"}',
    '{"bomFormat":"CycloneDX","specVersion":"1.6","components":[null]}',
  ]) {
    await writeFile(path, input);
    const failure = await runCli(args);
    assert.equal(failure.code, 4, failure.stderr);
    assert.equal(failure.stdout, "");
  }
});

test("enrichSbomFile rethrows unexpected enrich errors", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-sbom-enrich-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const path = join(root, "bom.json");
  await writeFile(path, "{}");
  const boom = new Error("boom");
  await assert.rejects(
    enrichSbomFile(path, () => {
      throw boom;
    }),
    (error) => error === boom,
  );
});
