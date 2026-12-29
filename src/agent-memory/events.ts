import { createHash } from "node:crypto";

/** Identifies the schema a recorded agent event conforms to (`schemas/agent-event.v1.schema.json`). */
export const AGENT_EVENT_SCHEMA_VERSION = "offing.agent-event.v1" as const;

export const agentOutcomes = ["rejected", "passed", "no-data", "unsupported", "error"] as const;
export type AgentOutcome = (typeof agentOutcomes)[number];

/** The lifecycle rule behind a rejection, and a digest of what Ebb said about it at that time. */
export interface AgentDependency {
  ruleId: string;
  verdict?: string;
}

/** One observed agent action in one project. It holds no path, source text, or transcript. */
export interface AgentEvent {
  schemaVersion: typeof AGENT_EVENT_SCHEMA_VERSION;
  eventId: string;
  projectId: string;
  sessionId: string;
  changeId?: string;
  action: "edit" | "session-end";
  dependency?: AgentDependency;
  at: string;
  outcome?: AgentOutcome;
  dataVersion: string;
}

export const digest = (...parts: string[]): string => createHash("sha256").update(JSON.stringify(parts)).digest("hex");

const ID = /^[\w.:@/-]{1,200}$/;
const HEX = /^[0-9a-f]{64}$/;
const KEYS = new Set(
  "schemaVersion eventId projectId sessionId changeId action dependency at outcome dataVersion".split(" "),
);

export function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

const matches = (value: unknown, pattern: RegExp): boolean => typeof value === "string" && pattern.test(value);

function validDependency(value: unknown): boolean {
  if (value === undefined) return true;
  if (!isRecord(value) || Object.keys(value).some((key) => key !== "ruleId" && key !== "verdict")) return false;
  return matches(value.ruleId, ID) && (value.verdict === undefined || matches(value.verdict, HEX));
}

/** An edit has an outcome, a rejection names its rule, and a session end has neither. */
function validAction(event: Record<string, unknown>): boolean {
  if (event.action === "session-end") return event.outcome === undefined && event.dependency === undefined;
  if (event.action !== "edit" || !agentOutcomes.some((outcome) => outcome === event.outcome)) return false;
  return event.outcome !== "rejected" || event.dependency !== undefined;
}

export function isAgentEvent(value: unknown): value is AgentEvent {
  if (!isRecord(value) || Object.keys(value).some((key) => !KEYS.has(key))) return false;
  return (
    value.schemaVersion === AGENT_EVENT_SCHEMA_VERSION &&
    [value.eventId, value.sessionId, value.dataVersion].every((field) => matches(field, ID)) &&
    matches(value.projectId, HEX) &&
    (value.changeId === undefined || matches(value.changeId, ID)) &&
    matches(value.at, /^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(\.\d+)?Z$/) &&
    validDependency(value.dependency) &&
    validAction(value)
  );
}
