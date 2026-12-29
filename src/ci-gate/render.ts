import { mkdir, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { renderCodeQuality } from "../reporters.js";
import type { CiGateDecision } from "./contracts.js";
import type { GateResult } from "./index.js";

const guidance: Readonly<Record<string, string>> = {
  "base-unavailable": "Ensure the base commit is available in the checkout, or opt in to bounded history fetching.",
  "head-unavailable": "Check out the event head, or opt in to bounded history fetching.",
  "missing-or-invalid-base": "Provide the full base commit SHA for the comparison.",
  "missing-or-invalid-head": "Provide the full head commit SHA for the comparison.",
  "protect-requires-base": "Use a commit pair to evaluate Protect.",
};

export function renderCiSummary(decision: CiGateDecision): string {
  const { introduced, existing, resolved } = decision.findings;
  const event = decision.event;
  const detail = guidance[decision.reason];
  return [
    "## Offing CI decision",
    "",
    `**${decision.status}** · ${decision.reason} · ${decision.policy.mode} · exit ${decision.exitCode}`,
    ...(detail ? ["", detail] : []),
    ...(event ? ["", `Scope: ${event.provider} / ${event.event} / ${event.comparison}.`] : []),
    "",
    `${introduced.length} introduced, ${existing.length} existing, ${resolved.length} resolved.`,
    "",
  ].join("\n");
}

export function renderCiDecision(decision: CiGateDecision): string {
  return JSON.stringify(decision, null, 2) + "\n";
}

export async function writeCiReport(path: string, content: string): Promise<string> {
  const target = resolve(path);
  await mkdir(dirname(target), { recursive: true });
  await writeFile(target, content, "utf8");
  return target;
}

export async function writeCiCodeQuality(path: string, result: GateResult): Promise<void> {
  if (result.report) await writeCiReport(path, renderCodeQuality(result.report) + "\n");
}
