import { validateConfig } from "../src/config.js";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cp, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { type TestContext, test } from "node:test";

import { reportAutopilotFixture } from "../benchmarks/autopilot-evals/report.js";
import { copyWorkflow, createCopy, planCopies, runCopies } from "../tools/autopilot-evals/copies.js";
import type { Exec } from "../tools/autopilot-evals/exec.js";
import { guarded } from "../tools/autopilot-evals/exec.js";
import { approvedBudget, classify, runAutopilotEvals, selectRows } from "../tools/autopilot-evals/run.js";
import {
  allowedTargets,
  assertEvaluationTarget,
  cohortRows,
  guardCommand,
  loadEvaluation,
  parseEvaluation,
  parseTarget,
  rowId,
} from "../tools/autopilot-evals/targets.js";

const budget = { run: { wallTimeMs: 900_000, turns: 8, tokens: 400_000, costCents: 200 }, monthlyCostCents: 10_000 };
const actionRef = "c".repeat(40);
const fixtureRows = JSON.parse(await readFile(resolve("tests/fixtures/autopilot-evals/results.json"), "utf8")) as {
  rows: Array<{ id: string; run?: unknown; proof?: unknown }>;
};
const fixtureRow = (id: string) => fixtureRows.rows.find((row) => row.id === id);

