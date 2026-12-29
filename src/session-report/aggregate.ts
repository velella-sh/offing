import { isAgentEvent, type AgentEvent, type AgentOutcome } from "../agent-memory/events.js";
import { SESSION_REPORT_SCHEMA_VERSION, type SessionReport, type SessionRule } from "./contracts.js";
import { publicToken, sessionLabel } from "./redact.js";

export interface SessionInput {
  readonly projectId: string;
  readonly sessionId: string;
  /** The reader's events, in any order and possibly repeated. */
  readonly events: readonly unknown[];
  /** Records the reader could not parse. */
  readonly malformed?: number;
  /** Rules the project's memory currently suggests. */
  readonly suggestedRules?: readonly string[];
}

const time = (event: AgentEvent): number => Date.parse(event.at);

/** This session's events, oldest first, one per event ID. */
function sessionEvents(input: SessionInput) {
  const valid = input.events.filter(isAgentEvent);
  const own = valid
    .filter((event) => event.projectId === input.projectId && event.sessionId === input.sessionId)
    .sort((a, b) => time(a) - time(b) || a.eventId.localeCompare(b.eventId));
  const unique = new Map<string, AgentEvent>();
  for (const event of own) if (!unique.has(event.eventId)) unique.set(event.eventId, event);
  return {
    events: [...unique.values()],
    duplicates: own.length - unique.size,
    malformed: (input.malformed ?? 0) + input.events.length - valid.length,
  };
}

/** A change with any rejection counts as rejected, however many events it produced. */
function checkCounts(events: readonly AgentEvent[]): SessionReport["checks"] {
  const changes = new Map<string, AgentOutcome>();
  for (const { action, changeId, eventId, outcome } of events) {
    if (action !== "edit" || outcome === undefined) continue;
    const key = changeId ?? eventId;
    if (changes.get(key) !== "rejected") changes.set(key, outcome);
  }
  const count = (wanted: AgentOutcome) => [...changes.values()].filter((outcome) => outcome === wanted).length;
  return {
    passed: count("passed"),
    rejected: count("rejected"),
    noData: count("no-data"),
    unsupported: count("unsupported"),
    error: count("error"),
  };
}

interface RuleState {
  changes: Set<string>;
  rejectedAt: number;
  fixed: boolean;
}

/** A rule is fixed only by a pass that names it and is strictly later than its last rejection. */
function ruleStates(events: readonly AgentEvent[]): Map<string, RuleState> {
  const rules = new Map<string, RuleState>();
  for (const event of events) {
    const ruleId = event.dependency?.ruleId;
    if (ruleId === undefined) continue;
    const state = rules.get(ruleId);
    if (event.outcome === "rejected") {
      const changes = (state?.changes ?? new Set<string>()).add(event.changeId ?? event.eventId);
      rules.set(ruleId, { changes, rejectedAt: time(event), fixed: false });
    } else if (event.outcome === "passed" && state && time(event) > state.rejectedAt) state.fixed = true;
  }
  return rules;
}

export function aggregateSession(input: SessionInput): SessionReport {
  const { events, duplicates, malformed } = sessionEvents(input);
  const suggested = new Set(input.suggestedRules);
  const rules: SessionRule[] = [...ruleStates(events)]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([ruleId, state]) => ({
      ruleId: publicToken(ruleId),
      rejections: state.changes.size,
      status: state.fixed ? "fixed" : "remaining",
      suggested: suggested.has(ruleId),
    }));
  // A resumed session records edits after its end, so only a trailing end closes it.
  const closed = events.at(-1)?.action === "session-end";
  return {
    schemaVersion: SESSION_REPORT_SCHEMA_VERSION,
    session: sessionLabel(input.sessionId),
    status: events.length === 0 ? "no-events" : closed ? "closed" : "open",
    coverage: {
      events: events.length,
      duplicates,
      unattributed: events.filter((event) => event.action === "edit" && !event.dependency).length,
      malformed,
    },
    checks: checkCounts(events),
    counts: {
      preventions: rules.reduce((total, rule) => total + rule.rejections, 0),
      suggestions: rules.filter((rule) => rule.suggested).length,
      confirmedFixes: rules.filter((rule) => rule.status === "fixed").length,
      remaining: rules.filter((rule) => rule.status === "remaining").length,
    },
    rules,
    dataVersions: [...new Set(events.map((event) => publicToken(event.dataVersion)))].sort(),
  };
}
