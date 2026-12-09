import assert from "node:assert/strict";
import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

import { diagnoseEnvironment, renderDoctorText } from "../src/doctor.js";

const temporaryRoots: string[] = [];

after(async () => {
  await Promise.all(temporaryRoots.map((root) => rm(root, { recursive: true, force: true })));
});

async function installationFixture(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-doctor-"));
  temporaryRoots.push(root);
  await mkdir(join(root, "dist", "src"), { recursive: true });
  await mkdir(join(root, "skills", "offing"), { recursive: true });
  await writeFile(
    join(root, "package.json"),
    JSON.stringify({
      name: "@velella/offing",
      engines: { node: ">=22" },
      bin: { offing: "dist/src/cli.js" },
    }),
  );
  await writeFile(join(root, "dist", "src", "cli.js"), "");
  await writeFile(join(root, "skills", "offing", "SKILL.md"), "---\nname: offing\ndescription: Test fixture\n---\n");
  return root;
}

test("doctor produces deterministic local text and JSON-ready results", async () => {
  const installationRoot = await installationFixture();
  const options = {
    installationRoot,
    environment: {},
    nodeVersion: "22.12.0",
    platform: "linux" as const,
  };
  const first = await diagnoseEnvironment(installationRoot, options);
  const second = await diagnoseEnvironment(installationRoot, options);

  assert.deepEqual(first, second);
  assert.equal(first.schemaVersion, "offing.doctor.v1");
  assert.equal(first.context.kind, "local");
  assert.equal(first.summary.status, "ready-with-warnings");
  assert.equal(first.summary.failed, 0);
  assert.match(renderDoctorText(first), /no repository data was uploaded/i);
});

test("doctor validates GitHub Actions and GitLab CI workspaces", async () => {
  const installationRoot = await installationFixture();
  const github = await diagnoseEnvironment(installationRoot, {
    installationRoot,
    environment: { GITHUB_ACTIONS: "true", GITHUB_WORKSPACE: installationRoot },
    nodeVersion: "22.12.0",
    platform: "linux",
  });
  assert.equal(github.context.kind, "github-actions");
  assert.equal(github.checks.find((check) => check.category === "ci")?.status, "pass");

  const gitlab = await diagnoseEnvironment(installationRoot, {
    installationRoot,
    environment: { GITLAB_CI: "true", CI_PROJECT_DIR: installationRoot },
    nodeVersion: "22.12.0",
    platform: "linux",
  });
  assert.equal(gitlab.context.kind, "gitlab-ci");
  assert.equal(gitlab.checks.find((check) => check.category === "ci")?.status, "pass");
});

test("doctor failures include concrete remediation", async () => {
  const installationRoot = await installationFixture();
  const result = await diagnoseEnvironment(installationRoot, {
    installationRoot,
    environment: { GITHUB_ACTIONS: "true" },
    nodeVersion: "20.18.0",
    platform: "linux",
  });
  const failures = result.checks.filter((check) => check.status === "fail");

  assert.equal(result.summary.status, "not-ready");
  assert.ok(failures.length >= 2);
  assert.ok(failures.every((check) => Boolean(check.remediation)));
});

test("an incomplete installation fails the package, MCP, skill, and plugin checks with remediation", async () => {
  const empty = await mkdtemp(join(tmpdir(), "offing-doctor-empty-"));
  temporaryRoots.push(empty);
  const options = { installationRoot: empty, environment: {}, nodeVersion: "22.12.0", platform: "linux" as const };
  const result = await diagnoseEnvironment(empty, options);
  const status = Object.fromEntries(result.checks.map((check) => [check.id, check.status]));
  assert.deepEqual(status, {
    "runtime.node": "pass",
    "package.installation": "fail",
    "mcp.stdio-server": "fail",
    "skill.portable-bundle": "fail",
    "plugin.foundation": "fail",
    "ci.environment": "pass",
  });
  const mcp = result.checks.find((check) => check.id === "mcp.stdio-server");
  assert.match(mcp?.details ?? "", /not declared/);
  assert.equal(result.summary.status, "not-ready");
  assert.equal(result.summary.failed, 4);
  const text = renderDoctorText(result);
  assert.match(text, /\[FAIL\] plugin: Plugin prerequisites are incomplete\./);
  assert.match(text, /Next: Repair the failed MCP and Skill checks/);

  // A declared but unbuilt entry point and a skill without Offing frontmatter are reported precisely.
  const partial = await installationFixture();
  await rm(join(partial, "dist", "src", "cli.js"));
  await writeFile(join(partial, "skills", "offing", "SKILL.md"), "# Not a skill\n");
  const missing = await diagnoseEnvironment(partial, { ...options, installationRoot: partial });
  assert.equal(missing.checks.find((check) => check.id === "package.installation")?.status, "pass");
  assert.equal(
    missing.checks.find((check) => check.id === "mcp.stdio-server")?.details,
    "Missing built entry: dist/src/cli.js",
  );
  assert.equal(missing.checks.find((check) => check.id === "skill.portable-bundle")?.status, "fail");
});

test("a CI workspace variable that is missing or names a file fails the CI check", async () => {
  const installationRoot = await installationFixture();
  const file = join(installationRoot, "package.json");
  for (const environment of [
    { GITHUB_ACTIONS: "true", GITHUB_WORKSPACE: join(installationRoot, "missing") },
    { GITLAB_CI: "true", CI_PROJECT_DIR: file },
  ]) {
    const result = await diagnoseEnvironment(installationRoot, {
      installationRoot,
      environment,
      nodeVersion: "22.12.0",
      platform: "linux",
    });
    const ci = result.checks.find((check) => check.category === "ci");
    assert.equal(ci?.status, "fail");
    assert.match(ci?.summary ?? "", /workspace is unavailable/);
    assert.match(ci?.remediation ?? "", /GITHUB_WORKSPACE|CI_PROJECT_DIR/);
  }
});
