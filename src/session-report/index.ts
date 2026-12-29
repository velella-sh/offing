import { isMemoryEnabled, projectId, readEvents, type StoreOptions } from "../agent-memory/store.js";
import { suggestions } from "../agent-memory/suggestions.js";
import { aggregateSession } from "./aggregate.js";
import type { SessionReport } from "./contracts.js";

export { renderSessionReport, sessionFormats } from "./render.js";

/** The event schema's ID shape. */
export const isSessionId = (value: string): boolean => /^[\w.:@/-]{1,200}$/.test(value);

/** Reads one session from this project's opted-in memory; undefined when memory is off. Nothing is published. */
export async function sessionReport(
  root: string,
  sessionId: string,
  options: StoreOptions = {},
): Promise<SessionReport | undefined> {
  if (!(await isMemoryEnabled(root, options.env))) return undefined;
  const { events, malformed } = await readEvents(root, options);
  const suggested = await suggestions(root, options);
  return aggregateSession({
    projectId: projectId(root),
    sessionId,
    events,
    malformed,
    suggestedRules: suggested.suggestions.map((suggestion) => suggestion.ruleId),
  });
}
