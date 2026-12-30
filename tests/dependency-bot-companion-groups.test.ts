import assert from "node:assert/strict";
import { test } from "node:test";
import { companionGroups } from "../src/dependency-bot-companion/groups.js";
import { reviewUpgrades } from "../src/upgrade-completeness/review.js";
import { occurrence } from "./dependency-bot-companion-fixture.js";

test("semantic transitions group the same way regardless of PR author and deduplicate only overlapping proposals", () => {
  const first = occurrence("actions/setup-node", "v4", "ci.yml");
  const second = occurrence("actions/checkout", "v5", "checkout.yml");
  const before = [first, second];
  const after = [
    { ...first, declared: "v5" },
    { ...second, declared: "v6" },
  ];
  const groups = reviewUpgrades(before, after);
  const group = groups.find(({ identity }) => identity === first.identity);
  assert.ok(group);
  const proposals = [
    { number: 42, upgrade: group, paths: ["ci.yml"] },
    { number: 42, upgrade: group, paths: ["ci.yml"] },
    { number: 43, upgrade: group, paths: ["elsewhere.yml"] },
    { number: 44, upgrade: { ...group, to: "v6" }, paths: ["ci.yml"] },
  ];
  const comparison = companionGroups(groups, proposals, [{ ...first, exception: "explicit-exception" }]);
  assert.equal(comparison.length, 2);
  assert.deepEqual(
    comparison.map(({ overlap }) => overlap),
    [[], [42]],
  );
  assert.deepEqual(comparison[1]?.exceptions, ["ci.yml:7 (explicit-exception)"]);
  assert.deepEqual(
    companionGroups(reviewUpgrades([...before].reverse(), [...after].reverse()), proposals),
    companionGroups(groups, proposals),
  );
});
