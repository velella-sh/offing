import assert from "node:assert/strict";
import { test } from "node:test";

import { digest } from "../src/agent-memory/events.js";
import { aggregateSession } from "../src/session-report/aggregate.js";
import { fixtureEvents } from "./agent-session-report-fixture.js";

const projectId = digest("project");
const events = fixtureEvents(projectId);
const report = (sessionId: string, input: readonly unknown[] = events) =>
  aggregateSession({ projectId, sessionId, events: input });

test("concurrent sessions do not mix, and only a later named pass counts as a fix", () => {
  const a = report("a");
  assert.equal(a.status, "closed");
  assert.deepEqual(a.counts, { preventions: 2, suggestions: 0, confirmedFixes: 1, remaining: 1 });
  assert.deepEqual(a.checks, { passed: 2, rejected: 2, noData: 0, unsupported: 0, error: 0 });
  assert.deepEqual(a.coverage, { events: 5, duplicates: 1, unattributed: 1, malformed: 0 });

  const b = report("b");
  assert.equal(b.status, "open");
  assert.deepEqual(b.counts, { preventions: 1, suggestions: 0, confirmedFixes: 0, remaining: 1 });
  assert.deepEqual(report("a", [...events].reverse()), a);
});

test("other projects, unknown sessions and malformed records stay out of the counts", () => {
  assert.equal(report("a", fixtureEvents(digest("other"))).status, "no-events");
  assert.equal(report("missing").status, "no-events");
  assert.equal(report("a", [...events, { sessionId: "a" }, null]).coverage.malformed, 2);
});
