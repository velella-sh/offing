import assert from "node:assert/strict";
import { test } from "node:test";

import { validateConfig } from "../src/config.js";
import { containerDetector } from "../src/detectors/container/index.js";
import type { Finding } from "../src/domain.js";
import { scanRepository } from "../src/engine/index.js";
import { tree } from "./os-depth-fixtures.js";

const pro = { provider: "ubuntu-pro", entitlement: "active" };

async function scan(files: Record<string, string>, support?: object[]) {
  const root = await tree({ ...files, ...(support ? { ".offing.json": JSON.stringify({ support }) } : {}) });
  return scanRepository(root, [containerDetector], { noCache: true, scannedAt: "2026-07-01T00:00:00.000Z" });
}

const find = (findings: readonly Finding[], prefix: string) => findings.find(({ ruleId }) => ruleId.startsWith(prefix));

test("Debian extended support moves an image date only when it is declared", async () => {
  const files = { Dockerfile: "FROM debian:11\n" };
  const without = find((await scan(files)).findings, "container.debian");
  assert.equal(without?.deadline, "2026-08-31");
  const declared = find(
    (await scan(files, [{ provider: "debian-elts", entitlement: "active" }])).findings,
    "container.debian",
  );
  assert.equal(declared?.deadline, "2031-06-30");
  assert.deepEqual(declared?.support, { provider: "debian-elts" });
});

test("an invalid support declaration is rejected with a clear message", () => {
  const reject = (support: unknown, message: RegExp) => assert.throws(() => validateConfig({ support }), message);
  reject({}, /expected an array/);
  reject([{ entitlement: "active" }], /"provider" is required/);
  reject([{ provider: "ubuntu-pro" }], /"entitlement" must be/);
  reject([{ ...pro, build: "1" }], /unknown field "build"/);
});
