import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test, type TestContext } from "node:test";

import { writeProposal } from "../src/adoption-kit/artifacts.js";
import { buildAdoptionProposal } from "../src/adoption-kit/index.js";
import { planInstallation, installationPath } from "../src/ci-adoption/index.js";
import { renderInstallation } from "../src/ci-adoption/workflow.js";
import { executeRollout } from "../src/fleet/rollout/apply.js";
import { digest, executionPlan } from "../src/fleet/rollout/journal.js";
import { rolloutVersion } from "../src/fleet/rollout/index.js";

const actionPin = "1".repeat(40);
const nextPin = "2".repeat(40);

async function fixture(t: TestContext) {
  const temp = await mkdtemp(join(tmpdir(), "offing-08c-"));
  t.after(() => rm(temp, { recursive: true, force: true }));
  return temp;
}

async function gitFixture(root: string) {
  function git(...args: string[]) {
    return execFileSync(
      "git",
      [
        "-C",
        root,
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.test",
        "-c",
        "commit.gpgsign=false",
        ...args,
      ],
      { encoding: "utf8" },
    ).trim();
  }
  git("init", "--quiet");
  git("add", ".");
  git("commit", "-qm", "Fixture");
  return git("rev-parse", "HEAD");
}

test("a pinned group upgrade preserves policy and rolls back only the previous managed workflow", async (t) => {
  const temp = await fixture(t);
  const root = join(temp, "caller");
  const journal = join(temp, "journal.json");
  const old = { repository: "org/template", path: ".github/workflows/shared.yml", commit: actionPin };
  const next = { ...old, commit: nextPin };
  const before = renderInstallation("enforce", { path: "services/api", baseline: ".offing-baseline.json" }, old);
  await mkdir(join(root, ".github/workflows"), { recursive: true });
  await writeFile(join(root, installationPath), before);
  const base = await gitFixture(root);
  const { decision } = await buildAdoptionProposal(root, base, { installation: "shared", template: next });
  assert.equal(decision.status, "ready");
  if (decision.status !== "ready") return;
  const [edit] = decision.edits;
  assert.ok(edit?.after);
  assert.match(edit.after, new RegExp(nextPin));
  assert.match(edit.after, /mode: scan/u);
  assert.match(edit.after, /path: services\/api/u);
  assert.match(edit.after, /baseline: .offing-baseline.json/u);
  assert.equal(await readFile(join(root, installationPath), "utf8"), before);

  const plan = executionPlan({
    schemaVersion: rolloutVersion,
    stop: { maxFailures: 0 },
    waves: [{ number: 1, repositories: [{ repository: "org/caller", base, proposal: decision }] }],
  });
  const checkouts = new Map([["org/caller", root]]);
  assert.deepEqual(await executeRollout(plan, checkouts, journal, "apply"), { status: "complete" });
  assert.equal(await readFile(join(root, installationPath), "utf8"), edit.after);
  assert.match(await readFile(journal, "utf8"), new RegExp(digest(edit.after)));
  await writeFile(join(root, installationPath), edit.after + "# manual update\n");
  assert.match((await executeRollout(plan, checkouts, journal, "rollback")).reason ?? "", /manually changed/u);
  await writeFile(join(root, installationPath), edit.after);
  assert.deepEqual(await executeRollout(plan, checkouts, journal, "rollback"), { status: "complete" });
  assert.equal(await readFile(join(root, installationPath), "utf8"), before);
  assert.match((await executeRollout(plan, checkouts, journal, "apply")).reason ?? "", /begun rollback/u);
});

test("proposal eligibility distinguishes absent evidence, duplicate proposals, unsupported CI and conflicting files", async (t) => {
  const root = await fixture(t);
  assert.equal(
    (await buildAdoptionProposal(root, actionPin, { remotePullRequests: "duplicate" })).decision.status,
    "refused",
  );
  assert.equal((await buildAdoptionProposal(root, actionPin)).decision.status, "no-data");
  await writeFile(join(root, ".gitlab-ci.yml"), "workflow: {}\n");
  assert.equal((await planInstallation(root, "observe")).status, "unsupported");
  await rm(join(root, ".gitlab-ci.yml"));
  await mkdir(join(root, ".github/workflows"), { recursive: true });
  await writeFile(
    join(root, ".github/workflows/other.yml"),
    "on: pull_request\njobs:\n  lifecycle:\n    uses: example/shared/.github/workflows/ci.yml@main\n",
  );
  assert.equal((await planInstallation(root, "observe")).status, "review");
  await rm(join(root, ".github/workflows/other.yml"));
  if (process.platform !== "win32") {
    await symlink("other.yml", join(root, installationPath));
    await assert.rejects(planInstallation(root, "observe"), /without symbolic links/u);
  }
});

test("proposal attaches replay evidence only when base and Ebb and engine versions match", async (t) => {
  const root = await fixture(t);
  await writeFile(join(root, "package.json"), '{"name":"fixture","dependencies":{"request":"2.88.2"}}\n');
  const proposal = await buildAdoptionProposal(root, actionPin);
  assert.equal(proposal.decision.status, "ready");
  const replay = {
    schemaVersion: "offing.policy-replay.v1",
    replayBenchmark: {
      provenance: {
        ...proposal.provenance,
        evaluatedAt: "2026-01-01",
        selection: { kind: "local", tip: actionPin, last: 5 },
      },
      counts: {
        evaluated: 4,
        unknown: 1,
        excluded: 0,
        noData: 0,
        unsupported: 0,
        errors: 0,
        pending: 0,
        policies: [
          { policy: { id: "observe", mode: "observe" }, blocked: 0 },
          { policy: { id: "protect", mode: "protect" }, blocked: 1 },
        ],
      },
      timing: {
        scanned: 4,
        cacheHits: 0,
        medianMs: 1,
        p95Ms: 2,
        runner: { platform: "fixture", arch: "fixture", node: "fixture" },
      },
      stopReason: "complete",
    },
  };
  const out = join(root, "artifacts");
  await writeProposal(out, proposal, replay);
  assert.match(await readFile(join(out, "benchmark.json"), "utf8"), /"evaluated": 4/u);
  replay.replayBenchmark.provenance.selection.tip = nextPin;
  await assert.rejects(writeProposal(join(root, "invalid"), proposal, replay), /same|proposal base/u);
});
