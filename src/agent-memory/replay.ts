import { appendEvent, type StoreOptions } from "./store.js";
import type { AgentEvent } from "./events.js";

/** Replays a recorded event stream into one project's store and counts what happened to each event. */
export async function replayEvents(root: string, events: readonly AgentEvent[], options: StoreOptions = {}) {
  const counts = { added: 0, duplicate: 0, disabled: 0, invalid: 0 };
  for (const event of events) counts[await appendEvent(root, event, options)] += 1;
  return counts;
}
