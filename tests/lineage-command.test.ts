import assert from "node:assert/strict";
import { rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { after, before, test } from "node:test";

import { loadImageRules } from "../src/detectors/container/image-lifecycle.js";
import { buildImageLineage } from "../src/lineage/index.js";
import { readLineageInputs } from "../src/lineage/inputs.js";
import { renderLineageMermaid, renderLineageText } from "../src/lineage/render.js";
import { runCli } from "./cli-runner.js";
import { copyFixtureTree } from "./fixture-copies.js";

let fixture: string;
const roots: string[] = [];
before(async () => {
  fixture = await copyFixtureTree(resolve("tests/fixtures/lineage"), roots);
});
after(async () => {
  await Promise.all(roots.map((root) => rm(root, { recursive: true, force: true })));
});

async function expected() {
  const [inputs, rules] = await Promise.all([readLineageInputs(fixture), loadImageRules()]);
  return buildImageLineage([inputs], rules);
}

test("lineage prints the same text, JSON, and Mermaid the renderers build for the repository", async () => {
  const lineage = await expected();
  assert.ok(lineage.chains.length > 0);

  const text = await runCli(["lineage", fixture]);
  assert.equal(text.code, 0, text.stderr);
  assert.equal(text.stdout, `${renderLineageText(lineage)}\n`);

  const json = await runCli(["lineage", fixture, "--json"]);
  assert.equal(json.code, 0, json.stderr);
  assert.deepEqual(JSON.parse(json.stdout), JSON.parse(JSON.stringify(lineage)));
  assert.equal((await runCli(["lineage", fixture, "--format", "json"])).stdout, json.stdout);

  const mermaid = await runCli(["lineage", fixture, "--format", "mermaid"]);
  assert.equal(mermaid.code, 0, mermaid.stderr);
  assert.equal(mermaid.stdout, `${renderLineageMermaid(lineage)}\n`);
  assert.equal((await runCli(["lineage", fixture, "--format", "text"])).stdout, text.stdout);
});

test("lineage defaults to the current directory", async () => {
  const fromPath = await runCli(["lineage", fixture, "--json"]);
  const fromCwd = await runCli(["lineage", "--json"], { cwd: fixture });
  assert.equal(fromCwd.code, 0, fromCwd.stderr);
  assert.equal(fromCwd.stdout, fromPath.stdout);
});

test("lineage rejects bad arguments, conflicting formats, and paths that are not directories with exit 2", async () => {
  const file = join(fixture, "not-a-directory.txt");
  await writeFile(file, "x");
  const cases: [string[], RegExp][] = [
    [["lineage", "--unknown"], /offing lineage \[path\]/],
    [["lineage", fixture, fixture], /offing lineage \[path\]/],
    [["lineage", fixture, "--json", "--format", "mermaid"], /Choose one lineage format/],
    [["lineage", fixture, "--format", "yaml"], /Choose one lineage format/],
    [["lineage", file], /readable repository directory/],
    [["lineage", join(fixture, "missing")], /readable repository directory/],
  ];
  for (const [args, message] of cases) {
    const result = await runCli(args);
    assert.equal(result.code, 2, args.join(" "));
    if (args.includes("--json")) {
      // A JSON request gets the usage error as a machine-readable envelope on stdout.
      const envelope = JSON.parse(result.stdout) as { error: { code: string; message: string } };
      assert.equal(envelope.error.code, "usage");
      assert.match(envelope.error.message, message);
    } else {
      assert.equal(result.stdout, "", args.join(" "));
      assert.match(result.stderr, message, args.join(" "));
    }
  }
});
