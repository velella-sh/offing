import { getActiveData } from "../ebb-data.js";
import type { Finding } from "../domain.js";
import { AGENT_EVENT_SCHEMA_VERSION, digest, isRecord, type AgentEvent, type AgentOutcome } from "./events.js";
import { appendEvent, isMemoryEnabled, projectId, type StoreOptions } from "./store.js";
import { currentVerdicts } from "./suggestions.js";

export * from "./events.js";
export * from "./replay.js";
export * from "./store.js";
export * from "./suggestions.js";

/** What one hook run decided about one edit. */
export interface HookObservation {
  readonly root: string;
  readonly outcome: AgentOutcome;
  readonly findings?: readonly Finding[];
}

const text = (value: unknown): string | undefined =>
  typeof value === "string" && /^[\w.:@/-]{1,200}$/.test(value) ? value : undefined;

/** The session and change a host payload names; hosts spell the session differently. */
function correlation(payload: unknown): { sessionId: string; changeId: string } | undefined {
  const event = isRecord(payload) ? payload : {};
  const sessionId =
    text(event.session_id) ?? text(event.sessionId) ?? text(event.conversation_id) ?? text(event.taskId);
  if (sessionId === undefined) return undefined;
  return { sessionId, changeId: digest(text(event.tool_use_id) ?? JSON.stringify(payload)) };
}

/**
 * Records a hook outcome for an opted-in project. A payload without a session ID is not recorded, since it
 * cannot show recurrence across independent sessions.
 */
export async function recordHookOutcome(
  payload: unknown,
  observed: HookObservation,
  options: StoreOptions = {},
): Promise<void> {
  const env = options.env ?? process.env;
  const ids = correlation(payload);
  if (!ids || !(await isMemoryEnabled(observed.root, env))) return;
  const ruleIds = [...new Set((observed.findings ?? []).map((finding) => finding.ruleId))].sort();
  const verdicts = await currentVerdicts(ruleIds);
  const base = {
    schemaVersion: AGENT_EVENT_SCHEMA_VERSION,
    projectId: projectId(observed.root),
    ...ids,
    action: "edit",
    at: (options.now ?? new Date()).toISOString(),
    dataVersion: (await getActiveData()).info.version,
  } as const;
  const events: AgentEvent[] = ruleIds.map((ruleId) => {
    const verdict = verdicts.get(ruleId)?.verdict;
    return {
      ...base,
      eventId: digest(ids.sessionId, ids.changeId, ruleId),
      outcome: "rejected",
      dependency: { ruleId, ...(verdict === undefined ? {} : { verdict }) },
    };
  });
  if (events.length === 0)
    events.push({ ...base, eventId: digest(ids.sessionId, ids.changeId), outcome: observed.outcome });
  for (const event of events) await appendEvent(observed.root, event, options);
}
