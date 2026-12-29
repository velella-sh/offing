import { stat } from "node:fs/promises";

import { AgentFileError, updateSection } from "../agent-instructions.js";
import { agentFileName, updateAgentFile, type AgentFileName, type InitAgentsResult } from "../init-agents.js";
import { clearMemory, enableMemory, isMemoryEnabled, memoryDirectory } from "./store.js";
import { suggestions, type SuggestOptions, type Suggestion } from "./suggestions.js";

export const MEMORY_BEGIN = "<!-- offing-memory:begin -->";
export const MEMORY_END = "<!-- offing-memory:end -->";

export function memorySection(items: readonly Suggestion[]): string {
  const lines = items.map(
    ({ ruleId, sessions, title, replacement, source }) =>
      `- ${title} (\`${ruleId}\`, rejected in ${sessions} sessions).${replacement ? ` Use ${replacement} instead.` : ""}${source ? ` Evidence: ${source}` : ""}`,
  );
  return [MEMORY_BEGIN, "Offing rejected these more than once in this project:", "", ...lines, MEMORY_END].join("\n");
}

async function assertDirectory(root: string): Promise<void> {
  const info = await stat(root).catch(() => undefined);
  if (!info?.isDirectory()) throw new AgentFileError(`${root} is not a directory.`);
}

export async function enableAgentMemory(root: string, dryRun: boolean, env = process.env): Promise<string> {
  await assertDirectory(root);
  if (dryRun) return `Would enable agent memory in ${memoryDirectory(root, env)}.\n`;
  return `Enabled agent memory for this project in ${await enableMemory(root, env)}.\n`;
}

export async function clearAgentMemory(root: string, dryRun: boolean, env = process.env): Promise<string> {
  await assertDirectory(root);
  if (dryRun) return `Would delete agent memory in ${memoryDirectory(root, env)}.\n`;
  return (await clearMemory(root, env))
    ? "Cleared this project's agent memory and turned it off. Instruction files were not changed.\n"
    : "This project has no agent memory; nothing to clear.\n";
}

/**
 * Previews (or, with `dryRun: false`, writes) the managed memory block. With nothing current to suggest, an
 * earlier block is removed. Returns undefined when the project has not opted in.
 */
export async function memoryInstructions(
  options: { root: string; dryRun: boolean; file?: AgentFileName } & SuggestOptions,
): Promise<(InitAgentsResult & { suggestions: Suggestion[]; malformed: number }) | undefined> {
  if (!(await isMemoryEnabled(options.root, options.env))) return undefined;
  const found = await suggestions(options.root, options);
  const file = await agentFileName(options.root, options.file);
  const section = found.suggestions.length === 0 ? "" : memorySection(found.suggestions);
  const result = await updateAgentFile(options.root, file, {
    dryRun: options.dryRun,
    update: (existing) => updateSection(existing, section, MEMORY_BEGIN, MEMORY_END),
  });
  return { ...result, ...found };
}
