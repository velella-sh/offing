import { digest } from "../agent-memory/events.js";

export const sessionLabel = (sessionId: string): string => digest(sessionId).slice(0, 12);

/**
 * Keeps a rule ID or data version only when it has the shape of a public one. Anything that could be a path, an
 * address, or a name becomes a digest, which still counts as its own value.
 */
export function publicToken(value: string): string {
  return /^[a-z0-9][a-z0-9.+-]{0,199}$/i.test(value) ? value : `redacted-${digest(value).slice(0, 12)}`;
}
