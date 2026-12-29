import assert from "node:assert/strict";
import { mkdtemp, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test, type TestContext } from "node:test";

import { AGENT_EVENT_SCHEMA_VERSION, digest, type AgentEvent } from "../src/agent-memory/events.js";
import { replayEvents } from "../src/agent-memory/replay.js";
import {
  appendEvent,
  clearMemory,
  enableMemory,
  memoryDirectory,
  projectId,
  readEvents,
} from "../src/agent-memory/store.js";

async function setup(t: TestContext) {
  const base = await mkdtemp(join(tmpdir(), "offing-memory-"));
  t.after(() => rm(base, { recursive: true, force: true }));
  const env = { OFFING_DATA_DIR: join(base, "data") };
  const first = await mkdtemp(join(base, "first-"));
  const second = await mkdtemp(join(base, "second-"));
  return { env, first, second, now: new Date("2026-12-29T12:00:00Z") };
}

const event = (root: string, id: string, at = "2026-12-29T10:00:00.000Z"): AgentEvent => ({
  schemaVersion: AGENT_EVENT_SCHEMA_VERSION,
  eventId: id,
  projectId: projectId(root),
  sessionId: "session-1",
  action: "edit",
  outcome: "rejected",
  dependency: { ruleId: "npm.package.example", verdict: digest("v") },
  at,
  dataVersion: "bundled",
});

test("without opt-in nothing is created", async (t) => {
  const { env, first } = await setup(t);
  assert.equal(await appendEvent(first, event(first, "a"), { env }), "disabled");
  await assert.rejects(readdir(memoryDirectory(first, env)), { code: "ENOENT" });
});

test("concurrent writers lose nothing, replays are stable, projects stay apart", async (t) => {
  const { env, first, second, now } = await setup(t);
  await enableMemory(first, env);
  await enableMemory(second, env);
  const events = Array.from({ length: 40 }, (_, index) => event(first, `e-${index}`));
  await Promise.all(events.map((entry) => appendEvent(first, entry, { env, now })));
  assert.deepEqual(await replayEvents(first, events, { env, now }), {
    added: 0,
    duplicate: 40,
    disabled: 0,
    invalid: 0,
  });
  assert.equal((await readEvents(first, { env, now })).events.length, 40);
  assert.equal((await readEvents(second, { env, now })).events.length, 0);
  assert.equal(await appendEvent(second, event(first, "x"), { env, now }), "invalid");
  await appendEvent(second, event(second, "y"), { env, now });
  assert.equal(await clearMemory(first, env), true);
  assert.equal((await readEvents(first, { env, now })).events.length, 0);
  assert.equal((await readEvents(second, { env, now })).events.length, 1);
});

test("expired events disappear and a damaged record is reported", async (t) => {
  const { env, first, now } = await setup(t);
  await enableMemory(first, env);
  await appendEvent(first, event(first, "old", "2026-11-01T00:00:00.000Z"), { env, now });
  await appendEvent(first, event(first, "new"), { env, now });
  await writeFile(join(memoryDirectory(first, env), "events", "broken.json"), "{");
  const read = await readEvents(first, { env, now });
  assert.deepEqual(
    read.events.map((entry) => entry.eventId),
    ["new"],
  );
  assert.equal(read.malformed, 1);
  const short = { ...env, OFFING_AGENT_MEMORY_DAYS: "0.01" };
  assert.equal((await readEvents(first, { env: short, now })).events.length, 0);
});
