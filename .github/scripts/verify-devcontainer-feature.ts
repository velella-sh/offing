// Builds a clean Dev Container with the Offing feature and checks `offing --version`.
//   node .github/scripts/verify-devcontainer-feature.ts <expected-version> [--published <ref> | --tarball <tgz>]
// Without --published the feature in this checkout is used. Needs Docker and `npm ci`.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, cpSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: { published: { type: "string" }, tarball: { type: "string" } },
});
const [expected] = positionals;
assert.ok(expected, "usage: verify-devcontainer-feature <expected-version> [--published <ref> | --tarball <tgz>]");

const workspace = mkdtempSync(join(tmpdir(), "offing-devcontainer-"));
const config = join(workspace, ".devcontainer");
mkdirSync(config);
copyFileSync("tests/fixtures/smoke/package.json.fixture", join(workspace, "package.json"));
if (!values.published) {
  cpSync("integrations/devcontainer/offing", join(config, "offing"), { recursive: true });
  if (values.tarball) copyFileSync(values.tarball, join(config, "offing", "offing.tgz"));
}
writeFileSync(
  join(config, "devcontainer.json"),
  JSON.stringify({
    image: "mcr.microsoft.com/devcontainers/base:bookworm",
    features: { [values.published ?? "./offing"]: { version: expected, scanOnCreate: true } },
  }),
);

const cli = resolve("node_modules/@devcontainers/cli/devcontainer.js");
// The flag goes before `exec`'s command, which takes every argument after it.
const devcontainer = (verb: string, ...args: string[]): string =>
  execFileSync(process.execPath, [cli, verb, "--workspace-folder", workspace, ...args], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
    maxBuffer: 64 * 1024 * 1024,
  });

let container: string | undefined;
try {
  // `up` prints the lifecycle command output on stderr and the result as JSON on stdout.
  const up: unknown = JSON.parse(devcontainer("up").trim().split("\n").at(-1) ?? "");
  assert.ok(up && typeof up === "object" && "containerId" in up && typeof up.containerId === "string");
  container = up.containerId;
  assert.equal(devcontainer("exec", "offing", "--version").trim(), expected);
  assert.equal(devcontainer("exec", "cat", "/usr/local/share/offing/post-create.sh"), "#!/bin/sh\noffing scan\n");
  console.log(`devcontainer feature OK: offing --version is ${expected}`);
} finally {
  if (container) execFileSync("docker", ["rm", "--force", container], { stdio: "ignore" });
}
