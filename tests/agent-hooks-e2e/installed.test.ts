import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

import { releasedGuardCases } from "../guard-coverage-cases.js";
import { installedHook, type StableHost } from "./fixture.js";

const cases = [
  { host: "claude-code", status: 2, channel: "stderr" },
  { host: "codex", status: 0, channel: "stdout" },
  { host: "cursor", status: 0, channel: "stderr" },
] as const satisfies readonly { host: StableHost; status: number; channel: "stdout" | "stderr" }[];

for (const { host, status, channel } of cases) {
  test(`installed ${host} hook replays an edit and allows an edit with no findings`, async (t) => {
    const hook = await installedHook(t, host);
    const affected = hook.run();
    assert.equal(affected.status, status, affected.stderr);
    assert.match(affected[channel], /Node\.js image release lines.*end-of-life.*Dockerfile:1/s);
    assert.match(affected[channel], /node:22/);
    assert.equal(affected[channel === "stdout" ? "stderr" : "stdout"], "");
    if (host === "codex") {
      const output = JSON.parse(affected.stdout);
      assert.equal(output.hookSpecificOutput.hookEventName, "PostToolUse");
      assert.match(output.hookSpecificOutput.additionalContext, /Dockerfile:1/);
    }

    await writeFile(hook.dockerfile, "FROM node:22\n");
    const supported = hook.run();
    assert.deepEqual([supported.status, supported.stdout, supported.stderr], [0, "", ""]);
  });
}

test("an unavailable pinned bundle allows the edit and emits one host-facing warning", async (t) => {
  for (const { host } of cases) {
    const { run } = await installedHook(t, host);
    const result = run({ OFFING_DATA_VERSION: "2999.01.01" });
    assert.equal(result.status, 0, result.stderr);
    const wire = host === "cursor" ? result.stderr : result.stdout;
    const warning = host === "cursor" ? wire.trim() : JSON.parse(wire).hookSpecificOutput.additionalContext;
    assert.equal(warning, "Offing warning: lifecycle data is unavailable; this edit was not checked.");
    assert.equal(wire.trim().split("\n").length, 1);
    assert.equal(host === "cursor" ? result.stdout : result.stderr, "");
  }
});

function writeEvent(hook: Awaited<ReturnType<typeof installedHook>>, host: StableHost, path: string, content: string) {
  if (host !== "codex") return hook.beforeWrite("Write", { file_path: path, content });
  const additions = content
    .split("\n")
    .map((line) => `+${line}`)
    .join("\n");
  return hook.beforeWrite("apply_patch", {
    command: `*** Begin Patch\n*** Add File: ${path}\n${additions}\n*** End Patch`,
  });
}

for (const { host } of cases) {
  test(`installed ${host} pre-write hook blocks new Buffer and passes its replacement`, async (t) => {
    const hook = await installedHook(t, host);
    const run = (code: string, path = "test.js") => writeEvent(hook, host, path, code);

    const blocked = run("const value = new Buffer(9);");
    if (host === "cursor") {
      assert.equal(blocked.status, 0, blocked.stderr);
      const decision = JSON.parse(blocked.stdout);
      assert.equal(decision.permission, "deny");
      assert.match(decision.agent_message, /test\.js:1[\s\S]*Buffer\.alloc/);
    } else {
      assert.equal(blocked.status, 2, blocked.stderr);
      assert.match(blocked.stderr, /test\.js:1[\s\S]*Buffer\.alloc/);
    }
    assert.equal(existsSync(join(hook.root, "test.js")), false);
    const clean = run("const value = Buffer.alloc(9);");
    assert.deepEqual([clean.status, clean.stdout, clean.stderr], [0, "", ""]);
    const outside = run("const value = new Buffer(9);", "../outside.js");
    assert.deepEqual([outside.status, outside.stdout, outside.stderr], [0, "", ""]);
  });
}

for (const host of ["claude-code", "codex"] as const) {
  test(`acc-guard-coverage replays matching and clean write events through the installed ${host} hook`, async (t) => {
    const hook = await installedHook(t, host);
    for (const { path, positive, negative, findingCount } of releasedGuardCases) {
      const blocked = writeEvent(hook, host, path, positive);
      assert.equal(blocked.status, 2, `${path}: ${blocked.stderr}`);
      assert.equal(blocked.stdout, "", path);
      assert.ok(blocked.stderr.includes(`Offing found ${findingCount} lifecycle`), blocked.stderr);
      assert.ok(blocked.stderr.includes(`— ${path}:`), blocked.stderr);
      assert.match(blocked.stderr, /Evidence: https:\/\//u);
      const clean = writeEvent(hook, host, path, negative);
      assert.deepEqual([clean.status, clean.stdout, clean.stderr], [0, "", ""], path);
      assert.equal(existsSync(join(hook.root, path)), false, path);
    }
  });
}
