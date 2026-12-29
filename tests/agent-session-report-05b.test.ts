import assert from "node:assert/strict";
import { test } from "node:test";

import { digest } from "../src/agent-memory/events.js";
import { aggregateSession } from "../src/session-report/aggregate.js";
import { renderSessionReport } from "../src/session-report/render.js";
import { fixtureEvents } from "./agent-session-report-fixture.js";

const projectId = digest("project");

test("all formats carry equal counts and no identity or path", () => {
  const sessionId = "alice@example.com";
  const [end, fix] = fixtureEvents(projectId);
  assert.ok(end && fix);
  const report = aggregateSession({
    projectId,
    sessionId,
    events: [{ ...fix, sessionId, dataVersion: "/Users/alice", outcome: "rejected" }],
  });
  const json = renderSessionReport(report, "json");
  const markdown = renderSessionReport(report, "markdown");
  const svg = renderSessionReport(report, "svg");
  for (const output of [json, markdown, svg]) assert.doesNotMatch(output, /alice|Users/);
  assert.match(json, /"remaining": 1/);
  assert.match(markdown, /\| Remaining findings \| 1 \|/);
  assert.match(svg, />Remaining findings: 1</);
  assert.match(markdown, /may be incomplete/);
});

test("markup in a rule ID is escaped even if it reaches a renderer", () => {
  const report = aggregateSession({ projectId, sessionId: "a", events: [] });
  report.rules = [{ ruleId: "<script>|x", rejections: 1, status: "remaining", suggested: true }];
  assert.doesNotMatch(renderSessionReport(report, "svg"), /<script>/i);
  assert.match(renderSessionReport(report, "markdown"), /\\<script\\>\\\|x/);
});
