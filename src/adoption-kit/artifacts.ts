import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { WorkflowEdit } from "../ci-adoption/files.js";
import { attachReplay } from "./replay.js";
import type { AdoptionProposal } from "./contracts.js";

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

export async function writeProposal(output: string, proposal: AdoptionProposal, replay?: unknown): Promise<void> {
  const { provenance, decision, evidence, remotePullRequests } = proposal;
  const evidenceFromReplay = replay === undefined ? undefined : attachReplay(replay, provenance);
  const files =
    decision.status === "ready" && evidence
      ? {
          "workflow.patch": decision.edits.map(patch).join(""),
          "findings.md": `# Offing lifecycle evidence\n\n${provenanceText(proposal)}\n${json(evidence)}`,
          "benchmark.json": json(
            evidenceFromReplay
              ? { provenance, status: "recorded", replayBenchmark: evidenceFromReplay }
              : { provenance, status: "no-data", reason: "No replay evidence was supplied." },
          ),
          "validation.json": json({
            provenance,
            status: "ready",
            verification: "static",
            nativeExecution: "unverified",
            remotePullRequests,
          }),
          "pull-request.md": `# Add Offing in Observe mode\n\n${provenanceText(proposal)}\nReview the workflow patch and findings before submitting it.\n`,
        }
      : { "decision.json": json({ provenance, decision, remotePullRequests }) };
  await mkdir(output);
  for (const [file, contents] of Object.entries(files)) {
    await writeFile(join(output, file), contents, { flag: "wx" });
  }
}
