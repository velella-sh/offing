import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFile, chmod, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";

import type { ScanResult } from "../../src/domain.ts";

const [tarballArg, installedCli, actionBundle, scannerImage] = process.argv.slice(2);
if (!tarballArg || !installedCli || !actionBundle || !scannerImage) {
  throw new Error("Usage: node .github/scripts/acc-image-scan.ts <npm tarball> <installed CLI> <Action bundle> <scanner image>");
}

const fixtures = [
  {
    name: "node",
    ref: "docker.io/library/node@sha256:54f84b4cf8432b21aaffd5d3ce8d41e12cea0d10d33c09d2f3c9879d49d6b446",
    rules: ["nodejs.runtime.eol-24", "container.host-debian.eol-13"],
    packagePrefix: "pkg:deb/debian/",
  },
  {
    name: "alpine",
    ref: "docker.io/library/alpine@sha256:fd032399cd767f310a1d1274e81cab9f0fd8a49b3589eba2c3420228cd45b6a7",
    rules: ["container.host-alpine.eol-3.20-and-older"],
    packagePrefix: "pkg:apk/alpine/",
    platform: "linux/amd64",
  },
];
const cwd = await mkdtemp(join(tmpdir(), "offing-image-acceptance-"));
const env = { ...process.env, OFFING_DATA_VERSION: "bundled" };
const common = { cwd, env, encoding: "utf8", maxBuffer: 8 * 1024 ** 2, timeout: 180_000 } as const;
const bin = resolve(installedCli);
const bundle = resolve(actionBundle);
const scanner = scannerImage;

function scan(target: string, platform?: string, pull = false): ScanResult {
  const options = platform ? { ...common, env: { ...env, DOCKER_DEFAULT_PLATFORM: platform } } : common;
  return JSON.parse(execFileSync(bin, ["scan", "--image", target, "--json", ...(pull ? ["--image-pull"] : [])], options));
}

function evidence(report: ScanResult) {
  assert.equal(report.schemaVersion, "offing.scan.v1");
  assert.ok(report.data?.version);
  assert.ok(report.image?.components.length);
  return { data: report.data.version, components: report.image.components, findings: report.findings };
}

async function actionReport(archive: string): Promise<ScanResult> {
  const outputs = join(cwd, "action-outputs");
  await writeFile(outputs, "");
  const action = spawnSync(process.execPath, [bundle], {
    ...common,
    env: {
      GITHUB_WORKSPACE: cwd,
      RUNNER_TEMP: cwd,
      GITHUB_OUTPUT: outputs,
      INPUT_IMAGE: archive,
      INPUT_SARIF: "true",
      "INPUT_FAIL-ON-SEVERITY": "info",
      OFFING_DATA_VERSION: "bundled",
    },
  });
  assert.equal(action.status, 1, action.error?.message ?? action.stdout + action.stderr);
  const output = await readFile(outputs, "utf8");
  const report = output.match(/^report-path=(.+)$/m)?.[1];
  const sarif = output.match(/^sarif-path=(.+)$/m)?.[1];
  assert.ok(report && sarif, output);
  assert.match(await readFile(sarif, "utf8"), /offing-image/);
  return JSON.parse(await readFile(report, "utf8"));
}

async function checkFixture({ name, ref, rules, packagePrefix, platform }: (typeof fixtures)[number]): Promise<string> {
  const target = `image:${ref}`;
  const registry = scan(target, platform, process.env.OFFING_IMAGE_FIXTURE_LOCAL !== "1");
  const expected = evidence(registry);
  for (const rule of rules) {
    const finding = expected.findings.find(({ ruleId }) => ruleId === rule);
    assert.ok(finding?.sources.length, rule);
  }
  assert.ok(expected.components.some(({ kind, purl }) => kind === "package" && purl.startsWith(packagePrefix)));
  assert.deepEqual(evidence(scan(target, platform)), expected);

  const archive = `official-${name}.tar`;
  execFileSync("docker", ["image", "save", "--output", archive, ref], common);
  // mkdtemp is private on Linux; expose only the fixture to the non-root scanner.
  await chmod(join(cwd, archive), 0o644);
  const mount = `${join(cwd, archive)}:/workspace/${archive}:ro`;
  const docker = JSON.parse(execFileSync("docker", [
    "run", "--rm", "--network", "none", "--read-only", "-e", "OFFING_DATA_VERSION=bundled",
    "-v", mount, scanner, "scan", "--image", archive, "--json",
  ], common)) as ScanResult;
  assert.deepEqual(evidence(docker), expected);
  assert.deepEqual(evidence(scan(archive)), expected);
  assert.deepEqual(evidence(await actionReport(archive)), expected);
  return `- Fixture: ${ref}; Ebb ${expected.data}; findings: ${expected.findings.map(({ ruleId }) => ruleId).join(", ")}`;
}

try {
  const results = [];
  for (const fixture of fixtures) results.push(await checkFixture(fixture));
  const digest = createHash("sha256").update(await readFile(tarballArg)).digest("hex");
  const version = execFileSync(bin, ["--version"], common).trim();
  const commit = process.env.GITHUB_SHA ?? execFileSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).trim();
  const id = execFileSync("docker", ["image", "inspect", "--format", "{{.Id}}", scannerImage], common).trim();
  const summary = [
    "### acc-image-scan",
    "",
    `- npm artifact: ${basename(tarballArg)} (SHA-256 ${digest}); Offing ${version}; source ${commit}`,
    `- Scanner image: ${scannerImage} (${id}); Action bundle: ${actionBundle}`,
    ...results,
    "- Registry/local image, saved tarball, network-isolated Docker, and the Action agreed on the inventory and findings; the Action severity and SARIF checks passed.",
    "",
  ].join("\n");
  process.stdout.write(summary);
  if (process.env.GITHUB_STEP_SUMMARY) await appendFile(process.env.GITHUB_STEP_SUMMARY, summary);
} finally {
  await rm(cwd, { recursive: true, force: true });
}
