import { git } from "../diff.js";
import { githubRefs } from "../ci-gate/github.js";
import { immutableCommit, mergeEventRefs } from "../merge-result-review/refs.js";
import { inspectUpgradeRefs } from "../upgrade-completeness/render.js";
import type { UpgradeOccurrence } from "../upgrade-completeness/scope.js";
import { companionPatch } from "./patch.js";
import { renderCompanion } from "./summary.js";

const unavailable = "\n\n### Dependency upgrade verification\n\nComparison evidence unavailable.\n";

function originalBase(root: string, base: string, head: string): string {
  const comparison = git(root, ["merge-base", "--all", base, head]).toString().trim();
  if (!immutableCommit(comparison)) throw new Error("Missing unique comparison base");
  return comparison;
}

export async function companionActionSummary(root: string, env: NodeJS.ProcessEnv, payload: unknown): Promise<string> {
  const { GITHUB_EVENT_NAME: event, GITHUB_SHA: result } = env;
  if (event !== "pull_request" && event !== "pull_request_target" && event !== "merge_group") return unavailable;
  const refs = githubRefs(event, payload);
  if (!immutableCommit(refs.base) || !immutableCommit(refs.head)) return unavailable;
  try {
    const base = event === "merge_group" ? refs.base : originalBase(root, refs.base, refs.head);
    const merge = mergeEventRefs(event, payload, { comparisonBase: base, ...(result ? { result } : {}) });
    let exceptions: readonly UpgradeOccurrence[] = [];
    const report = await inspectUpgradeRefs({
      root,
      base,
      head: refs.head,
      merge,
      onExceptions: (entries) => {
        exceptions = entries;
      },
    });
    const patch =
      report.merge?.status === "reviewed" && report.merge.attribution === "pull-request"
        ? await companionPatch(root, report.head, report.groups)
        : undefined;
    return renderCompanion(report, { exceptions, ...(patch ? { patch } : {}) });
  } catch {
    return unavailable;
  }
}
