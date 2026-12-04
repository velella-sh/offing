import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import { validateRegistryV2 } from "ebb-legacy/registry";

export async function legacyRegistry(ecosystem: string) {
  return validateRegistryV2(JSON.parse(await readFile(`node_modules/ebb-legacy/registry/${ecosystem}.json`, "utf8")));
}

/** Retain coverage for the previously curated migration packets as Ebb adds evidence-only rules. */
export async function curatedRules(rules: readonly RegistryV2Rule[], ecosystem: string) {
  const grouped = new Map(rules.map((rule) => [rule.id, rule]));
  return (await legacyRegistry(ecosystem)).rules
    .filter((rule) => rule.migration)
    .map(({ id }) => {
      const current = grouped.get(id);
      assert.ok(current, `Missing previously curated rule ${id}`);
      return current;
    });
}
