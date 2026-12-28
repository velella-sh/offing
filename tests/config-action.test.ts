import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";

import { ACTION_SETTINGS } from "../src/config-action.js";
import { validateConfig } from "../src/config.js";

test("the action settings of .offing.json become the strings the Action reads", () => {
  const { action } = validateConfig({
    action: { "show-all": true, "fail-within": 0, "fix-pr-labels": ["a", "b"], "on-expired": "fail" },
  });
  assert.deepEqual(action, { "show-all": "true", "fail-within": "0", "fix-pr-labels": "a,b", "on-expired": "fail" });
});

test("an unknown action setting or a value of the wrong type is refused", () => {
  for (const action of [
    [],
    { "fix-pr": true },
    { toString: true },
    { "show-all": "true" },
    { "fail-within": -1 },
    { "on-expired": "never" },
    { "agent-authors": [1] },
  ])
    assert.throws(() => validateConfig({ action }), /Invalid action in \.offing\.json/);
});

test("the config schema lists exactly the action settings", async () => {
  const schema = JSON.parse(await readFile(resolve("schemas/config.v1.schema.json"), "utf8")) as {
    properties: { action: { properties: Record<string, unknown> } };
  };
  assert.deepEqual(Object.keys(schema.properties.action.properties).sort(), Object.keys(ACTION_SETTINGS).sort());
});
