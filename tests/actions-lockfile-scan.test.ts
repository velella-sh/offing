import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { Ajv2020 } from "ajv/dist/2020.js";

import { scanActionLocks } from "../src/actions-lockfile/scan-adapter.js";
import { temporaryGitRepository } from "./helpers/incremental-repository.js";

const workflow = "jobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: owner/root@v1\n";
const lock = (indirect: string) => `version: v0.0.3
workflows:
  .github/workflows/ci.yml: [owner/root@v1, owner/dep@v1]
dependencies:
  owner/root@v1:
    ref: v1
    commit: sha1-${"1".repeat(40)}
    owner_id: 1
    repo_id: 1
    uses: [owner/dep@v1]
  owner/dep@v1:
    ref: v1
    commit: sha1-${indirect}
    owner_id: 1
    repo_id: 2
`;

test("scan reports a lock-only change of an indirect dependency and an uncovered workflow", async (context) => {
  const { root, commit } = await temporaryGitRepository(context);
  const base = await commit({
    ".github/workflows/ci.yml": workflow,
    ".github/workflows/other.yml": workflow,
    ".github/workflows/actions.lock": lock("2".repeat(40)),
  });
  const head = await commit({ ".github/workflows/actions.lock": lock("3".repeat(40)) });

  const report = await scanActionLocks(root, { base, head });
  const schema = JSON.parse(await readFile("schemas/actions-lockfile-scan.v1.schema.json", "utf8")) as object;
  const validate = new Ajv2020().compile(schema);
  assert.ok(validate(report), JSON.stringify(validate.errors));
  assert.equal(report.network, "none");
  assert.deepEqual(
    report.pins.map(({ identity, coverage, path }) => [identity, coverage, path]),
    [
      ["owner/root", "locked", ".github/workflows/ci.yml"],
      ["owner/root", "uncovered", ".github/workflows/other.yml"],
      ["owner/dep", "locked", ".github/workflows/actions.lock"],
    ],
  );
  assert.deepEqual(report.comparison?.lockChanges, [
    {
      kind: "commit-changed",
      workflow: ".github/workflows/ci.yml",
      pin: "owner/dep@v1",
      baseCommit: "2".repeat(40),
      headCommit: "3".repeat(40),
    },
  ]);

  const cli = process.env.OFFING_CANDIDATE_CLI ?? join(process.cwd(), "dist/src/cli.js");
  const run = (...args: string[]) =>
    execFileSync(process.execPath, [cli, "scan", ".", "--actions-lock", ...args], { cwd: root, encoding: "utf8" });
  assert.deepEqual(JSON.parse(run("--base", base, "--head", head, "--json")), report);
  assert.match(run(), /uncovered {2}owner\/root@v1 {2}\.github\/workflows\/other\.yml:5/);
  assert.throws(() => run("--base", base));
  assert.throws(() => run("--ci"));
  await mkdir(join(root, ".github/workflows"), { recursive: true });
  await writeFile(join(root, ".github/workflows/actions.lock"), "version: nope\n");
  assert.equal((await scanActionLocks(root)).lockfile, "unsupported");
});
