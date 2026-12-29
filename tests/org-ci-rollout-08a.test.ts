import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { test } from "node:test";

import type { FleetHost, FleetRepository } from "../src/fleet/host.js";
import { inventoryRollout } from "../src/fleet/rollout/inventory.js";

const head = "1".repeat(40);
const template = "2".repeat(40);
const action = "3".repeat(40);
const workflow = ".github/workflows/ci.yml";
const shared = ".github/workflows/shared.yml";

function repository(name: string, flags: Partial<FleetRepository> = {}): FleetRepository {
  return { name, defaultBranch: "main", archived: false, fork: false, disabled: false, topics: [], ...flags };
}

function step(pin: string): string {
  return `    steps:
      - uses: velella-sh/offing@${pin}
        with:
          mode: diff
          fail-on-severity: high
`;
}

function fixtureHost(repos: FleetRepository[], trees: Record<string, Record<string, string>>) {
  const reads: string[] = [];
  const host: FleetHost = {
    origin: "https://github.com",
    async listRepositories() {
      return repos;
    },
    async readDefaultBranchHead() {
      return head;
    },
    async fetchFilesAtCommit({ name }, sha, root, selection) {
      const key = `${name}@${sha}`;
      reads.push(key);
      const tree = trees[key];
      if (!tree) throw new Error("private diagnostic");
      for (const [file, contents] of Object.entries(tree)) {
        if (!selection.includes(file)) continue;
        const path = join(root, file);
        await mkdir(dirname(path), { recursive: true });
        await writeFile(path, contents);
      }
      return 0;
    },
  };
  return { host, reads };
}

test("inventory counts repositories once and bounds shared-template impact to known callers", async () => {
  const names = ["direct", "a", "b", "absent", "divergent", "inaccessible"];
  const repos = names.map((name) => repository(`org/${name}`));
  repos.push(
    repository("org/A"),
    repository("org/archived", { archived: true }),
    repository("org/fork", { fork: true }),
  );
  const call = (name: string) => `  ${name}:
    uses: org/template/${shared}@${template}
    with:
      gate: medium
`;
  const caller = `on: push\njobs:\n${call("first")}${call("second")}`;
  const { host, reads } = fixtureHost(repos, {
    [`org/direct@${head}`]: { [workflow]: `on: push\njobs:\n  scan:\n${step(action)}` },
    [`org/divergent@${head}`]: { [workflow]: `on: push\njobs:\n  scan:\n${step("v1")}` },
    [`org/a@${head}`]: { [workflow]: caller },
    [`org/b@${head}`]: { [workflow]: caller },
    [`org/absent@${head}`]: {},
    [`org/template@${template}`]: {
      [shared]: `on:
  workflow_call:
    inputs:
      gate:
        type: string
        default: high
jobs:
  scan:
    steps:
      - uses: velella-sh/offing@${action}
        with:
          mode: diff
          fail-on-severity: ${"$"}{{ inputs.gate }}
`,
    },
  });
  const result = await inventoryRollout(host, "org", { expectedActionPin: action });
  assert.deepEqual(result.coverage, { known: 5, installed: 4, unknown: 1 });
  assert.deepEqual(
    result.repositories.map(({ repository, status }) => [repository, status]),
    [
      ["org/a", "shared"],
      ["org/absent", "absent"],
      ["org/archived", "skipped"],
      ["org/b", "shared"],
      ["org/direct", "direct"],
      ["org/divergent", "divergent"],
      ["org/fork", "skipped"],
      ["org/inaccessible", "inaccessible"],
    ],
  );
  assert.deepEqual(result.templates, [
    { repository: "org/template", path: shared, commit: template, callers: ["org/a", "org/b"] },
  ]);
  assert.equal(reads.filter((entry) => entry === `org/template@${template}`).length, 1);
  assert.equal(result.repositories[0]?.installations[0]?.policy["fail-on-severity"], "medium");
  assert.doesNotMatch(JSON.stringify(result), /private diagnostic/);
});

test("incomplete topology and unsupported workflows stay outside the coverage denominator", async () => {
  const repos = ["cycle", "malformed", "missing", "depth", "moving", "disabled"].map((name) =>
    repository(`org/${name}`, {
      disabled: name === "disabled",
    }),
  );
  const uses = (value: string) => `on: [push, workflow_call]\njobs:\n  relay:\n    uses: ${value}\n`;
  const { host } = fixtureHost(repos, {
    [`org/cycle@${head}`]: { [workflow]: uses(`./${workflow}`) },
    [`org/malformed@${head}`]: { [workflow]: "jobs: [" },
    [`org/missing@${head}`]: { [workflow]: uses(`./${shared}`) },
    [`org/depth@${head}`]: {
      [workflow]: uses(`./${shared}`),
      [shared]: uses("./.github/workflows/end.yml"),
    },
    [`org/moving@${head}`]: { [workflow]: uses(`org/template/${shared}@main`) },
  });
  const result = await inventoryRollout(host, "org", { maxDepth: 1 });
  assert.deepEqual(result.coverage, { known: 0, installed: 0, unknown: 5 });
  assert.deepEqual(
    result.repositories.map(({ issues }) => issues),
    [
      ["cycle"],
      ["depth-limit", "missing-workflow"],
      [],
      ["invalid-workflow"],
      ["missing-workflow"],
      ["unsupported-ref"],
    ],
  );
});

test("explicit pins bypass organization and head discovery", async () => {
  const { host, reads } = fixtureHost([], { [`other/discovered@${template}`]: {} });
  const result = await inventoryRollout(
    {
      ...host,
      async listRepositories() {
        return assert.fail("pinned input must bypass organization discovery");
      },
      async readDefaultBranchHead() {
        return assert.fail("pinned input must bypass head discovery");
      },
    },
    "",
    { pins: [{ repository: "other/discovered", commit: template }] },
  );
  assert.deepEqual(reads, [`other/discovered@${template}`]);
  assert.equal(result.repositories[0]?.commit, template);
  assert.equal(result.repositories[0]?.status, "absent");
});

test("moving reusable workflow refs resolve once and preserve the observed commit", async () => {
  const { host, reads } = fixtureHost([repository("org/a"), repository("org/b")], {
    [`org/a@${head}`]: { [workflow]: `on: push\njobs:\n  scan:\n    uses: org/template/${shared}@v1\n` },
    [`org/b@${head}`]: { [workflow]: `on: push\njobs:\n  scan:\n    uses: org/template/${shared}@v1\n` },
    [`org/template@${template}`]: { [shared]: `on: workflow_call\njobs:\n  scan:\n${step(action)}` },
  });
  const resolutions: string[] = [];
  const result = await inventoryRollout(
    {
      ...host,
      async resolveWorkflowRef(repo, ref) {
        resolutions.push(`${repo}@${ref}`);
        return template;
      },
    },
    "org",
  );
  assert.deepEqual(resolutions, ["org/template@v1"]);
  assert.deepEqual(
    result.repositories.map(({ status }) => status),
    ["divergent", "divergent"],
  );
  assert.deepEqual(result.templates, [
    { repository: "org/template", path: shared, commit: template, callers: ["org/a", "org/b"] },
  ]);
  assert.equal(reads.filter((entry) => entry === `org/template@${template}`).length, 1);
});
