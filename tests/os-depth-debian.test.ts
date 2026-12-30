import assert from "node:assert/strict";
import { test } from "node:test";

import { containerDetector } from "../src/detectors/container/index.js";
import { dpkg, tree } from "./os-depth-fixtures.js";

async function findings(release: string, name: string, version: string) {
  const root = await tree({ "etc/os-release": release, "var/lib/dpkg/status": dpkg(name, version) });
  return (await containerDetector.analyze({ root })).findings.filter(({ ruleId }) => ruleId.startsWith("distro."));
}

test("an excepted Debian build is reported apart from the distribution", async () => {
  const bullseye = "ID=debian\nVERSION_ID=11\nVERSION_CODENAME=bullseye\n";
  const [chromium] = await findings(bullseye, "chromium-common", "120.0.6099.224-1~deb11u1");
  assert.equal(chromium?.deadline, "2024-01-23");
  assert.match(chromium?.summary ?? "", /debian bullseye/);
});

test("a Debian release named only by number is still judged", async () => {
  const [dnsdist] = await findings("ID=debian\nVERSION_ID=12\n", "dnsdist", "1.7.3-2");
  assert.equal(dnsdist?.deadline, "2025-10-01");
});

test("an Ubuntu universe package without standard support is reported for its release", async () => {
  const [redis] = await findings("ID=ubuntu\nVERSION_ID=24.04\n", "redis", "5:7.0.15-1build2");
  assert.equal(redis?.deadline, "2024-04-25");
});
