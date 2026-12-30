import { githubRefs } from "../ci-gate/github.js";

export interface PullComparison {
  base: string;
  head: string;
}

export type MergeRefs =
  | { kind: "pull-request"; source: PullComparison; destination: string; result: string; fork: boolean }
  | { kind: "merge-group"; destination: string; result: string }
  | { kind: "unknown"; reason: "unsupported-event" | "invalid-ref" | "missing-comparison-base" | "missing-result" };

export function immutableCommit(value: unknown): value is string {
  return typeof value === "string" && /^(?:[a-f0-9]{40}|[a-f0-9]{64})$/i.test(value) && !/^0+$/.test(value);
}

/** Provider result is the event-bound GitHub SHA, never the current value of a moving merge ref. */
export function mergeEventRefs(
  event: "pull_request" | "pull_request_target" | "merge_group",
  payload: unknown,
  options: { comparisonBase?: string; result?: string } = {},
): MergeRefs {
  const refs = githubRefs(event, payload);
  if (!immutableCommit(refs.base) || !immutableCommit(refs.head)) return { kind: "unknown", reason: "invalid-ref" };
  const destination = refs.base.toLowerCase();
  if (event === "merge_group") return { kind: "merge-group", destination, result: refs.head.toLowerCase() };
  if (!immutableCommit(options.comparisonBase)) return { kind: "unknown", reason: "missing-comparison-base" };
  if (!immutableCommit(options.result)) return { kind: "unknown", reason: "missing-result" };
  return {
    kind: "pull-request",
    source: { base: options.comparisonBase.toLowerCase(), head: refs.head.toLowerCase() },
    destination,
    result: options.result.toLowerCase(),
    fork: refs.event === "fork-pull-request",
  };
}
