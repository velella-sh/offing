import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { runCli } from "./cli-runner.js";
import { body, path } from "./fix-outcome-fixture.js";
import { fixtureRoot } from "./upgrade-completeness-fixture.js";

test("fix --verify prints a verified patch without editing the checkout", async (t) => {
  const root = await fixtureRoot(t);
  await writeFile(join(root, path), body);
  const result = await runCli(["fix", root, "--actions", "--verify", "--data-version", "bundled"]);
  assert.equal(result.code, 0, result.stderr);
  assert.match(result.stdout, /\+.*uses: actions\/checkout@v\d/);
  assert.match(result.stderr, /1 resolved, 0 remaining/);
  assert.equal(await readFile(join(root, path), "utf8"), body);
  await writeFile(join(root, path), body.replace("actions/checkout@v4", "actions/checkout@main"));
  const unresolved = await runCli(["fix", root, "--actions", "--verify"]);
  assert.notEqual(unresolved.code, 0);
  assert.match(unresolved.stderr, /No attributable targets/);
  assert.notEqual((await runCli(["fix", root, "--verify", "--json"])).code, 0);
});
