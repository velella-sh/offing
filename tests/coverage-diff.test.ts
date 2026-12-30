import assert from "node:assert/strict";
import { mkdtemp, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { parse as parseYaml } from "yaml";

import { COVERAGE_ENV } from "../tools/check-pipeline.js";
import {
  compareCoverage,
  DEFAULT_THRESHOLD,
  main,
  normalizeCoveragePath,
  parseLcov,
  renderCoverageDiffSummary,
  renderCoverageDiffText,
  runCoverageDiff,
  sourcePathToCoveragePath,
} from "../tools/coverage-diff.js";

function lcovRecord(path: string, hit: number, found: number): string {
  return ["TN:", `SF:${path}`, `LH:${hit}`, `LF:${found}`, "end_of_record", ""].join("\n");
}

test("normalizes absolute LCOV paths down to dist/", () => {
  assert.equal(normalizeCoveragePath("/home/runner/work/offing/offing/dist/src/engine.js"), "dist/src/engine.js");
  assert.equal(normalizeCoveragePath("C:\\a\\offing\\dist\\src\\cli.js", "C:\\a\\offing"), "dist/src/cli.js");
  assert.equal(normalizeCoveragePath("./dist/src/cli.js"), "dist/src/cli.js");
});

test("maps changed src files onto the compiled coverage paths", () => {
  assert.equal(sourcePathToCoveragePath("src/engine.ts"), "dist/src/engine.js");
  assert.equal(sourcePathToCoveragePath("src/detectors/npm/index.ts"), "dist/src/detectors/npm/index.js");
  assert.equal(sourcePathToCoveragePath("src/foo.mts"), "dist/src/foo.js");
  assert.equal(sourcePathToCoveragePath("tools/coverage-diff.ts"), undefined);
  assert.equal(sourcePathToCoveragePath("tests/coverage-diff.test.ts"), undefined);
  assert.equal(sourcePathToCoveragePath("README.md"), undefined);
});

test("parses per-file line percentages from LCOV", () => {
  const report = parseLcov(lcovRecord("/repo/dist/src/engine.js", 90, 100) + lcovRecord("dist/src/cli.js", 1, 4));
  assert.equal(report.get("dist/src/engine.js")?.percent, 90);
  assert.equal(report.get("dist/src/cli.js")?.percent, 25);
});

test("fails when a changed file loses more than one percentage point", () => {
  const base = parseLcov(lcovRecord("dist/src/engine.js", 95, 100) + lcovRecord("dist/src/cli.js", 80, 100));
  const head = parseLcov(lcovRecord("dist/src/engine.js", 93, 100) + lcovRecord("dist/src/cli.js", 79, 100));
  const result = compareCoverage({
    base,
    head,
    changedFiles: ["src/engine.ts", "src/cli.ts", "README.md"],
  });
  assert.equal(result.threshold, DEFAULT_THRESHOLD);
  assert.equal(result.passed, false);
  assert.deepEqual(
    result.regressions.map((item) => [item.sourcePath, item.drop]),
    [["src/engine.ts", 2]],
  );
  assert.equal(result.compared.length, 2);
  assert.match(renderCoverageDiffText(result), /Coverage diff failed/);
  assert.match(renderCoverageDiffSummary(result), /src\/engine\.ts/);
});

test("passes when the drop is at most one percentage point", () => {
  const base = parseLcov(lcovRecord("dist/src/engine.js", 95, 100));
  const head = parseLcov(lcovRecord("dist/src/engine.js", 94, 100));
  const result = compareCoverage({ base, head, changedFiles: ["src/engine.ts"] });
  assert.equal(result.passed, true);
  assert.equal(result.regressions.length, 0);
  assert.equal(result.compared[0]?.drop, 1);
});

test("ignores pull requests that do not touch src/", () => {
  const base = parseLcov(lcovRecord("dist/src/engine.js", 95, 100));
  const head = parseLcov(lcovRecord("dist/src/engine.js", 10, 100));
  const result = compareCoverage({
    base,
    head,
    changedFiles: ["tools/coverage-diff.ts", ".github/workflows/ci.yml", "tests/coverage-diff.test.ts"],
  });
  assert.equal(result.passed, true);
  assert.equal(result.compared.length, 0);
  assert.match(renderCoverageDiffText(result), /No changed src\/ file/);
});

test("skips new src files that have no base coverage", () => {
  const base = parseLcov(lcovRecord("dist/src/engine.js", 95, 100));
  const head = parseLcov(lcovRecord("dist/src/engine.js", 95, 100) + lcovRecord("dist/src/new-file.js", 0, 10));
  const result = compareCoverage({ base, head, changedFiles: ["src/new-file.ts"] });
  assert.equal(result.passed, true);
  assert.deepEqual(result.skipped, ["src/new-file.ts"]);
  assert.equal(result.compared.length, 0);
});

test("runCoverageDiff reads files and appends a summary", async () => {
  const directory = await mkdtemp(join(tmpdir(), "coverage-diff-"));
  const basePath = join(directory, "base.lcov");
  const headPath = join(directory, "head.lcov");
  const summaryPath = join(directory, "summary.md");
  const changedPath = join(directory, "changed.txt");
  await writeFile(basePath, lcovRecord("dist/src/engine.js", 90, 100));
  await writeFile(headPath, lcovRecord("dist/src/engine.js", 80, 100));
  await writeFile(changedPath, "src/engine.ts\ntools/ignore.ts\n");
  await writeFile(summaryPath, "# prior\n");

  const result = await runCoverageDiff({
    basePath,
    headPath,
    changedFiles: ["src/engine.ts"],
    summaryPath,
  });
  assert.equal(result.passed, false);
  assert.match(await readFile(summaryPath, "utf8"), /# prior[\s\S]*Coverage diff/);

  const code = await main([
    "--base",
    basePath,
    "--head",
    headPath,
    "--changed-files",
    changedPath,
    "--summary",
    summaryPath,
  ]);
  assert.equal(code, 1);
});

test("the CI workflow replays raw pull-request coverage and gates a single report", async () => {
  const workflow = parseYaml(await readFile(".github/workflows/ci.yml", "utf8")) as {
    jobs: {
      check: {
        name?: string;
        if?: string;
        needs?: string;
        strategy?: { matrix?: Record<string, unknown> };
        steps: Array<Record<string, unknown>>;
        permissions?: Record<string, string>;
      };
      coverage: { name?: string; steps: Array<Record<string, unknown>>; needs?: unknown };
      "coverage-pr": { steps: Array<Record<string, unknown>>; needs: string };
      "hook-latency": { if?: string; needs?: string; steps: Array<Record<string, unknown>> };
      "coverage-record": {
        if?: string;
        needs?: string;
        "runs-on"?: string;
        strategy?: { matrix?: Record<string, unknown> };
        steps: Array<Record<string, unknown>>;
      };
      "check-cross-os": { steps: Array<Record<string, unknown>> };
      "coverage-badge": { needs: string[] };
      "ci-ok": { needs: string[] };
    };
  };
  const packageJson = JSON.parse(await readFile("package.json", "utf8")) as {
    scripts: Record<string, string>;
  };
  assert.match(packageJson.scripts["test:coverage"]!, /test-reporter=lcov/);
  assert.match(packageJson.scripts["test:coverage"]!, /lcov\.info/);
  // The pull-request step no longer needs its own suite run for the diff.
  assert.equal(packageJson.scripts["test:coverage:lcov"], undefined);

  assert.match(String(workflow.jobs.check.name), /shard/);
  // Only ordinary PRs use the two required Node 24 coverage shards in place of secondary check jobs.
  assert.deepEqual(workflow.jobs.check.strategy?.matrix, {
    os: ["ubuntu-latest"],
    node: "${{ fromJSON((github.event_name == 'schedule' || startsWith(github.event.pull_request.title, 'chore: release') || startsWith(github.event.head_commit.message, 'chore: release')) && '[24,22]' || '[24]') }}",
    shard: [0, 1, 2],
    pr_coverage:
      "${{ fromJSON(github.event_name == 'pull_request' && !startsWith(github.event.pull_request.title, 'chore: release') && '[true]' || '[false]') }}",
    exclude: [
      { node: 24, shard: 1, pr_coverage: true },
      { node: 24, shard: 2, pr_coverage: true },
    ],
  });

  const checkSteps = workflow.jobs.check.steps;
  const checkNamed = (pattern: RegExp): Record<string, unknown> | undefined =>
    checkSteps.find((step) => typeof step.name === "string" && pattern.test(step.name));

  const check = checkNamed(/^npm run check$/);
  assert.ok(check);
  const checkEnv = check.env as Record<string, string>;
  // Shards prove the suite; they do not collect coverage (V8 BRDA block ids are process-local).
  assert.equal(checkEnv[COVERAGE_ENV], undefined);
  assert.equal(checkEnv.OFFING_TEST_SHARD, "${{ matrix.shard }}");
  assert.equal(checkEnv.OFFING_TEST_SHARD_COUNT, "3");
  assert.equal(
    workflow.jobs["check-cross-os"].steps.some(
      (step) => (step.env as Record<string, string> | undefined)?.[COVERAGE_ENV] !== undefined,
    ),
    false,
  );

  const latencyJob = workflow.jobs["hook-latency"];
  assert.equal(latencyJob.needs, "changes");
  assert.equal(latencyJob.if, workflow.jobs.check.if);
  assert.ok(workflow.jobs["ci-ok"].needs.includes("hook-latency"));
  const latency = latencyJob.steps.find((step) => step.name === "Check warm agent hook latency");
  assert.ok(latency);
  assert.equal(checkEnv.OFFING_HOOK_LATENCY, "0");
  assert.equal(checkEnv.OFFING_CHECK_TESTS, "${{ matrix.pr_coverage && '0' || '1' }}");
  const suiteRuns = checkSteps.filter((step) => /test:coverage|run-tests\.ts|--test\b/.test(String(step.run ?? "")));
  assert.deepEqual(suiteRuns, [check]);
  assert.match(String(latency.run), /node tools\/run-tests\.ts dist\/tests\/agent-hooks-latency\.test\.js/);
  assert.match(
    String(check.run),
    /"\$GITHUB_EVENT_NAME" == pull_request && "\$OFFING_TEST_SHARD" != 0 && "\$OFFING_VERIFY_ACTION_BUNDLE" != 1/,
  );
  assert.match(String(check.run), /npm run build --silent\s+node tools\/run-tests\.ts\s+else\s+npm run check/);

  const record = workflow.jobs["coverage-record"];
  assert.equal(record.needs, "changes");
  assert.equal(record.needs, workflow.jobs.check.needs);
  assert.equal(
    workflow.jobs.check.if,
    "needs.changes.outputs.docs_only != 'true' && needs.changes.outputs.rust_only != 'true'",
  );
  assert.equal(record.if, `github.event_name == 'pull_request' && ${workflow.jobs.check.if}`);
  assert.equal(record["runs-on"], "ubuntu-latest");
  assert.deepEqual(record.strategy?.matrix?.shard, [0, 1, 2]);
  const recordSetup = record.steps.find((step) => step.uses === "$/.github/actions/setup");
  assert.deepEqual(recordSetup?.with, { "node-version": "24", cache: "npm" });
  const raw = record.steps.find((step) => step.name === "Record raw V8 coverage");
  assert.ok(raw);
  assert.match(String(raw.run), /run-tests\.ts/);
  const rawEnv = raw.env as Record<string, string>;
  assert.equal(rawEnv.OFFING_TEST_SHARD, "${{ matrix.shard }}");
  assert.equal(rawEnv.OFFING_TEST_SHARD_COUNT, "3");
  assert.ok(rawEnv.OFFING_TEST_COVERAGE_DIRECTORY);
  assert.equal(rawEnv.OFFING_AFFECTED_FILES, undefined);

  assert.equal(workflow.jobs.coverage.name, "coverage");
  assert.equal(workflow.jobs["coverage-pr"].needs, "coverage-record");
  assert.deepEqual(workflow.jobs["coverage-badge"].needs, ["check", "coverage"]);
  assert.ok(workflow.jobs["ci-ok"].needs.includes("check"));
  assert.ok(workflow.jobs["ci-ok"].needs.includes("coverage"));
  assert.ok(workflow.jobs["ci-ok"].needs.includes("coverage-record"));
  assert.ok(workflow.jobs["ci-ok"].needs.includes("coverage-pr"));
  const coverageSteps = workflow.jobs.coverage.steps;
  const coverageNamed = (pattern: RegExp): Record<string, unknown> | undefined =>
    coverageSteps.find((step) => typeof step.name === "string" && pattern.test(step.name));

  const prCoverageSteps = workflow.jobs["coverage-pr"].steps;
  const replay = prCoverageSteps.find(
    (step) => typeof step.name === "string" && /Replay raw V8 ranges/i.test(step.name),
  );
  assert.ok(replay);
  assert.match(String(replay.run), /replay-v8-coverage\.ts/);
  // Every recorded shard is replayed: a missing one would silently lower the measured coverage.
  assert.match(String(replay.run), /for shard in 0 1 2; do/);
  assert.match(String(replay.run), /offing-coverage-\{0,1,2\}/);

  const collect = coverageNamed(/Run the suite once with coverage/i);
  assert.ok(collect);
  assert.equal((collect.env as Record<string, string>)[COVERAGE_ENV], "1");
  assert.match(String(collect.run), /run-tests\.ts/);

  // The floors run on every pull request too, not only on pushes to main.
  const thresholds = coverageNamed(/coverage floors/i);
  assert.ok(thresholds);
  assert.ok(prCoverageSteps.includes(thresholds));
  assert.match(String(thresholds.run), /coverage-thresholds\.js --lcov lcov\.info/);
  assert.doesNotMatch(String(thresholds.run), /test:coverage/);

  const upload = coverageNamed(/Upload coverage LCOV/i);
  assert.ok(upload);
  assert.equal((upload.with as Record<string, unknown>).path, "lcov.info");

  const diff = coverageNamed(/Coverage diff/i);
  assert.ok(diff);
  assert.ok(prCoverageSteps.includes(diff));
  assert.match(String(diff.run), /coverage-diff\.js/);
  assert.match(String(diff.run), /--head lcov\.info/);
  // No overall total may fall below main's report.
  assert.match(String(diff.run), /coverage-thresholds\.js --lcov lcov\.info --baseline /);
  assert.doesNotMatch(String(diff.run), /test:coverage/);
  assert.match(String(diff.run), /src\//);
  // A formatting-only change is not compared: re-wrapped lines move line counters without changing behavior.
  assert.match(String(diff.run), /biome format --stdin-file-path/);
  assert.match(String(diff.run), /changed-code\.txt/);
  assert.match(String(diff.run), /Every changed src\/ file is formatting-only/);

  const badge = coverageNamed(/coverage badge data/i);
  assert.ok(badge);
  assert.match(String(badge.run), /coverage-badge\.js --lcov lcov\.info/);

  assert.equal(workflow.jobs.check.permissions?.actions, "read");
});
