import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { access, mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test, type TestContext } from "node:test";
import { z } from "zod/v4";

import { writeProposal } from "../src/adoption-kit/artifacts.js";
import { buildAdoptionProposal, proposeLocal, proposeRemote } from "../src/adoption-kit/index.js";
import { validateEdit } from "../src/adoption-kit/validate.js";
import { planInstallation } from "../src/ci-adoption/index.js";
import type { FleetHost } from "../src/fleet/host.js";

const base = "1".repeat(40);
const ready = ["benchmark.json", "findings.md", "pull-request.md", "validation.json", "workflow.patch"];
const manifest = '{"name":"fixture","dependencies":{"request":"2.88.2"},"scripts":{"postinstall":"touch ran"}}\n';

async function folder(t: TestContext, files: Record<string, string> = {}) {
  const root = await mkdtemp(join(tmpdir(), "offing-07-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  for (const [path, text] of Object.entries(files)) {
    await mkdir(join(root, path, ".."), { recursive: true });
    await writeFile(join(root, path), text);
  }
  return root;
}

async function json(path: string): Promise<Record<string, unknown>> {
  const value: unknown = JSON.parse(await readFile(path, "utf8"));
  const schema: unknown = JSON.parse(await readFile(resolve("schemas/adoption-proposal.v1.schema.json"), "utf8"));
  z.fromJSONSchema(schema as Parameters<typeof z.fromJSONSchema>[0]).parse(value);
  return value as Record<string, unknown>;
}

test("eligibility states its basis for installed, restricted, duplicate and healthy repositories", async (t) => {
  const cases: [Record<string, string>, "clear" | "duplicate", string, RegExp][] = [
    [
      { ".github/workflows/ci.yml": "on: push\njobs:\n  a:\n    steps:\n      - uses: velella-sh/offing@v1\n" },
      "clear",
      "refused",
      /already installed/u,
    ],
    [{ "CONTRIBUTING.md": "Do not open automated pull requests.\n" }, "clear", "refused", /guidelines/u],
    [{}, "duplicate", "refused", /already known/u],
    [{ "package.json": '{"name":"healthy","dependencies":{}}\n' }, "clear", "refused", /No reproducible/u],
    [{}, "clear", "no-data", /No reproducible/u],
  ];
  for (const [files, remotePullRequests, status, reason] of cases) {
    const { decision } = await buildAdoptionProposal(await folder(t, files), base, { remotePullRequests });
    assert.equal(decision.status, status);
    assert.match(decision.status === "ready" ? "" : decision.reason, reason);
  }
});

test("a denial clears an earlier proposal from the same directory and keeps unrelated files", async (t) => {
  const root = await folder(t, { "package.json": manifest });
  const output = await folder(t, { "notes.md": "mine\n" });
  await writeProposal(output, await buildAdoptionProposal(root, base));
  assert.deepEqual(await readdir(output), [...ready, "notes.md"].sort());
  assert.deepEqual(
    {
      status: (await json(join(output, "benchmark.json"))).status,
      reason: (await json(join(output, "benchmark.json"))).reason,
    },
    { status: "absent", reason: "not-supplied" },
  );
  assert.equal((await json(join(output, "validation.json"))).commandsExecuted, 0);
  await assert.rejects(access(join(root, "ran")));

  await writeProposal(output, await buildAdoptionProposal(root, base, { remotePullRequests: "duplicate" }));
  assert.deepEqual(await readdir(output), ["decision.json", "notes.md"]);
  await json(join(output, "decision.json"));
});

test("same-named files Offing did not write are never removed", async (t) => {
  const output = await folder(t, { "findings.md": "mine\n" });
  const proposal = await buildAdoptionProposal(await folder(t), base);
  await assert.rejects(writeProposal(output, proposal), /did not write: findings\.md/u);
  assert.equal(await readFile(join(output, "findings.md"), "utf8"), "mine\n");
});

test("static validation rejects a moving ref and leaves the snapshot bytes alone", async (t) => {
  const root = await folder(t);
  const plan = await planInstallation(root, "observe");
  assert.equal(plan.status, "ready");
  if (plan.status !== "ready" || !plan.edit.after) return;
  const { edit } = plan;
  await validateEdit(root, edit);
  assert.deepEqual(await readdir(join(root, ".github/workflows")), []);
  const moving = { ...edit, after: plan.edit.after.replace(/@[a-f0-9]{40}/u, "@main") };
  await assert.rejects(validateEdit(root, moving), /managed marker|moving ref/u);
});

test("a base that moves during generation is rejected", async (t) => {
  const root = await folder(t, { "package.json": manifest });
  const git = (...args: string[]) =>
    execFileSync("git", [
      "-C",
      root,
      "-c",
      "user.name=F",
      "-c",
      "user.email=f@example.test",
      "-c",
      "commit.gpgsign=false",
      ...args,
    ]);
  git("init", "--quiet");
  git("add", ".");
  git("commit", "-qm", "one");
  assert.equal((await proposeLocal(root)).decision.status, "ready");
  await assert.rejects(
    proposeLocal(root, async (directory, commit) => {
      git("commit", "-qm", "two", "--allow-empty");
      return buildAdoptionProposal(directory, commit);
    }),
    /base moved/u,
  );

  let head = 0;
  const host = {
    readRepository: () => Promise.resolve({ name: "o/r", defaultBranch: "main", archived: false }),
    readDefaultBranchHead: () => Promise.resolve(String(++head).repeat(40)),
    fetchFilesAtCommit: () => Promise.resolve(),
  } as unknown as FleetHost;
  await assert.rejects(proposeRemote(host, "o/r"), /base moved/u);
  await assert.rejects(proposeRemote({} as FleetHost, "o/r"), /cannot be proposed/u);
  const denied = { readRepository: () => Promise.reject(new Error("GitHub denied access.")) } as unknown as FleetHost;
  await assert.rejects(proposeRemote(denied, "o/r"), /denied access/u);
});
