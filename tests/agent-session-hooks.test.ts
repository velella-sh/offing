import assert from "node:assert/strict";
import { mkdir, mkdtemp, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test, type TestContext } from "node:test";

import { hookResponse, runHook } from "../src/agent-hooks/command.js";
import { enableMemory, memoryDirectory, readEvents } from "../src/agent-memory/store.js";
import { sessionReport } from "../src/session-report/index.js";

const OLD = "FROM node:14\n";
const CURRENT = "FROM node:24\n";

async function project(t: TestContext) {
  const root = await mkdtemp(join(tmpdir(), "offing-session-hooks-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  await mkdir(join(root, ".git"));
  const env = { OFFING_DATA_DIR: join(root, ".data"), OFFING_CACHE_DIR: join(root, ".cache") };
  await enableMemory(root, env);

  let change = 0;
  const payload = (file: string, more: object = {}) =>
    JSON.stringify({
      cwd: root,
      session_id: "s1",
      tool_use_id: `t${++change}`,
      tool_name: "Write",
      tool_input: { file_path: join(root, file) },
      ...more,
    });
  const edit = async (file: string, content: string) => {
    await writeFile(join(root, file), content);
    return hookResponse(["claude-code"], payload(file), { env });
  };
  const report = async () => {
    const found = await sessionReport(root, "s1", { env });
    assert.ok(found);
    return found;
  };
  const end = () =>
    runHook(["session-end", "claude-code"], {
      env,
      stdin: async () => JSON.stringify({ cwd: root, session_id: "s1", hook_event_name: "SessionEnd" }),
    });
  return { root, env, edit, report, end, payload };
}

test("fixing the rejected file is one confirmed fix, and a session end closes the session", async (t) => {
  const { root, env, edit, report, end } = await project(t);
  assert.equal((await edit("Dockerfile", OLD)).exitCode, 2);

  await edit("notes.txt", "unrelated\n");
  assert.equal((await report()).counts.confirmedFixes, 0);

  await edit("Dockerfile", CURRENT);
  const fixed = await report();
  assert.equal(fixed.counts.confirmedFixes, 1);
  assert.equal(fixed.counts.remaining, 0);
  assert.equal(fixed.status, "open");

  assert.equal(await end(), 0);
  assert.equal((await report()).status, "closed");

  await edit("notes.txt", "resumed\n");
  assert.equal((await report()).status, "open");

  // Neither the events nor the pending markers hold a path.
  assert.ok(!JSON.stringify(await readEvents(root, { env })).includes("Dockerfile"));
  assert.ok(!(await readdir(join(memoryDirectory(root, env), "pending"))).join().includes("Dockerfile"));
});

test("a rule rejected in two files is fixed only when both are clean", async (t) => {
  const { edit, report } = await project(t);
  await edit("Dockerfile", OLD);
  await edit("app.Dockerfile", OLD);
  await edit("Dockerfile", CURRENT);
  assert.equal((await report()).counts.confirmedFixes, 0);
  await edit("app.Dockerfile", CURRENT);
  assert.equal((await report()).counts.confirmedFixes, 1);
});

test("a write refused before it happened is fixed by a clean scan of that file", async (t) => {
  const { env, edit, report, payload } = await project(t);
  const refused = payload("Dockerfile", { hook_event_name: "PreToolUse" });
  const input = JSON.parse(refused) as { tool_input: Record<string, unknown> };
  input.tool_input.content = OLD;
  assert.equal((await hookResponse(["claude-code"], JSON.stringify(input), { env })).exitCode, 2);
  assert.equal((await report()).counts.remaining, 1);
  await edit("Dockerfile", CURRENT);
  assert.equal((await report()).counts.confirmedFixes, 1);
});

test("a session end that cannot be read records nothing and still succeeds", async (t) => {
  const { env, report } = await project(t);
  assert.equal(await runHook(["session-end", "claude-code"], { env, stdin: async () => "not json" }), 0);
  assert.equal(
    await runHook(["session-end", "claude-code"], {
      env,
      stdin: async () => {
        throw new Error("closed");
      },
    }),
    0,
  );
  assert.equal((await report()).status, "no-events");
});
