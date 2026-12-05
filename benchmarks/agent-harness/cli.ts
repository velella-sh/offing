import { readFile } from "node:fs/promises";
import { parseArgs } from "node:util";
import { loadStalenessTasksAsync } from "../agent-staleness/score.js";
import { checkoutCommit, planSchema } from "./contract.js";
import { privatePath, readHoldout } from "./holdout.js";
import { runRecordedExperiment } from "./replay.js";
import { withTaskSandbox, type TaskSandbox } from "./sandbox.js";
import { rescoreRecordedOutputs } from "./score.js";

export async function runRecordedCli(args: readonly string[]): Promise<number> {
  const { values } = parseArgs({
    args: [...args],
    options: {
      "replay-plan": { type: "string" },
      recordings: { type: "string" },
      output: { type: "string" },
      rescore: { type: "string", multiple: true },
      "static-replay": { type: "boolean" },
      holdout: { type: "string" },
    },
  });
  const offingCommit = checkoutCommit();
  const { tasks } = await loadStalenessTasksAsync();
  if (values.rescore && Object.keys(values).length === 1) {
    const results = await rescoreRecordedOutputs(values.rescore, tasks, offingCommit);
    process.stdout.write(JSON.stringify(results, null, 2) + "\n");
    return 0;
  }
  if (!values.rescore && values["replay-plan"] && values.recordings && values.output) {
    const [planPath, recordings, holdoutPath] = values.holdout
      ? await Promise.all([
          privatePath(values["replay-plan"]),
          privatePath(values.recordings),
          privatePath(values.holdout),
        ])
      : ([values["replay-plan"], values.recordings, undefined] as const);
    const plan = planSchema.parse(JSON.parse(await readFile(planPath, "utf8")));
    const holdout = holdoutPath ? await readHoldout(holdoutPath) : undefined;
    const output = values.output;
    const run = (sandbox?: TaskSandbox) =>
      runRecordedExperiment({
        plan,
        tasks,
        recordings,
        output,
        offingCommit,
        holdout,
        ...(sandbox ? { sandbox } : {}),
      });
    const outputs = values["static-replay"] ? await run() : await withTaskSandbox(run);
    const mode = values["static-replay"] ? "static replay" : "isolated replay";
    process.stdout.write(`Recorded ${outputs.length} ${mode} attempts.\n`);
    return 0;
  }
  throw new Error(
    "Use --replay-plan <file> --recordings <directory> --output <new-directory> [--holdout <file>] [--static-replay], or --rescore <directory>.",
  );
}
