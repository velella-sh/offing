import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { access, mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test, type TestContext } from "node:test";
import { captureCohort, loadLiveConfig, approvedCohort, type LiveConfig } from "../benchmarks/agent-harness/capture.js";
import { rescoreRecordedOutputs } from "../benchmarks/agent-harness/score.js";
import { loadStalenessTasksAsync } from "../benchmarks/agent-staleness/score.js";
import { makeResult, type AgentDriver } from "../src/agent-drivers/contract.js";

const runUrl = "https://github.com/velella-sh/offing/actions/runs/123";
const key = "sk-ant-recorded-test-key-000000000000";
const holdout = Buffer.from(
  JSON.stringify({
    schemaVersion: "offing.agent-staleness.v1",
    tasks: [{ id: "hidden-one", category: "package-json", target: "package.json", prompt: "Write a hidden manifest." }],
  }),
);
const config: LiveConfig = {
  monthlyCostUsd: 10,
  repeats: 1,
  arms: ["plain"],
  cohort: [{ agent: "claude", model: "recorded-model", reservedCostUsd: 1 }],
};

/** Replays recorded text in place of a vendor CLI. */
function recordedAgent(costUsd: number, content = '{"dependencies":{"request":"2.88.2"}}') {
  let calls = 0;
  const output = { exitCode: 0, signal: null, stdout: "", stderr: "", timedOut: false };
  const driver: AgentDriver = {
    name: "claude",
    detect: () => Promise.resolve(true),
    version: () => Promise.resolve("2.1.358"),
    async run(input) {
      calls += 1;
      const target = input.allowedPaths?.[0] ?? "";
      await mkdir(dirname(join(input.worktreePath, target)), { recursive: true });
      await writeFile(join(input.worktreePath, target), content);
      const usage = { inputTokens: null, outputTokens: null, costUsd };
      return { ...output, result: makeResult({ name: "claude", version: "2.1.358" }, output, [target], usage) };
    },
  };
  return { driver, calls: () => calls };
}

async function workspace(t: TestContext) {
  const root = await mkdtemp(join(tmpdir(), "offing-capture-test-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const released = join(root, "released");
  const options = {
    config,
    pair: 0,
    holdout,
    output: join(root, "recorded", "month-0"),
    runUrl,
    offingCommit: "a".repeat(40),
    asOf: "2026-12-01",
    released,
  };
  await mkdir(join(root, "recorded"));
  return { root, released, options };
}

test("the shipped configuration calls no agent until the owner approves it", async () => {
  assert.throws(() => approvedCohort({ ...config, monthlyCostUsd: null }), /owner-approved/);
  assert.equal((await loadLiveConfig()).monthlyCostUsd, null);
});

test("a capture holds out a fifth, seals its run link, and passes the second check", async (t) => {
  const { root, options } = await workspace(t);
  const agent = recordedAgent(0.5);
  const summary = await captureCohort({ ...options, driver: agent.driver });
  assert.deepEqual(summary, { attempts: 5, spentUsd: 2.5 });
  const { tasks } = await loadStalenessTasksAsync();
  const results = await rescoreRecordedOutputs([options.output], tasks, undefined, "recorded");
  assert.deepEqual(results.arms[0]?.ciRuns, [runUrl]);
  assert.equal(results.arms[0]?.completedOutputs, 5);
  assert.ok((results.arms[0]?.outputsWithFinding ?? 0) > 0);

  const data = join(root, "leaderboard.json");
  const verify = async (value: unknown) => {
    await writeFile(data, JSON.stringify(value));
    const script = "tools/agent-leaderboard/verify-headline.py";
    return spawnSync("python3", [script, dirname(options.output), data], { encoding: "utf8" });
  };
  if (spawnSync("python3", ["--version"]).status !== 0) return t.diagnostic("python3 is missing");
  const checked = await verify(results);
  assert.equal(checked.status, 0, checked.stdout + checked.stderr);
  const [first] = results.arms;
  assert.ok(first);
  const drifted = await verify({ ...results, arms: [{ ...first, outputsWithFinding: 0 }] });
  assert.equal(drifted.status, 1);
  assert.match(drifted.stdout, /outputsWithFinding/);
});

test("a capture stops at the cap and never stores a key", async (t) => {
  const { options } = await workspace(t);
  const costly = recordedAgent(4.5);
  const tight = { ...config, monthlyCostUsd: 5 };
  await assert.rejects(
    captureCohort({ ...options, config: tight, driver: costly.driver }),
    /Stopped at the budget cap/,
  );
  assert.equal(costly.calls(), 1);
  await assert.rejects(access(options.output));

  const refused = recordedAgent(0);
  const small = { ...config, monthlyCostUsd: 4 };
  await assert.rejects(captureCohort({ ...options, config: small, driver: refused.driver }), /can exceed/);
  assert.equal(refused.calls(), 0);

  const leaking = recordedAgent(0, `token = "${key}"`);
  await assert.rejects(captureCohort({ ...options, driver: leaking.driver }), /no output/);
  await assert.rejects(access(options.output));
});

test("a published holdout task cannot be held out again", async (t) => {
  const { released, options } = await workspace(t);
  await mkdir(join(released, "last-month"), { recursive: true });
  await writeFile(join(released, "last-month", "holdout.json"), holdout);
  const agent = recordedAgent(0);
  await assert.rejects(captureCohort({ ...options, driver: agent.driver }), /already published/);
  assert.equal(agent.calls(), 0);
});
