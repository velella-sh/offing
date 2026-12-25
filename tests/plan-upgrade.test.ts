import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Ajv2020 } from "ajv/dist/2020.js";

import { renderPlanText } from "../src/plan-render.js";
import { planUpgrades } from "../src/plan-upgrade.js";
import type { Plan } from "../src/plan.js";
import type { RuntimePin } from "../src/upgrade/target-lifecycle.js";

const pin = (runtime: string, value: string, path: string): RuntimePin => ({
  runtime,
  value,
  normalized: value,
  path,
  line: 1,
  field: path,
});

const empty: Plan = {
  schema: "offing.plan.v1",
  waves: [],
  items: [],
  summary: { items: 0, waves: 0, bySeverity: { info: 0, low: 0, medium: 0, high: 0, critical: 0 } },
};

test("a runtime past its line gets the deadline, a target, a path and evidence", async () => {
  const upgrades = await planUpgrades([pin("nodejs", "18.19.0", ".nvmrc")], "2026-12-25");
  const [node] = upgrades;
  assert.equal(node?.deadline, "2025-04-30");
  assert.ok(node.target !== undefined && node.path.at(-1) === node.target);
  assert.ok(node.evidence.length > 0);

  const plan: Plan = { ...empty, upgrades };
  const schema = JSON.parse(await readFile("schemas/plan.v1.schema.json", "utf8")) as object;
  const validate = new Ajv2020().compile(schema);
  assert.equal(validate(plan), true, JSON.stringify(validate.errors));
  assert.match(renderPlanText(plan), /support ends 2025-04-30\n {4}Target: /u);
  assert.doesNotMatch(renderPlanText(plan), /may not be the best route/u);
  assert.match(renderPlanText({ ...empty, upgrades: [{ ...node, complete: false }] }), /may not be the best route/u);
});

test("supported, ambiguous and unreadable pins produce no upgrade", async () => {
  const pins = [
    pin("nodejs", "26.0.0", ".nvmrc"),
    { ...pin("nodejs", "18", "ci.yml"), ambiguous: true as const },
    pin("python", "3", ".python-version"),
    pin("ruby", "2.7.0", ".ruby-version"),
  ];
  assert.deepEqual(await planUpgrades(pins, "2026-12-25"), []);
});
