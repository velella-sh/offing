import assert from "node:assert/strict";
import { test } from "node:test";

import { countCiUsage, runsOffing } from "../tools/ci-usage.js";

const hit = (repository: string, url = `https://api.github.com/repos/${repository}/contents/ci.yml`) => ({
  url,
  repository: { full_name: repository },
});

test("a workflow counts only when it uses the Action or the package", () => {
  assert.ok(runsOffing("  - uses: velella-sh/offing@v0"));
  assert.ok(runsOffing("    uses: velella-sh/offing/.github/workflows/offing-reusable.yml@main"));
  assert.ok(runsOffing("  - run: npx @velella/offing@0.1.5 scan ."));
  assert.equal(runsOffing("  # - uses: velella-sh/offing@v0"), false);
  assert.equal(runsOffing("  - uses: velella-sh/offing-other@v1"), false);
  assert.equal(runsOffing("  - run: echo velella-sh/offing"), false);
});

test("counts each outside repository once and skips the project's own", async () => {
  const items = [hit("Acme/app"), hit("acme/app"), hit("velella-sh/offing"), hit("other/mention")];
  const result = await countCiUsage(
    "2026-12-25",
    "token",
    async (url) => {
      if (url.includes("/search/code")) {
        return { status: 200, text: JSON.stringify({ total_count: 4, incomplete_results: false, items }) };
      }
      assert.ok(!url.includes("velella-sh"));
      return { status: 200, text: url.includes("mention") ? "# offing" : "- uses: velella-sh/offing@v0" };
    },
    async () => {},
  );
  assert.deepEqual(result.repositories, ["acme/app"]);
  assert.equal(result.count, 1);
  assert.equal(result.month, "2026-12");
  assert.equal(result.lowerBound, false);
});

test("a rate-limited search is retried", async () => {
  let calls = 0;
  const empty = JSON.stringify({ total_count: 0, incomplete_results: false, items: [] });
  const result = await countCiUsage(
    "2026-12-25",
    "token",
    async () => (++calls === 1 ? { status: 429, text: "" } : { status: 200, text: empty }),
    async () => {},
  );
  assert.equal(result.count, 0);
  assert.equal(calls, 3);
});

test("a failed search records nothing instead of a smaller count", async () => {
  await assert.rejects(
    countCiUsage(
      "2026-12-25",
      "token",
      async () => ({ status: 403, text: "" }),
      async () => {},
    ),
    /HTTP 403/,
  );
});
