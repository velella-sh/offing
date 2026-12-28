import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { chmod, mkdir, mkdtemp, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { delimiter, join, resolve } from "node:path";
import { test, type TestContext } from "node:test";
import { promisify } from "node:util";

import { isRemoteRepository } from "../src/commands/internal/remote-scan.js";

const run = promisify(execFile);
const cli = resolve("dist/src/cli.js");

/** A `git` that "checks out" a manifest, a symlink to it, and an undeclared file. `FAIL` makes the fetch fail. */
const fakeGit = `#!/bin/sh
directory=$2
for argument in "$@"; do
  case $argument in
    init) mkdir -p "$directory/.git/objects" ;;
    fetch) [ -z "$FAIL" ] || exit 1; echo "$*" >> "$LOG" ;;
    checkout)
      printf '{"dependencies":{"request":"2.88.2"}}' > "$directory/package.json"
      ln -s package.json "$directory/linked.json"
      echo secret > "$directory/notes.bin" ;;
  esac
done
`;

async function sandbox(t: TestContext) {
  const root = await mkdtemp(join(tmpdir(), "offing-remote-test-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  for (const name of ["bin", "temporary", "cache", "work"]) await mkdir(join(root, name));
  await writeFile(join(root, "bin", "git"), fakeGit);
  await chmod(join(root, "bin", "git"), 0o755);
  const scan = (args: string[], env: NodeJS.ProcessEnv = {}) =>
    run(process.execPath, [cli, "scan", ...args], {
      cwd: join(root, "work"),
      env: {
        ...process.env,
        PATH: `${join(root, "bin")}${delimiter}${process.env.PATH ?? ""}`,
        TMPDIR: join(root, "temporary"),
        OFFING_CACHE_DIR: join(root, "cache"),
        LOG: join(root, "fetch.log"),
        ...env,
      },
    });
  return { root, scan };
}

test("only an owner/repo form with no local path of that name is remote", async () => {
  assert.equal(await isRemoteRepository("example/missing"), true);
  for (const local of ["src/commands", ".", "./example/missing", "/a/b", "a/b/c", "../b", "a/..", "-a/b", "a b/c"]) {
    assert.equal(await isRemoteRepository(local), false, local);
  }
});

test("scan owner/repo reports the repository name and leaves nothing behind", {
  skip: process.platform === "win32",
}, async (t) => {
  const { root, scan } = await sandbox(t);
  const { stdout } = await scan(["example/app", "--json"]);
  const report = JSON.parse(stdout) as { root: string; findings: { location: { path: string } }[] };

  assert.equal(report.root, "example/app");
  assert.ok(report.findings.length > 0);
  assert.ok(!stdout.includes("offing-remote-"), "the temporary path is not reported");
  assert.deepEqual(await readdir(join(root, "temporary")), []);
  assert.deepEqual(await readdir(join(root, "cache")), []);

  await assert.rejects(scan(["example/app"], { FAIL: "1" }), (error: { code: number; stderr: string }) => {
    assert.equal(error.code, 3);
    assert.match(error.stderr, /github\.com\/example\/app could not be fetched/);
    return true;
  });
  assert.deepEqual(await readdir(join(root, "temporary")), []);

  await assert.rejects(scan(["example/app", "--write-status"]), /--write-status needs a local path/);
});

test("a local path with the same name wins over the remote repository", {
  skip: process.platform === "win32",
}, async (t) => {
  const { root, scan } = await sandbox(t);
  await mkdir(join(root, "work", "example", "app"), { recursive: true });
  await scan(["example/app", "--json"], { FAIL: "1" });
  assert.deepEqual(await readdir(join(root, "temporary")), []);
});
