import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

const cli = resolve("dist/src/cli.js");

/** O18-04: two projects, independent sessions; only the opted-in one with repeats gets a suggestion. */
test("the CLI enables, records through the hook, previews, applies, and clears", async (t) => {
  const base = await mkdtemp(join(tmpdir(), "offing-memory-cli-"));
  t.after(() => rm(base, { recursive: true, force: true }));
  const env = { ...process.env, OFFING_DATA_DIR: join(base, "data") };
  const opted = await mkdtemp(join(base, "opted-"));
  const other = await mkdtemp(join(base, "other-"));
  const offing = (...args: string[]) => execFileSync(process.execPath, [cli, ...args], { env, encoding: "utf8" });
  const hook = (root: string, session: string) => {
    const payload = {
      cwd: root,
      session_id: session,
      tool_name: "Write",
      tool_input: { file_path: join(root, "Dockerfile") },
    };
    return spawnSync(process.execPath, [cli, "hook", "claude-code"], {
      env,
      input: JSON.stringify(payload),
      encoding: "utf8",
    });
  };

  assert.match(offing("init", "--agent-memory", opted, "--dry-run"), /Would enable/);
  assert.match(offing("init", "--agent-memory", opted), /Enabled/);
  for (const root of [opted, other]) {
    await writeFile(join(root, "Dockerfile"), "FROM node:16\n");
    for (const session of ["one", "two"]) assert.equal(hook(root, session).status, 2);
  }
  assert.match(offing("init", "--agents", opted, "--dry-run"), /Agent memory would change AGENTS\.md/);
  assert.doesNotMatch(offing("init", "--agents", other, "--dry-run"), /Agent memory/);
  offing("init", "--agents", opted);
  assert.doesNotMatch(await readFile(join(opted, "AGENTS.md"), "utf8"), /offing-memory/);
  offing("init", "--agents", "--agent-memory", opted);
  assert.match(await readFile(join(opted, "AGENTS.md"), "utf8"), /rejected in 2 sessions/);
  assert.match(offing("init", "--clear-agent-memory", other), /nothing to clear/);
  assert.match(offing("init", "--clear-agent-memory", opted), /Cleared/);
  assert.doesNotMatch(offing("init", "--agents", opted, "--dry-run"), /Agent memory/);
  const bad = spawnSync(process.execPath, [cli, "init", "--agent-memory", "--hooks"], { env, encoding: "utf8" });
  assert.equal(bad.status, 2);
});
