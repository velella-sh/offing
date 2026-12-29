import assert from "node:assert/strict";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { AGENT_EVENT_SCHEMA_VERSION, digest } from "../src/agent-memory/events.js";
import { appendEvent, enableMemory, projectId, readEvents } from "../src/agent-memory/store.js";
import { currentVerdicts, suggestions, type RuleVerdict } from "../src/agent-memory/suggestions.js";
import { bundledRules } from "../src/ebb-data.js";

test("recurrence needs two sessions and an unchanged verdict", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-memory-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const env = { OFFING_DATA_DIR: join(root, "data") };
  const now = new Date("2026-12-29T12:00:00Z");
  await enableMemory(root, env);
  const add = (eventId: string, sessionId: string) =>
    appendEvent(
      root,
      {
        schemaVersion: AGENT_EVENT_SCHEMA_VERSION,
        eventId,
        sessionId,
        projectId: projectId(root),
        action: "edit",
        outcome: "rejected",
        dependency: { ruleId: "rule.a", verdict: digest("then") },
        at: now.toISOString(),
        dataVersion: "bundled",
      },
      { env, now },
    );
  const answer = (verdict?: string) => async () =>
    new Map<string, RuleVerdict>(verdict ? [["rule.a", { verdict, title: "Rule A" }]] : []);
  const found = async (verdict?: string) =>
    (await suggestions(root, { env, now, verdicts: answer(verdict) })).suggestions;

  await add("1", "s1");
  await add("1", "s1");
  await add("2", "s1");
  assert.deepEqual(await found(digest("then")), []);
  await add("3", "s2");
  assert.deepEqual(await found(digest("then")), [{ ruleId: "rule.a", sessions: 2, title: "Rule A" }]);
  assert.deepEqual(await found(digest("now")), []);
  assert.deepEqual(await found(undefined), []);
  assert.equal((await readEvents(root, { env, now })).events.length, 3);
});

test("verdicts come from the bundled Ebb data", async () => {
  const [rule] = await bundledRules();
  assert.ok(rule);
  const verdicts = await currentVerdicts([rule.id, "no.such.rule"]);
  assert.deepEqual([...verdicts.keys()], [rule.id]);
});
