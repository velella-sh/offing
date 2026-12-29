import { getActiveData } from "../ebb-data.js";
import type { Finding } from "../domain.js";
import { AGENT_EVENT_SCHEMA_VERSION, digest, isRecord, type AgentEvent, type AgentOutcome } from "./events.js";
import { settleRejections, type HookScan } from "./pending.js";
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
  /** Absent before a write and when no scan finished; only a finished scan can show a fix. */
  readonly scan?: HookScan;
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

const eventBase = async (root: string, options: StoreOptions) =>
  ({
    schemaVersion: AGENT_EVENT_SCHEMA_VERSION,
    projectId: projectId(root),
    at: (options.now ?? new Date()).toISOString(),
    dataVersion: (await getActiveData()).info.version,
  }) as const;

/** Records that a host's session ended, for an opted-in project. */
export async function recordSessionEnd(payload: unknown, root: string, options: StoreOptions = {}): Promise<void> {
  const ids = correlation(payload);
  if (!ids || !(await isMemoryEnabled(root, options.env ?? process.env))) return;
  const base = await eventBase(root, options);
  const eventId = digest(ids.sessionId, "session-end", base.at);
  await appendEvent(root, { ...base, eventId, sessionId: ids.sessionId, action: "session-end" }, options);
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
  const fixed = await settleRejections(observed.root, ids.sessionId, observed.findings ?? [], observed.scan, options);
  const base = { ...(await eventBase(observed.root, options)), ...ids, action: "edit" } as const;
  const events: AgentEvent[] = ruleIds.map((ruleId) => {
    const verdict = verdicts.get(ruleId)?.verdict;
    return {
      ...base,
      eventId: digest(ids.sessionId, ids.changeId, ruleId),
      outcome: "rejected",
      dependency: { ruleId, ...(verdict === undefined ? {} : { verdict }) },
    };
  });
  for (const ruleId of fixed) {
    const eventId = digest(ids.sessionId, ids.changeId, ruleId, "passed");
    events.push({ ...base, eventId, outcome: "passed", dependency: { ruleId } });
  }
  if (events.length === 0)
    events.push({ ...base, eventId: digest(ids.sessionId, ids.changeId), outcome: observed.outcome });
  for (const event of events) await appendEvent(observed.root, event, options);
}
