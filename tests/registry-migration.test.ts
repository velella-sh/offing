import { parseRegistry } from "../src/parse-registry.js";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";

import { isDeprecationRule, isMigrationGuidance } from "../src/sdk.js";
import { legacyRegistry } from "./ebb-legacy-fixtures.js";

const registryPaths = [
  "registry/github-actions.json",
  "registry/nodejs.json",
  "registry/npm.json",
  "registry/python.json",
];

test("curated migration guidance is retained and valid in the bundled data", async () => {
  let ruleCount = 0;

  for (const registryPath of registryPaths) {
    const ecosystem = registryPath.slice("registry/".length, -".json".length);
    const legacy = new Set(
      (await legacyRegistry(ecosystem)).rules.filter((rule) => rule.migration).map(({ id }) => id),
    );
    const registry = parseRegistry(await readFile(resolve("node_modules/@velella/ebb", registryPath), "utf8")) as {
      rules: unknown[];
    };

    assert.ok(Array.isArray(registry.rules), `${registryPath} must contain rules`);
    for (const rule of registry.rules) {
      assert.ok(isDeprecationRule(rule), `${registryPath} contains an invalid rule`);
      if (legacy.delete(rule.id)) assert.ok(rule.migration, `${rule.id} is missing migration guidance`);
      if (rule.migration) assert.ok(isMigrationGuidance(rule.migration), `${rule.id} has invalid migration guidance`);
      ruleCount += 1;
    }
    assert.deepEqual([...legacy], []);
  }

  assert.ok(ruleCount >= registryPaths.length, "the bundled registries contain reviewed rules");
});
