import { mkdir, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { WorkflowEdit } from "../ci-adoption/files.js";
import { attachReplay } from "./replay.js";
import type { AdoptionProposal } from "./contracts.js";
import { staticChecks } from "./validate.js";

export const proposalVersion = "offing.adoption-proposal.v1";

/** Every file a proposal can write. The first of each set identifies the directory as Offing output. */
const artifactNames = [
  "validation.json",
  "decision.json",
  "workflow.patch",
  "findings.md",
  "benchmark.json",
  "pull-request.md",
];

function json(value: unknown): string {
  return `${JSON.stringify(value, null, 2)}\n`;
}

function patch({ path, before, after }: WorkflowEdit): string {
  const prior = before?.trimEnd().split("\n") ?? [];
  const updated = after?.trimEnd().split("\n") ?? [];
  return [
    `diff --git a/${path} b/${path}`,
    ...(before === null ? ["new file mode 100644"] : []),
    `--- ${before === null ? "/dev/null" : `a/${path}`}`,
    `+++ ${after === null ? "/dev/null" : `b/${path}`}`,
    `@@ -${prior.length ? 1 : 0},${prior.length} +${updated.length ? 1 : 0},${updated.length} @@`,
    ...prior.map((line) => `-${line}`),
    ...updated.map((line) => `+${line}`),
    "",
  ].join("\n");
}

function provenanceText({ provenance: { base, engineVersion, ebbDataVersion } }: AdoptionProposal): string {
  return `Base \`${base}\`\n\nOffing \`${engineVersion}\` · Ebb \`${ebbDataVersion ?? "unknown"}\`\n`;
}

async function writtenByOffing(path: string): Promise<boolean> {
  try {
    const value: unknown = JSON.parse(await readFile(path, "utf8"));
    return (
      typeof value === "object" && value !== null && "schemaVersion" in value && value.schemaVersion === proposalVersion
    );
  } catch {
    return false;
  }
}

/** Removes an earlier proposal from a reused directory. Unrelated files stay. */
async function clearPreviousProposal(output: string): Promise<void> {
  await mkdir(output, { recursive: true });
  const present = new Set(await readdir(output));
  const stale = artifactNames.filter((name) => present.has(name));
  if (stale.length === 0) return;
  const markers = await Promise.all(
    ["validation.json", "decision.json"].map((name) => writtenByOffing(join(output, name))),
  );
  if (!markers.includes(true))
    throw new Error(
      `${output} has files named like proposal artifacts that Offing did not write: ${stale.join(", ")}.`,
    );
  await Promise.all(stale.map((name) => rm(join(output, name))));
}

export async function writeProposal(output: string, proposal: AdoptionProposal, replay?: unknown): Promise<void> {
  const { provenance, decision, evidence, remotePullRequests } = proposal;
  const attached = replay === undefined ? undefined : attachReplay(replay, provenance);
  const header = { schemaVersion: proposalVersion, provenance };
  const files: Record<string, string> =
    decision.status === "ready" && evidence
      ? {
          "validation.json": json({
            ...header,
            status: "ready",
            verification: "static",
            checks: staticChecks,
            policy: { mode: "observe", outcome: "report-only" },
            commandsExecuted: 0,
            nativeExecution: "unverified",
            remotePullRequests,
          }),
          "workflow.patch": decision.edits.map(patch).join(""),
          "findings.md": `# Offing lifecycle evidence\n\n${provenanceText(proposal)}\n${json(evidence)}`,
          "benchmark.json": json(
            attached
              ? { ...header, status: "present", replayBenchmark: attached }
              : { ...header, status: "absent", reason: "not-supplied" },
          ),
          "pull-request.md": `# Add Offing in Observe mode\n\n${provenanceText(proposal)}\nReview the workflow patch and findings before submitting it.\n`,
        }
      : { "decision.json": json({ ...header, decision, remotePullRequests }) };
  await clearPreviousProposal(output);
  for (const [file, contents] of Object.entries(files)) {
    await writeFile(join(output, file), contents, { flag: "wx" });
  }
}
