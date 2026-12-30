import assert from "node:assert/strict";
import { test } from "node:test";

import { runCli } from "./cli-runner.js";
import { fixtureCommit, fixtureRoot, writeWorkflow } from "./upgrade-completeness-fixture.js";

test("public diff suppresses an explicit Actions exception and identifies introduced versus remaining evidence", async (t) => {
  const root = await fixtureRoot(t);
  for (const name of ["release", "one", "two", "three"]) await writeWorkflow(root, name, "v4");
  const base = fixtureCommit(root, "base");
  await writeWorkflow(root, "release", "v5");
  const one = fixtureCommit(root, "introduce divergence");
  const compare = async (result: string) => {
    const range = `${base}..${result}`;
    const args = ["diff", range, root, "--json"];
    const plain = await runCli(args);
    const enabled = await runCli([...args, "--upgrades"]);
    assert.equal(enabled.code, plain.code);
    return JSON.parse(enabled.stdout).upgradeReview.consistency;
  };
  assert.deepEqual(
    (await compare(one)).map((item: { kind: string }) => item.kind),
    ["introduced"],
  );
  await writeWorkflow(root, "one", "v5");
  await writeWorkflow(root, "two", "v5");
  await writeWorkflow(root, "three", "v4", " # offing: upgrade-exception");
  // Use two remaining v4 declarations before applying the exception so the baseline was uniform.
  await writeWorkflow(root, "release", "v4");
  const remaining = await compare(fixtureCommit(root, "stage upgrade"));
  assert.deepEqual(
    remaining.map((item: { kind: string; occurrence: { location: { path: string } } }) => [
      item.kind,
      item.occurrence.location.path,
    ]),
    [["remaining", ".github/workflows/release.yml"]],
  );
});
