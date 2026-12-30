import { createHash } from "node:crypto";
import { parseDocument, isScalar, isSeq, stringify } from "yaml";
import type { InstallationMode, SharedWorkflow } from "./contracts.js";
import { workflowPath } from "../fleet/rollout/topology.js";
import { validRepositoryPath } from "../fleet/remote.js";

const checkout = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1";
const offing = "velella-sh/offing@d2b8f705353ef7b9d64d9c03c4b43c4c8c9009cf";
const queuedOffing = "velella-sh/offing@9ac649e311e94d4cbd98b57cc5e4aa6990a91973";
const ownership = /^# Offing managed workflow v1 ([a-f\d]{64})\n/u;
const permissions = { contents: "read" };

export function digest(body: string): string {
  return createHash("sha256").update(body).digest("hex");
}

export function intactManagedWorkflow(source: string): boolean {
  const marker = ownership.exec(source);
  return marker !== null && digest(source.slice(marker[0].length)) === marker[1];
}

export function sharedWorkflowRef({ repository, commit, path }: SharedWorkflow): string {
  if (
    !validRepositoryPath(repository) ||
    repository.split("/").length !== 2 ||
    !workflowPath.test(path) ||
    !/^[a-f\d]{40}$/u.test(commit)
  ) {
    throw new Error("Shared workflow requires an owner/repository, workflow path and GitHub commit SHA.");
  }
  return `${repository}/${path}@${commit}`;
}

function inputsFor(level: InstallationMode) {
  return { mode: level === "enforce" ? "scan" : "diff", "fail-on-severity": level === "observe" ? "none" : "high" };
}

/** One step for an existing job. Diff modes only have a base on pull requests, so they skip other events. */
export function offingStep(level: InstallationMode, scope: Record<string, unknown>): string {
  const guard = level === "enforce" ? {} : { if: "github.event_name == 'pull_request'" };
  const step = { uses: offing, ...guard, with: { ...scope, ...inputsFor(level) } };
  return stringify([step]).replace(offing, `${offing} # v0.1.7`);
}

export function renderInstallation(
  level: InstallationMode,
  scope: { baseline?: string; paths?: string; path?: string } = {},
  template?: SharedWorkflow,
  mergeQueue = false,
): string {
  const full = level === "enforce";
  const inputs =
    mergeQueue && !full
      ? { ...scope, mode: "ci", "ci-mode": level, "fail-on-severity": level === "observe" ? "none" : "high" }
      : { ...scope, ...inputsFor(level) };
  const job = template
    ? { uses: sharedWorkflowRef(template), permissions: { ...permissions }, with: inputs }
    : {
        "runs-on": "ubuntu-latest",
        "timeout-minutes": 15,
        steps: [
          { uses: checkout, with: { "persist-credentials": false, "fetch-depth": full ? 1 : 0 } },
          { uses: mergeQueue ? queuedOffing : offing, with: inputs },
        ],
      };
  const events = mergeQueue ? ["pull_request", "merge_group"] : ["pull_request"];
  const yaml = stringify({ name: "Offing", on: events, permissions, jobs: { lifecycle: job } });
  const body = template
    ? yaml
    : yaml
        .replace(checkout, `${checkout} # v7`)
        .replace(offing, `${offing} # v0.1.7`)
        .replace(queuedOffing, `${queuedOffing} # v0.1.8`);
  return `# Offing managed workflow v1 ${digest(body)}\n${body}`;
}

export function managedMergeQueue(source: string): boolean {
  const events = parseDocument(source).get("on", true);
  return isSeq(events) && events.items.some((event) => isScalar(event) && event.value === "merge_group");
}
