import { readFileSync } from "node:fs";

import { AGENT_EVENT_SCHEMA_VERSION, type AgentEvent } from "../src/agent-memory/events.js";

type Row = Pick<AgentEvent, "eventId" | "sessionId" | "changeId" | "outcome" | "at"> & {
  action?: AgentEvent["action"];
  rule?: string;
};

/** The two concurrent sessions of `agent-session-report-05a/events.json`, bound to one project. */
export function fixtureEvents(projectId: string): AgentEvent[] {
  const rows = JSON.parse(readFileSync("tests/fixtures/agent-session-report-05a/events.json", "utf8")) as Row[];
  return rows.map(({ action = "edit", rule, ...row }) => ({
    ...row,
    schemaVersion: AGENT_EVENT_SCHEMA_VERSION,
    projectId,
    action,
    dataVersion: "bundled",
    ...(rule === undefined ? {} : { dependency: { ruleId: rule } }),
  }));
}
