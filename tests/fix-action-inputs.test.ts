import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { githubActionsDetector } from "../src/detectors/github-actions.js";
import { scanRepository } from "../src/engine/index.js";
import { planCheckedFixes } from "../src/fix/action-inputs.js";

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
async function compare(next: string | undefined) {
  const root = await mkdtemp(join(tmpdir(), "offing-action-inputs-"));
  const requests: string[] = [];
  const server = createServer((request, response) => {
    const url = request.url ?? "";
    requests.push(url);
    // The answer never repeats the request: only which of two fixed commits it names.
    if (url.includes("/commits/")) {
      const sha = (url.endsWith("/v4") ? "4" : "5").repeat(40);
      return response.end(JSON.stringify({ sha }));
    }
    const metadata = url.includes("ref=4444") ? OLD : next;
    if (metadata === undefined) return response.writeHead(500).end("{}");
    response.end(JSON.stringify({ content: Buffer.from(metadata).toString("base64") }));
  });
  try {
    await mkdir(join(root, ".github", "workflows"), { recursive: true });
    await writeFile(join(root, ".github", "workflows", "ci.yml"), WORKFLOW);
    await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
    const apiUrl = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
    const result = await scanRepository(root, [githubActionsDetector]);
    return { ...(await planCheckedFixes(result, { apiUrl })), result, requests };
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
