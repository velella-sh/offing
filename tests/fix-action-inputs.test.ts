import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { githubActionsDetector, loadShaRegistry } from "../src/detectors/github-actions.js";
import { scanRepository } from "../src/engine/index.js";
import { plannedFixers } from "../src/action-auto-merge.js";
import { planCheckedFixes } from "../src/fix/action-inputs.js";
import { planFixReport } from "../src/fix/index.js";

const WORKFLOW = `name: ci
on: push
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          Fetch-Depth: 0
          token: x
`;

const OLD = `inputs:
  fetch-depth:
    default: "1"
  token:
    required: false
  unused:
    default: a
`;

/** Serves the two `action.yml` files; `next` is the newer one, or undefined for an API failure. */
async function compare(next: string | undefined, workflow = WORKFLOW, oldRef = "4444") {
  const root = await mkdtemp(join(tmpdir(), "offing-action-inputs-"));
  const requests: string[] = [];
  const server = createServer((request, response) => {
    const url = request.url ?? "";
    requests.push(url);
    // The answer never repeats the request: only which of two fixed commits it names.
    if (url.includes("/commits/")) {
      // A pinned ref resolves to itself, so the answer is the old commit for it too.
      const sha = url.endsWith("/v4") ? "4".repeat(40) : url.includes(oldRef) ? oldRef : "5".repeat(40);
      return response.end(JSON.stringify({ sha }));
    }
    const metadata = url.includes(`ref=${oldRef}`) ? OLD : next;
    if (metadata === undefined) return response.writeHead(500).end("{}");
    response.end(JSON.stringify({ content: Buffer.from(metadata).toString("base64") }));
  });
  try {
    await mkdir(join(root, ".github", "workflows"), { recursive: true });
    await writeFile(join(root, ".github", "workflows", "ci.yml"), workflow);
    await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
    const apiUrl = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
    const result = await scanRepository(root, [githubActionsDetector]);
    const offline = await planFixReport(result);
    return {
      ...(await planCheckedFixes(result, { apiUrl })),
      offline,
      result,
      requests,
    };
  } finally {
    server.close();
    await rm(root, { recursive: true, force: true });
  }
}

test("a step that uses a removed input keeps its version", async () => {
  const { plan, plannedFrom, result, requests } = await compare("inputs:\n  token:\n    required: false\n");
  assert.deepEqual(plan.patches, []);
  assert.ok(plannedFrom.findings.length < result.findings.length);
  const reason = plan.refusals.map((refusal) => refusal.reason).join("\n");
  assert.match(reason, /removes input "Fetch-Depth" that this step uses \(compared action\.yml at 4444444 and /);
  assert.doesNotMatch(reason, /unused|"token"/);
  // Both files are read at the commit, not at the moving tag.
  assert.ok(requests.filter((url) => url.includes("/contents/")).every((url) => /ref=(\d)\1{39}$/.test(url)));
});

test("a changed input is a warning and the version is still raised", async () => {
  const { plan } = await compare(OLD.replace('default: "1"', 'default: "0"').replace("default: a", "default: b"));
  assert.match(plan.patches[0]?.diff ?? "", /\+ {6}- uses: actions\/checkout@v\d/);
  const warnings = plan.patches[0]?.warnings ?? [];
  assert.equal(warnings.length, 1);
  assert.match(warnings[0] ?? "", /changes input "Fetch-Depth" \(default\)/);
});

test("a failed comparison is said out loud and keeps the change", async () => {
  const { plan } = await compare(undefined);
  assert.equal(plan.patches.length, 1);
  assert.match(plan.patches[0]?.warnings?.join("\n") ?? "", /were not compared \(GitHub API GET .* failed with 500\)/);
});

test("a SHA pin keeps its commit when the newer pin drops a used input", async () => {
  const pins = (await loadShaRegistry()).get("actions/checkout");
  const [sha] = [...(pins ?? [])].find(([, tag]) => /^v4\.\d+\.\d+$/.test(tag)) ?? [];
  assert.ok(sha);
  const { plan } = await compare("inputs: {}\n", WORKFLOW.replace("@v4", `@${sha}`), sha);
  assert.deepEqual(plan.patches, []);
  assert.match(plan.refusals[0]?.reason ?? "", new RegExp(`so it stays on ${sha.slice(0, 7)}\\.$`));
});

const ARCHIVED = WORKFLOW.replace(
  /- uses: actions\/checkout@v4[\s\S]*$/,
  `- uses: tibdex/github-app-token@v2
        id: app
        with:
          app_id: 1
          private_key: x
      - run: echo \${{ steps.app.outputs.token }}
`,
);

const SUCCESSOR = `inputs:
  app_id:
    required: true
  private_key: {}
outputs:
  token: {}
`;

test("an archived action is replaced by Ebb's successor when every input and output carries over", async () => {
  const { plan, plannedFrom, result } = await compare(SUCCESSOR, ARCHIVED);
  assert.equal(result.findings[0]?.replacement, "actions/create-github-app-token");
  assert.ok(result.findings[0]?.sources.some(({ title }) => /successor/.test(title)));
  assert.match(plan.patches[0]?.diff ?? "", /\+ {6}- uses: actions\/create-github-app-token@v\d+\n/);
  assert.match(plan.patches[0]?.warnings?.join("\n") ?? "", /tibdex\/github-app-token is replaced with/);
  const allowed = ["github-actions-uses"];
  assert.deepEqual(await plannedFixers(plannedFrom, plan, allowed, true), [...allowed, "an action replacement"]);
});

test("a pinned archived action is replaced by a pin of the successor", async () => {
  const pinned = ARCHIVED.replace("@v2", `@${"4".repeat(40)} # v2.1.0`);
  const { plan } = await compare(SUCCESSOR, pinned);
  assert.match(plan.patches[0]?.diff ?? "", /\+ .*create-github-app-token@[0-9a-f]{40} # v\d+\.\d+\.\d+\n/);
});

for (const [name, next, workflow, reason] of [
  ["an input the successor lacks", "inputs:\n  app-id: {}\n", ARCHIVED, /it has no input "app_id", "private_key"/],
  [
    "an input the successor requires",
    SUCCESSOR.replace("private_key: {}", "private_key: {}\n  owner:\n    required: true"),
    ARCHIVED,
    /requires input "owner"/,
  ],
  ["an output the successor lacks", SUCCESSOR.replace("token: {}", "other: {}"), ARCHIVED, /reads an output/],
  ["no inputs at all", SUCCESSOR, ARCHIVED.replace(/ {8}with:\n.*\n.*\n/, ""), /passes no inputs/],
  ["an unreadable successor", undefined, ARCHIVED, /were not compared/],
] as const) {
  test(`an archived action stays for ${name}`, async () => {
    const { plan } = await compare(next, workflow);
    assert.deepEqual(plan.patches, []);
    assert.match(plan.refusals.map((refusal) => refusal.reason).join("\n"), reason);
  });
}

test("an archived action is reported on a branch and not rewritten without the input check", async () => {
  const { result, offline } = await compare(SUCCESSOR, ARCHIVED.replace("@v2", "@main"));
  assert.equal(result.findings[0]?.ruleId, "github-actions.archived.tibdex.github-app-token");
  assert.deepEqual(offline.patches, []);
  assert.match(offline.refusals[0]?.reason ?? "", /offing fix --check-inputs|A newer action release/);
});
