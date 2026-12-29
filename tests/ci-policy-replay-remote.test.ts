import assert from "node:assert/strict";
import { mkdtemp, rm, stat, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { test, type TestContext } from "node:test";

import { acquireRemoteHistory, remoteSelection } from "../src/policy-replay/remote.js";

const base = "a".repeat(40);
const head = "b".repeat(40);

async function remoteCommands(t: TestContext, rows: string) {
  const bin = await mkdtemp(join(tmpdir(), "offing-replay-provider-"));
  const path = process.env.PATH;
  t.after(async () => {
    if (path === undefined) delete process.env.PATH;
    else process.env.PATH = path;
    await rm(bin, { force: true, recursive: true });
  });
  const script = (name: string, command: string) =>
    writeFile(join(bin, name), `#!/bin/sh\n${command}\n`, { mode: 0o700 });
  await Promise.all([
    script("gh", `printf '%s' '${rows}'`),
    script(
      "glab",
      `case "$4" in
      */merge_requests/12) printf '%s' '{"iid":12,"merged_at":"2026-12-27T00:00:00Z","diff_refs":{"base_sha":"${base}","head_sha":"${head}"}}' ;;
      *) printf '%s' '[{"iid":12,"merged_at":"2026-12-27T00:00:00Z"}]' ;;
      esac`,
    ),
    script("git", `case "$*" in *"${head}") exit 1 ;; *) exit 0 ;; esac`),
  ]);
  process.env.PATH = `${bin}${delimiter}${path ?? ""}`;
}

test("remote acquisition uses provider refs and records unavailable objects", {
  skip: process.platform === "win32",
}, async (t) => {
  await remoteCommands(t, JSON.stringify([{ number: 7, mergedAt: "2026-12-27", baseRefOid: base, headRefOid: base }]));
  const github = await acquireRemoteHistory(remoteSelection("github:owner/project", 1));
  assert.deepEqual(github.samples, [
    {
      id: "github:owner/project#7",
      unit: { kind: "pull-request", number: 7 },
      state: "ready",
      revisions: { base, head: base },
    },
  ]);
  await github.close();
  await assert.rejects(stat(github.root), { code: "ENOENT" });

  const gitlab = await acquireRemoteHistory(remoteSelection("gitlab:group/team/project", 1));
  try {
    assert.deepEqual(gitlab.samples, [
      {
        id: "gitlab:group/team/project#12",
        unit: { kind: "merge-request", number: 12 },
        state: "unknown",
        reason: "missing-head",
      },
    ]);
  } finally {
    await gitlab.close();
  }
});

test("remote acquisition rejects malformed provider JSON and unsafe repository syntax", {
  skip: process.platform === "win32",
}, async (t) => {
  assert.throws(() => remoteSelection("github:owner/../project", 1), /--remote needs/);
  assert.throws(() => remoteSelection("other:owner/project", 1), /--remote needs/);
  await remoteCommands(t, '{"not":"a list"}');
  await assert.rejects(acquireRemoteHistory(remoteSelection("github:owner/project", 1)), /invalid replay sample list/);
});
