import { getActiveData } from "../ebb-data.js";
import { digest, isRecord, type AgentDependency, type AgentEvent } from "./events.js";
import { readEvents, type StoreOptions } from "./store.js";

/** How many independent sessions must hit the same rule before it is worth a suggestion. */
export const MIN_SESSIONS = 2;

/** The Ebb registries that hold lifecycle rules. */
const REGISTRIES = (
  "ai-models android ci-images container cpp dart database deno distro dotnet elixir github-actions go haskell " +
  "helm-charts infrastructure java kubernetes nodejs npm php python ruby rust scala serverless shell swift terraform"
).split(" ");

/** What Ebb currently says about one rule. */
export interface RuleVerdict {
  verdict: string;
  title: string;
  replacement?: string;
  source?: string;
}

interface Rule {
  id: string;
  title: string;
  event?: unknown;
  vers?: string;
  severity?: string;
  replacement?: string;
  deadline?: string;
  sources?: { url?: string }[];
}

const isRule = (value: unknown): value is Rule =>
  isRecord(value) && typeof value.id === "string" && typeof value.title === "string";

/** The current rules for `ruleIds`; a rule Ebb no longer holds is simply absent. */
export async function currentVerdicts(ruleIds: readonly string[]): Promise<Map<string, RuleVerdict>> {
  const found = new Map<string, RuleVerdict>();
  const wanted = new Set(ruleIds);
  const data = await getActiveData();
  for (const name of REGISTRIES) {
    if (found.size === wanted.size) break;
    const registry = await data.read(`registry/${name}.json`).catch(() => undefined);
    const rules: unknown[] = isRecord(registry) && Array.isArray(registry.rules) ? registry.rules : [];
    for (const rule of rules.filter(isRule)) {
      if (!wanted.has(rule.id)) continue;
      const source = rule.sources?.[0]?.url;
      found.set(rule.id, {
        verdict: digest(JSON.stringify([rule.event, rule.vers, rule.severity, rule.replacement, rule.deadline])),
        title: rule.title,
        ...(rule.replacement === undefined ? {} : { replacement: rule.replacement }),
        ...(source === undefined ? {} : { source }),
      });
    }
  }
  return found;
}

export interface Suggestion extends Omit<RuleVerdict, "verdict"> {
  ruleId: string;
  sessions: number;
}

export interface SuggestOptions extends StoreOptions {
  readonly verdicts?: typeof currentVerdicts;
}

/**
 * Rules rejected in independent sessions whose Ebb verdict is still the one recorded. A changed or missing
 * verdict drops the record, so a stale suggestion never comes back. This only reads.
 */
export async function suggestions(
  root: string,
  options: SuggestOptions = {},
): Promise<{ suggestions: Suggestion[]; malformed: number }> {
  const { events, malformed } = await readEvents(root, options);
  const rejected = events.filter(
    (event): event is AgentEvent & { dependency: AgentDependency } => event.outcome === "rejected",
  );
  if (rejected.length === 0) return { suggestions: [], malformed };
  const current = await (options.verdicts ?? currentVerdicts)(rejected.map((event) => event.dependency.ruleId));
  const sessions = new Map<string, Set<string>>();
  for (const { dependency, sessionId } of rejected) {
    if (current.get(dependency.ruleId)?.verdict !== dependency.verdict) continue;
    sessions.set(dependency.ruleId, (sessions.get(dependency.ruleId) ?? new Set()).add(sessionId));
  }
  const result: Suggestion[] = [];
  for (const [ruleId, seen] of sessions) {
    const rule = current.get(ruleId);
    if (!rule || seen.size < MIN_SESSIONS) continue;
    result.push({
      ruleId,
      sessions: seen.size,
      title: rule.title,
      ...(rule.replacement === undefined ? {} : { replacement: rule.replacement }),
      ...(rule.source === undefined ? {} : { source: rule.source }),
    });
  }
  result.sort((a, b) => a.ruleId.localeCompare(b.ruleId));
  return { suggestions: result, malformed };
}
