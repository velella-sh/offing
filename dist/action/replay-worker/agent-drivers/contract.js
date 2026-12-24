import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
export const unknownUsage = { inputTokens: null, outputTokens: null, costUsd: null };
export function makeResult(driver, output, filesTouched = [], usage = { ...unknownUsage }, turns = null) {
    const status = output.timedOut ? "timed-out" : output.exitCode === 0 ? "completed" : "failed";
    return {
        schemaVersion: "offing.agent-run.v1",
        status,
        summary: status === "completed" ? "Agent finished." : "Agent did not complete the task.",
        filesTouched,
        turns,
        usage,
        driver,
    };
}
export async function withRunFiles(input, run) {
    const folder = await mkdtemp(join(tmpdir(), "offing-agent-"));
    const promptFile = join(folder, "prompt.md");
    const resultFile = join(folder, "result.json");
    try {
        await writeFile(promptFile, input.prompt, "utf8");
        return await run({
            promptFile,
            resultFile,
            env: {
                OFFING_PROMPT_FILE: promptFile,
                OFFING_MIGRATION_PROMPT_FILE: promptFile,
                OFFING_WORKTREE: input.worktreePath,
                OFFING_ALLOWED_PATHS: JSON.stringify(input.allowedPaths ?? []),
                OFFING_TIMEOUT_SECONDS: String(Math.ceil(input.timeoutMs / 1000)),
                OFFING_RESULT_FILE: resultFile,
            },
        });
    }
    finally {
        await rm(folder, { recursive: true, force: true });
    }
}
