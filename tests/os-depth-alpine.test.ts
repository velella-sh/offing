import assert from "node:assert/strict";
import { test } from "node:test";

import { containerDetector } from "../src/detectors/container/index.js";
import { apk, tree } from "./os-depth-fixtures.js";

test("main and community packages of one Alpine branch differ", async () => {
  const root = await tree({
    "etc/os-release": "ID=alpine\nVERSION_ID=3.22.1\n",
    "lib/apk/db/installed": apk("nginx", "1.28.3-r12") + apk("redis", "8.0.4-r0"),
  });
  const { findings } = await containerDetector.analyze({ root });
  const byName = (name: string) => findings.find(({ ruleId }) => ruleId.startsWith(`distro.alpine.${name}.3.22`));
  assert.equal(byName("nginx")?.deadline, "2027-04-30");
  assert.match(byName("nginx")?.summary ?? "", /main repository/);
  assert.equal(byName("redis")?.deadline, "2025-11-01");
  assert.match(byName("redis")?.summary ?? "", /community repository/);
});

test("an Alpine install line is judged by the release its base image names", async () => {
  const root = await tree({ Dockerfile: "FROM alpine:3.22\nRUN apk add redis=8.0.4-r0\n" });
  const { findings } = await containerDetector.analyze({ root });
  assert.equal(findings.find(({ ruleId }) => ruleId.startsWith("distro.alpine.redis"))?.deadline, "2025-11-01");
});
