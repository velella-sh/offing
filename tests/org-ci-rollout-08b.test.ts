import assert from "node:assert/strict";
import { test } from "node:test";

import type { ProposalRequest } from "../src/fleet/rollout/contracts.js";
import type { inventoryRollout } from "../src/fleet/rollout/inventory.js";
import { checkWave, planRollout } from "../src/fleet/rollout/plan.js";

const base = "1".repeat(40);
const template = { repository: "org/template", path: ".github/workflows/offing.yml", commit: "2".repeat(40) };

test("only ready proposals enter stable pilot and later waves with a shared immutable template", async () => {
  const inventory: Awaited<ReturnType<typeof inventoryRollout>> = {
    coverage: { known: 5, installed: 2, unknown: 1 },
    templates: [{ ...template, callers: ["org/a", "org/b"] }],
    repositories: [
      { repository: "org/a", commit: base, status: "shared", installations: [], issues: [] },
      { repository: "org/b", commit: base, status: "shared", installations: [], issues: [] },
      { repository: "org/c", commit: base, status: "absent", installations: [], issues: [] },
      { repository: "org/moved", commit: base, status: "absent", installations: [], issues: [] },
      { repository: "org/refused", commit: base, status: "absent", installations: [], issues: [] },
      { repository: "org/unknown", commit: null, status: "inaccessible", installations: [], issues: ["inaccessible"] },
    ],
  };
  const requests: ProposalRequest[] = [];
  const result = await planRollout(
    inventory,
    { template, pilotSize: 1, waveSize: 2, maxFailures: 0 },
    async (request) => {
      requests.push(request);
      if (request.repository === "org/refused") return { status: "refused", reason: "Owner has opted out." };
      if (request.repository === "org/moved") return { status: "ready", base: template.commit, edits: [] };
      return {
        status: "ready",
        base,
        edits: [
          {
            path: ".github/workflows/ci.yml",
            before: null,
            after: `jobs:\n  offing:\n    uses: ${template.repository}/${template.path}@${template.commit}\n`,
          },
        ],
      };
    },
  );

  assert.deepEqual(
    result.waves.map(({ repositories }) => repositories.map(({ repository }) => repository)),
    [["org/a"], ["org/b", "org/c"]],
  );
  assert.deepEqual(
    requests.map(({ template: selected }) => selected),
    Array.from({ length: 5 }, () => template),
  );
  assert.deepEqual(
    result.proposals.map(({ proposal }) => proposal.status),
    ["ready", "ready", "ready", "review", "refused"],
  );
  assert.deepEqual(
    result.unplanned.map(({ repository }) => repository),
    ["org/unknown"],
  );
  const wave = result.waves[1];
  assert.ok(wave);
  const heads = new Map([
    ["org/b", base],
    ["org/c", base],
  ]);
  assert.deepEqual(checkWave(wave, heads, ["org/a", "org/a"], result.stop), {
    status: "stopped",
    reason: "failure-limit",
    repositories: ["org/a"],
  });
  assert.deepEqual(checkWave(wave, new Map(heads).set("org/c", template.commit), [], result.stop), {
    status: "stopped",
    reason: "stale-base",
    repositories: ["org/c"],
  });
  assert.deepEqual(checkWave(wave, heads, [], result.stop), { status: "ready" });
});
