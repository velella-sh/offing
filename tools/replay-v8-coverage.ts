// Feed every shard's raw V8 ranges to a single Node coverage reporter. Separate LCOV reports
// assign separate branch IDs, so adding their counts would corrupt branch coverage.
import { spawnSync } from "node:child_process";
import { copyFileSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
const replayDirectories = process.env.OFFING_COVERAGE_REPLAY_DIRECTORIES;

const distModule = async <Module>(name: string): Promise<Module> => {
  const loaded: unknown = await import(`../dist/tools/${name}.js`);
  // eslint-disable-next-line @typescript-eslint/no-unsafe-type-assertion -- each caller names the source module this compiled file is built from
  return loaded as Module;
};

if (replayDirectories) {
  // Node's test runner sets its own raw coverage directory for the worker. Use
  // unique names here because process IDs and timestamps can repeat across runners.
  const destination = process.env.NODE_V8_COVERAGE;
  if (destination === undefined) throw new Error("NODE_V8_COVERAGE is not set");
  let index = 0;
  const directories: unknown = JSON.parse(replayDirectories);
  if (!Array.isArray(directories) || !directories.every((entry) => typeof entry === "string")) {
    throw new Error("The replay directories must be a JSON array of strings");
  }
  for (const directory of directories) {
    const reports = readdirSync(directory).filter((file) => file.startsWith("coverage-") && file.endsWith(".json"));
    if (reports.length === 0) throw new Error(`No raw V8 coverage in ${directory}`);
    for (const file of reports) {
      copyFileSync(join(directory, file), join(destination, `coverage-${index++}-1000000000000-0.json`));
    }
  }
} else {
  const { COVERAGE_EXCLUDES, COVERAGE_LCOV_PATH } =
    await distModule<typeof import("./check-pipeline.ts")>("check-pipeline");
  const { evaluateTestTimeBudget, formatTestTimeBudgetViolation, parseTestTimeBudget } =
    await distModule<typeof import("./run-tests-timing.ts")>("run-tests-timing");
  const { TIME_BUDGET_PATH } = await import("./run-tests.ts");
  const shards = process.argv.slice(2);
  if (shards.length === 0) throw new Error("Provide the directories of the raw V8 coverage shards");
  const timings = shards.flatMap((directory): { file: string; durationMs: number }[] => {
    const shard: unknown = JSON.parse(readFileSync(join(directory, "test-times.json"), "utf8"));
    // eslint-disable-next-line @typescript-eslint/no-unsafe-type-assertion -- the shard's own timing report, written by tools/run-tests.ts
    return Array.isArray(shard) ? (shard as { file: string; durationMs: number }[]) : [];
  });
  const budget = parseTestTimeBudget(readFileSync(TIME_BUDGET_PATH, "utf8"));
  const violations = evaluateTestTimeBudget(timings, budget);
  if (violations.length) throw new Error(violations.map(formatTestTimeBudgetViolation).join("\n"));
  const args = [
    "--test",
    "--experimental-test-coverage",
    ...COVERAGE_EXCLUDES.map((glob) => `--test-coverage-exclude=${glob}`),
    "--test-coverage-exclude=tools/replay-v8-coverage.ts",
    "--test-reporter=lcov",
    `--test-reporter-destination=${COVERAGE_LCOV_PATH}`,
    import.meta.filename,
  ];
  const result = spawnSync(process.execPath, args, {
    env: { ...process.env, OFFING_COVERAGE_REPLAY_DIRECTORIES: JSON.stringify(shards) },
    stdio: "inherit",
  });
  if (result.error) throw result.error;
  process.exitCode = result.status ?? 1;
}