async function workspace(t: TestContext, evaluation: Record<string, unknown>) {
  const root = await mkdtemp(join(tmpdir(), "offing-autopilot-evals-run-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  await mkdir(join(root, "benchmarks/autopilot-evals"), { recursive: true });
  for (const name of ["cohort.json", "copy-workflow.yml"]) {
    await cp(resolve("benchmarks/autopilot-evals", name), join(root, "benchmarks/autopilot-evals", name));
  }
  const config = {
    account: null,
    actionRef: null,
    driver: "claude",
    workflow: "offing-autopilot-evals.yml",
    budget: null,
  };
  await writeFile(
    join(root, "benchmarks/autopilot-evals/evaluation.json"),
    JSON.stringify({ ...config, ...evaluation }),
  );
  return root;
}

test("acc-autopilot-evals keeps the committed evaluation unapproved and names one copy per cohort row", async () => {
  const { evaluation, rows } = await loadEvaluation(resolve("."));
  assert.equal(evaluation.account, null);
  assert.equal(evaluation.budget, null);
  assert.equal(rows.length, 50);
  assert.ok(rows.every(({ id, target }) => /^[a-z][a-z0-9-]{0,63}$/u.test(id) && target === null));
  assert.equal(rowId("Tyrrrz/CliWrap"), "tyrrrz--cliwrap");
  assert.equal(rowId("9130/repo.js"), "r-9130--repo-js");
  const named = cohortRows(
    { repositories: [{ repository: "a/b", commit: "a".repeat(40), wave: 0, finding: { id: "x" } }] },
    parseEvaluation({ ...evaluation, account: "evals" }),
  );
  assert.equal(named[0]?.target, "evals/a--b");
  assert.throws(
    () =>
      cohortRows(
        {
          repositories: [1, 2].map(() => ({
            repository: "a/b",
            commit: "a".repeat(40),
            wave: 0,
            finding: { id: "x" },
          })),
        },
        evaluation,
      ),
    /share an evaluation ID/,
  );
});

test("acc-autopilot-evals refuses any push or pull request outside the evaluation copies", () => {
  const allowed = new Set(["evals/a--b"]);
  assert.equal(parseTarget("https://github.com/Evals/A--B.git"), "evals/a--b");
  assert.equal(parseTarget("git@github.com:evals/a--b.git"), "evals/a--b");
  assert.equal(parseTarget("ssh://git@github.com/evals/a--b"), "evals/a--b");
  assert.equal(parseTarget("https://gitlab.com/evals/a--b"), null);
  assert.equal(parseTarget("evals/.."), null);
  assert.equal(assertEvaluationTarget("evals/a--b", allowed), "evals/a--b");
  const refused: Array<[string, string[]]> = [
    ["git", ["push", "https://github.com/a/b.git", "HEAD:main"]],
    ["git", ["push", "origin", "HEAD:main"]],
    ["git", ["push", "https://github.com/evals/a--b.git"]],
    ["gh", ["pr", "create", "--repo", "a/b"]],
    ["gh", ["pr", "create"]],
    ["gh", ["workflow", "run", "x.yml", "--repo=a/b"]],
    ["gh", ["repo", "create", "velella-sh/offing"]],
    ["gh", ["api", "-X", "PUT", "repos/a/b/actions/permissions"]],
    ["gh", ["api", "graphql", "-f", "query=mutation{}"]],
    ["gh", ["release", "create", "v1"]],
    ["curl", ["https://github.com"]],
  ];
  for (const [file, args] of refused)
    assert.throws(() => guardCommand(file, args, allowed), /Refusing/, args.join(" "));
  const accepted: Array<[string, string[]]> = [
    ["git", ["push", "--quiet", "https://github.com/evals/a--b.git", "HEAD:refs/heads/main"]],
    ["git", ["fetch", "https://github.com/a/b.git", "abc"]],
    ["gh", ["pr", "create", "-R", "evals/a--b"]],
    ["gh", ["api", "--method", "PUT", "/repos/evals/a--b/actions/permissions"]],
    ["gh", ["api", "repos/a/b/commits/main", "--jq", ".sha"]],
    ["gh", ["repo", "view", "evals/a--b"]],
    ["gh", ["run", "download", "1", "--repo", "evals/a--b"]],
  ];
  for (const [file, args] of accepted) assert.doesNotThrow(() => guardCommand(file, args, allowed), args.join(" "));
});

test("acc-autopilot-evals selects a single row and driver and refuses unapproved budgets", async () => {
  const rows = cohortRows(
    JSON.parse(await readFile("benchmarks/autopilot-evals/cohort.json", "utf8")),
    parseEvaluation({ account: "evals", actionRef, driver: "claude", workflow: "w.yml", budget }),
  );
  const single = selectRows(rows, { repo: ["cli--cli"], driver: "claude" });
  assert.deepEqual(
    single.rows.map(({ id, target }) => [id, target]),
    [["cli--cli", "evals/cli--cli"]],
  );
  assert.equal(selectRows(rows, {}).rows.length, 50);
  assert.throws(() => selectRows(rows, { driver: "codex" }), /Unknown --driver codex. Supported drivers: claude/);
  assert.throws(() => selectRows(rows, { repo: ["cli--cli", "nope"] }), /Unknown --repo nope/);
  const base = parseEvaluation({ account: "evals", actionRef, driver: "claude", workflow: "w.yml", budget });
  assert.equal(approvedBudget(base, 50), base.budget);
  assert.throws(() => approvedBudget(base, 51), /can exceed the 10000 cent monthly cap/);
  assert.throws(() => approvedBudget({ ...base, budget: null }, 1), /owner-approved account and budget/);
  assert.throws(() => approvedBudget({ ...base, account: null }, 1), /owner-approved account and budget/);
});

test("classifies stored evaluation runs by their recorded stop evidence", () => {
  const proof = {};
  assert.equal(classify({ state: "done", transitions: ["agent-turn"] }, proof), "green");
  assert.equal(
    classify({ state: "stopped", stopReason: "run.costCents", transitions: [] }, proof),
    "stopped-by-budget",
  );
  assert.equal(classify({ state: "stopped", stopReason: "test-failed", transitions: [] }, proof), "failed");
  assert.equal(
    classify({ state: "stopped", stopReason: "baseline-red", transitions: ["scan"] }, undefined),
    "excluded",
  );
  assert.throws(() => classify({ state: "stopped", transitions: ["agent-turn"] }, undefined), /kept no proof/);
  assert.throws(() => classify(undefined, proof), /kept no Autopilot run record/);
});

test("acc-autopilot-evals dry run lists the plan without touching GitHub", async (t) => {
  const root = await workspace(t, {});
  const exec: Exec = () => Promise.reject(new Error("no network"));
  const plan = await runAutopilotEvals(root, { repo: ["cli--cli"] }, { exec });
  assert.equal(plan.mode, "dry-run");
  assert.deepEqual(
    plan.rows.map(({ id }) => id),
    ["cli--cli"],
  );
  await assert.rejects(runAutopilotEvals(root, { apply: true }, { exec }), /owner-approved account and budget/);
  await assert.rejects(runAutopilotEvals(root, { requireBudget: true }, { exec }), /owner-approved account and budget/);
});

function fakeGitHub(calls: string[][], outcomes: Record<string, { run?: unknown; proof?: unknown }>): Exec {
  const commit = (target: string) => {
    const id = target.split("/")[1] ?? "";
    return id === "cli--cli" ? "9490d204a2ba95434153dedce99898ce9f281426" : "4b7a3d07b9934a9d7559cb0509dde9e6b286403b";
  };
  return async (file, args) => {
    calls.push([file, ...args]);
    const [group, action] = args;
    const target = args[args.indexOf("--repo") + 1] ?? "";
    if (group === "api") return `${"e".repeat(40)} ${commit((action ?? "").split("/").slice(1, 3).join("/"))}\n`;
    if (group === "run" && action === "list")
      return JSON.stringify([{ databaseId: 7, createdAt: new Date().toISOString() }]);
    if (group === "run" && action === "watch") throw new Error("exit status 1");
    if (group === "run" && action === "view") return "the failing step\n";
    if (group === "run" && action === "download") {
      const directory = args[args.indexOf("--dir") + 1] ?? "";
      const evidence = outcomes[target.split("/")[1] ?? ""] ?? {};
      await mkdir(join(directory, "offing-autopilot-run"));
      await writeFile(join(directory, "offing-autopilot-run/autopilot-run.v1.json"), JSON.stringify(evidence.run));
      if (evidence.proof) {
        await mkdir(join(directory, "offing-autopilot-0-1"));
        await writeFile(join(directory, "offing-autopilot-0-1/offing-proof.json"), JSON.stringify(evidence.proof));
      }
    }
    return "";
  };
}

test("acc-autopilot-evals runs single rows in evaluation copies and stores reportable evidence", async (t) => {
  const root = await workspace(t, { account: "evals", actionRef, budget });
  const calls: string[][] = [];
  const exec = fakeGitHub(calls, {
    "cli--cli": fixtureRow("exhausted-case") ?? {},
    "tyrrrz--cliwrap": fixtureRow("green-case") ?? {},
  });
  const first = await runAutopilotEvals(
    root,
    { repo: ["cli--cli"], driver: "claude", apply: true },
    { exec, sleep: async () => undefined },
  );
  assert.deepEqual(first.rows, [{ id: "cli--cli", outcome: "stopped-by-budget" }]);
  await runAutopilotEvals(root, { repo: ["tyrrrz--cliwrap"], apply: true }, { exec, sleep: async () => undefined });
  const dispatch = calls.find(([, group, action]) => group === "workflow" && action === "run");
  assert.deepEqual(dispatch, [
    "gh",
    "workflow",
    "run",
    "offing-autopilot-evals.yml",
    "--repo",
    "evals/cli--cli",
    "--ref",
    "main",
    "-f",
    "wave=0",
  ]);
  const results = join(root, "benchmarks/autopilot-evals/results/results.json");
  const stored = JSON.parse(await readFile(results, "utf8")) as { source: string; rows: Array<{ id: string }> };
  assert.equal(stored.source, "public-cohort");
  assert.deepEqual(
    stored.rows.map(({ id }) => id),
    ["tyrrrz--cliwrap", "cli--cli"],
  );
  const committed = await readFile(results, "utf8");
  await rm(results);
  assert.deepEqual(await runAutopilotEvals(root, { rebuild: true }), { mode: "rebuild", results });
  assert.equal(await readFile(results, "utf8"), committed);
  const report = await reportAutopilotFixture(results);
  assert.deepEqual(report.counts, { green: 1, "stopped-by-budget": 1, excluded: 0, failed: 0 });
  assert.equal(report.nonGreen[0]?.lastFailure.file, "cli--cli.txt");
  const metadata = JSON.parse(
    await readFile(join(root, "benchmarks/autopilot-evals/results/runs/cli--cli/evaluation.json"), "utf8"),
  ) as Record<string, unknown>;
  assert.equal(metadata.driver, "claude");
  assert.equal(metadata.workflowRun, "https://github.com/evals/cli--cli/actions/runs/7");
  const log = await readFile(join(root, "benchmarks/autopilot-evals/results/cli--cli.txt"), "utf8");
  assert.match(log, /Autopilot stop: run.turns[\s\S]*the failing step/);
});

test("acc-autopilot-evals stores preflight exclusions and refuses copies that moved off their pin", async (t) => {
  const root = await workspace(t, { account: "evals", actionRef, budget });
  const excluded = {
    run: { state: "stopped", stopReason: "baseline-red", transitions: ["scan", "plan", "baseline-tests", "stopped"] },
  };
  const exec = fakeGitHub([], { "cli--cli": excluded });
  const result = await runAutopilotEvals(
    root,
    { repo: ["cli--cli"], apply: true },
    { exec, sleep: async () => undefined },
  );
  assert.deepEqual(result.rows, [{ id: "cli--cli", outcome: "excluded" }]);
  const moved: Exec = async (file, args) =>
    args[0] === "api" ? `${"e".repeat(40)} ${"f".repeat(40)}` : exec(file, args);
  await assert.rejects(
    runAutopilotEvals(root, { repo: ["cli--cli"], apply: true }, { exec: moved }),
    /not one evaluation commit on top of/,
  );
  let waited = 0;
  const silent: Exec = async (file, args) => (args[0] === "run" && args[1] === "list" ? "[]" : exec(file, args));
  await assert.rejects(
    runAutopilotEvals(root, { repo: ["cli--cli"], apply: true }, { exec: silent, sleep: async () => (waited += 1) }),
    /No dispatched evaluation run appeared/,
  );
  assert.equal(waited, 30);
});

test("acc-autopilot-evals creates copies with Actions off except the evaluation workflow", async (t) => {
  const run = { wallTimeMs: 900000, turns: 8, tokens: 400000, costCents: 200 };
  const root = await workspace(t, { account: "evals", actionRef, budget: { run, monthlyCostCents: 10000 } });
  const planned = await runCopies(root, { apply: false, repo: ["cli--cli"] });
  assert.deepEqual(
    planned.map(({ target, status }) => [target, status]),
    [["evals/cli--cli", "planned"]],
  );
  await assert.rejects(runCopies(root, { apply: false, repo: ["nope"] }), /Unknown --repo/);
  const workflow = await copyWorkflow(root, (await loadEvaluation(root)).evaluation);
  assert.match(workflow, new RegExp(`velella-sh/offing@${actionRef}`));
  assert.doesNotMatch(workflow, /OFFING_ACTION_REF/);
  await assert.rejects(
    copyWorkflow(
      root,
      parseEvaluation({ account: "evals", actionRef: null, driver: "claude", workflow: "w.yml", budget: null }),
    ),
    /Set actionRef/,
  );
  assert.throws(
    () =>
      planCopies(
        parseEvaluation({ account: null, actionRef: null, driver: "claude", workflow: "w.yml", budget: null }),
        [{ id: "a", repository: "a/b", commit: "a".repeat(40), wave: 0, findingId: "x", target: null }],
      ),
    /Set account/,
  );

  const calls: string[][] = [];
  let pushedWorkflow = "";
  let pushedConfig = "";
  const exec: Exec = async (file, args, options) => {
    calls.push([file, ...args]);
    if (args[0] === "repo" && args[1] === "view") throw new Error("not found");
    if (args.includes("--paginate"))
      return "11\t.github/workflows/ci.yml\n12\t.github/workflows/offing-autopilot-evals.yml\n";
    if (file === "git" && args[0] === "add" && options?.cwd) {
      pushedWorkflow = await readFile(join(options.cwd, args[3] ?? ""), "utf8");
      pushedConfig = await readFile(join(options.cwd, ".offing.json"), "utf8");
    }
    return "";
  };
  const created = await runCopies(root, { apply: true, repo: ["cli--cli"] }, exec);
  assert.deepEqual(
    created.map(({ status }) => status),
    ["created"],
  );
  assert.match(pushedWorkflow, /velella-sh\/offing@c{40}/);
  assert.deepEqual(validateConfig(JSON.parse(pushedConfig)).autopilot?.budget.run, run);
  const commands = calls.map((call) => call.join(" "));
  const order = [
    "gh repo create evals/cli--cli",
    "gh api -X PUT repos/evals/cli--cli/actions/permissions -F enabled=false",
    "git push --quiet https://github.com/evals/cli--cli.git HEAD:refs/heads/main",
    "gh api -X PUT repos/evals/cli--cli/actions/permissions -F enabled=true -f allowed_actions=selected",
    "gh api -X PUT repos/evals/cli--cli/actions/workflows/11/disable",
  ].map((prefix) => commands.findIndex((command) => command.startsWith(prefix)));
  assert.ok(
    order.every((index, position) => index >= 0 && (position === 0 || index > (order[position - 1] ?? 0))),
    commands.join("\n"),
  );
  assert.ok(!commands.some((command) => command.includes("workflows/12/disable")));
  assert.match(
    commands.find((command) => command.includes("selected-actions")) ?? "",
    /patterns_allowed\[\]=velella-sh\/offing@\*/,
  );

  const existing: Exec = async () => "{}";
  const plan = planCopies((await loadEvaluation(root)).evaluation, (await loadEvaluation(root)).rows.slice(0, 1));
  assert.equal(await createCopy(existing, plan[0] ?? assert.fail(), workflow, "{}"), "exists");
  const bad: Exec = async (_file, args) => {
    if (args[0] === "repo" && args[1] === "view") throw new Error("not found");
    return args.includes("--paginate") ? "x\ty\n" : "";
  };
  await assert.rejects(
    createCopy(
      guarded(bad, allowedTargets((await loadEvaluation(root)).rows)),
      plan[0] ?? assert.fail(),
      workflow,
      "{}",
    ),
    /Unexpected workflow listing/,
  );
});

const python = spawnSync("python3", ["--version"]).status === 0;

test("acc-autopilot-evals independently rechecks every headline number before publishing", {
  skip: !python,
}, async (t) => {
  const directory = await mkdtemp(join(tmpdir(), "offing-autopilot-evals-verify-"));
  t.after(() => rm(directory, { recursive: true, force: true }));
  await cp(resolve("tests/fixtures/autopilot-evals"), directory, { recursive: true });
  const results = join(directory, "results.json");
  const summary = join(directory, "summary.json");
  const published = await reportAutopilotFixture(results);
  await writeFile(summary, JSON.stringify(published));
  const verify = () =>
    spawnSync("python3", ["tools/autopilot-evals/verify-headline.py", results, summary], { encoding: "utf8" });
  const clean = verify();
  assert.equal(clean.status, 0, clean.stderr);
  assert.deepEqual((JSON.parse(clean.stdout) as { discrepancies: string[] }).discrepancies, []);

  await writeFile(
    summary,
    JSON.stringify({ ...published, rates: { ...published.rates, green: 0.5 }, turns: { samples: 2, median: 5 } }),
  );
  const changed = verify();
  assert.equal(changed.status, 1);
  assert.match(changed.stdout, /rates.green: published 0.5, recalculated 0.25/);
  assert.match(changed.stdout, /turns.median: published 5, recalculated 4/);

  await writeFile(summary, JSON.stringify(published));
  await writeFile(join(directory, "failed.txt"), "edited\n");
  await mkdir(join(directory, "runs/green-case"), { recursive: true });
  await writeFile(join(directory, "runs/green-case/offing-proof.json"), "{}");
  const tampered = verify();
  assert.equal(tampered.status, 1);
  assert.match(tampered.stdout, /failed-case: failure receipt failed.txt does not match/);
  assert.match(tampered.stdout, /green-case: inline offing-proof.json differs/);
});
