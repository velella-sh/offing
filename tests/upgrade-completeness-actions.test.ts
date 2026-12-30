import assert from "node:assert/strict";
import { test } from "node:test";

import { actionOccurrences } from "../src/upgrade-completeness/actions.js";
import { reviewUpgrades } from "../src/upgrade-completeness/review.js";

function workflow(...steps: string[]) {
  return `jobs:\n  build:\n    steps:\n${steps.join("\n")}\n`;
}

function step(name: string, value: string) {
  return `      - name: ${name}\n        uses: ${value}`;
}

test("YAML attests declared refs, stable identities across moved lines and independent transitions", () => {
  const path = ".github/workflows/ci.yml";
  const before = actionOccurrences({
    path,
    contents: workflow(
      step("node", "Actions/Setup-Node@v4"),
      step("subpath", "Example/Repo/Build@v1"),
      step("removed", "actions/setup-node@v4"),
    ),
  });
  const shifted = "\n\n" + workflow(step("subpath", "example/repo/Build@v2"), step("node", "actions/setup-node@v5"));
  const after = actionOccurrences({ path, contents: shifted });
  assert.deepEqual(
    after.map(({ identity, declared, effective, location }) => [identity, declared, effective, location.line]),
    [
      ["example/repo/Build", "v2", undefined, 7],
      ["actions/setup-node", "v5", undefined, 9],
    ],
  );
  assert.deepEqual(
    reviewUpgrades(before, after).map((group) => [group.identity, group.updated, group.total]),
    [
      ["actions/setup-node", 1, 1],
      ["example/repo/Build", 1, 1],
    ],
  );
});

test("duplicate step names are ambiguous and a uses-looking run line is skipped", () => {
  const path = ".github/workflows/ci.yml";
  const before = actionOccurrences({
    path,
    contents: workflow(step("x", "owner/repo@v1"), step("x", "owner/repo@v2")),
  });
  const after = actionOccurrences({
    path,
    contents: workflow(
      step("x", "owner/repo@v3"),
      step("x", "owner/repo@v2"),
      "      - run: |\n          uses: owner/other@v1",
    ),
  });
  assert.equal(after.length, 2);
  assert.deepEqual(reviewUpgrades(before, after), []);
});
