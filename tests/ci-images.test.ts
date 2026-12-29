import { parseRegistry } from "../src/parse-registry.js";
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { after, test } from "node:test";

import { boundsCheck } from "../src/conformance/checks/bounds.js";
import { determinismCheck } from "../src/conformance/checks/determinism.js";
import { evidenceCheck } from "../src/conformance/checks/evidence.js";
import { malformedInputCheck } from "../src/conformance/checks/malformed.js";
import { zeroFindingsCheck } from "../src/conformance/checks/zero.js";
import { runDetectorConformance } from "../src/conformance/index.js";
import { CiImagesDetector } from "../src/detectors/ci-images/index.js";
import { containerDetector } from "../src/detectors/container/index.js";
import { loadImageRules } from "../src/detectors/container/image-lifecycle.js";
import { withForecastVersion } from "../src/forecast-version.js";
import { scanRepository } from "../src/engine/index.js";
import { createMigrationPacket, validateMigrationPacket } from "../src/migration-packet.js";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import type { DetectorFinding } from "../src/sdk.js";

const fixtures = resolve("tests/fixtures/ci-images");
const detector = new CiImagesDetector();
const temporaryRoots: string[] = [];

after(async () => {
  await Promise.all(temporaryRoots.map((root) => rm(root, { recursive: true, force: true })));
});

async function repository(files: Record<string, string>): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-ci-images-"));
  temporaryRoots.push(root);
  for (const [path, contents] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), contents);
  }
  return root;
}

function expected(rule: RegistryV2Rule, path: string, line: number, summary: string): DetectorFinding {
  return {
    id: `${rule.id}:${path}:${line}`,
    ruleId: rule.id,
    title: rule.title,
    summary,
    severity: rule.severity,
    location: { path, line },
    ...(rule.replacement ? { replacement: rule.replacement } : {}),
    ...(rule.deadline ? { deadline: rule.deadline } : {}),
    ...(rule.migration ? { migration: rule.migration } : {}),
    sources: rule.sources,
  };
}

async function imageFinding(id: string, path: string, line: number, value: string, service: string, version: string) {
  const rule = (await loadImageRules()).all.find((item) => item.id === id)!;
  const summary = `${path} uses ${value}. This is about the software inside the image, not a ${service} retirement. ${rule.summary}`;
  return withForecastVersion(expected(rule, path, line, summary), version);
}

const positiveImageFindings = async () =>
  Promise.all([
    imageFinding("container.node.eol-21-and-older", ".circleci/config.yml", 7, "cimg/node:14.21", "CircleCI", "14.21"),
    imageFinding(
      "container.python.eol-3.10-and-older",
      ".circleci/config.yml",
      18,
      "cimg/python:3.8",
      "CircleCI",
      "3.8",
    ),
    imageFinding("container.node.eol-21-and-older", ".gitlab-ci.yml", 1, "node:16.20.2", "GitLab CI", "16.20.2"),
    imageFinding("container.postgres.eol-13-and-older", ".gitlab-ci.yml", 4, "postgres:12.17", "GitLab CI", "12.17"),
    imageFinding("container.redis.eol-6.2-and-older", ".gitlab-ci.yml", 5, "redis:6.2.14", "GitLab CI", "6.2.14"),
    imageFinding("container.python.eol-3.10-and-older", ".gitlab-ci.yml", 8, "python:3.9.18", "GitLab CI", "3.9.18"),
  ]);

test("ci-images passes detector conformance on every fixture", async () => {
  const rules = validateRegistryV2(
    parseRegistry(await readFile("node_modules/@velella/ebb/registry/ci-images.json", "utf8")),
  ).rules;
  const ubuntu2004 = rules.find((rule) => rule.id === "ci-images.azure-pipelines.ubuntu-20.04")!;
  const windows2019 = rules.find((rule) => rule.id === "ci-images.azure-pipelines.windows-2019")!;
  await runDetectorConformance({
    detector,
    fixtures: [
      {
        name: "ci-images positive",
        root: resolve(fixtures, "positive"),
        expectedFindings: [
          ...(await positiveImageFindings()),
          expected(
            ubuntu2004,
            "azure-pipelines.yml",
            2,
            `azure-pipelines.yml uses vmImage ubuntu-20.04. ${ubuntu2004.summary}`,
          ),
          expected(
            windows2019,
            "azure-pipelines.yml",
            7,
            `azure-pipelines.yml uses vmImage windows-2019. ${windows2019.summary}`,
          ),
        ],
      },
    ],
    checks: [determinismCheck, evidenceCheck, boundsCheck],
  });
  await runDetectorConformance({
    detector,
    fixtures: [
      {
        name: "ci-images negative",
        root: resolve(fixtures, "negative"),
        expectedFindings: [],
      },
      {
        name: "ci-images zero",
        root: resolve(fixtures, "zero"),
        expectedFindings: [],
      },
    ],
    checks: [determinismCheck, evidenceCheck, boundsCheck, zeroFindingsCheck],
  });
  await runDetectorConformance({
    detector,
    fixtures: [
      {
        name: "ci-images malformed",
        root: resolve(fixtures, "malformed"),
        expectedFindings: [],
      },
    ],
    checks: [malformedInputCheck],
  });
});

const ubuntuRule: RegistryV2Rule = {
  id: "ci-images.azure-pipelines.ubuntu-20.04",
  ecosystem: "ci-images",
  purl: "pkg:generic/azure-pipelines/ubuntu-image",
  vers: "vers:intdot/20.04",
  event: "removed",
  title: "Ubuntu 20.04 hosted image is retired",
  summary: "The Ubuntu 20.04 hosted image was retired.",
  severity: "high",
  replacement: "ubuntu-latest",
  sources: [
    {
      title: "Microsoft-hosted image deprecation schedule",
      url: "https://learn.microsoft.com/azure/devops/pipelines/agents/hosted-deprecation-schedule",
    },
  ],
  provenance: {
    observedAt: "2026-10-18",
    reviewedAt: "2026-10-18",
    reviewer: "test",
    method: "manual",
  },
};

const rule = (id: string, family: string, version: string): RegistryV2Rule => ({
  id,
  ecosystem: "ci-images",
  purl: `pkg:generic/azure-pipelines/${family}-image`,
  vers: `vers:intdot/${version}`,
  event: "removed",
  title: `${family} ${version} hosted image is retired`,
  summary: `The ${family} ${version} hosted image was retired.`,
  severity: "high",
  replacement: "latest",
  sources: [
    {
      title: "Microsoft-hosted image deprecation schedule",
      url: "https://learn.microsoft.com/azure/devops/pipelines/agents/hosted-deprecation-schedule",
    },
  ],
  provenance: {
    observedAt: "2026-10-18",
    reviewedAt: "2026-10-18",
    reviewer: "test",
    method: "manual",
  },
});

test("an Azure vmImage matches a rule for its image family and version", async () => {
  const findings = await new CiImagesDetector(async () => [ubuntuRule]).scan({
    root: resolve(fixtures, "positive"),
  });
  assert.deepEqual(
    findings
      .filter((finding) => finding.location.path === "azure-pipelines.yml")
      .map((finding) => [finding.ruleId, finding.location.path, finding.location.line]),
    [["ci-images.azure-pipelines.ubuntu-20.04", "azure-pipelines.yml", 2]],
  );
});

test("Azure vmImage matching is case-insensitive and rejects suffixes", async () => {
  const root = await repository({
    "azure-pipelines.yml": `jobs:\n  - job: A\n    pool:\n      vmImage: Ubuntu-22.04\n  - job: B\n    pool:\n      vmImage: MACOS-14\n  - job: C\n    pool:\n      vmImage: ubuntu-22.04-arm64\n`,
  });
  const findings = await new CiImagesDetector(async () => [
    rule("ci-images.azure-pipelines.ubuntu-22.04", "ubuntu", "22.04"),
    rule("ci-images.azure-pipelines.macos-14", "macos", "14"),
  ]).scan({ root });
  assert.deepEqual(
    findings.map((finding) => [finding.ruleId, finding.location.line]),
    [
      ["ci-images.azure-pipelines.ubuntu-22.04", 4],
      ["ci-images.azure-pipelines.macos-14", 7],
    ],
  );
});

test("GitLab and CircleCI images are judged by the software inside them, once each", async () => {
  const analysis = await detector.analyze({
    root: resolve(fixtures, "positive"),
  });
  assert.deepEqual(
    analysis.findings.map((finding) => finding.id),
    [
      ...(await positiveImageFindings()).map((finding) => finding.id),
      "ci-images.azure-pipelines.ubuntu-20.04:azure-pipelines.yml:2",
      "ci-images.azure-pipelines.windows-2019:azure-pipelines.yml:7",
    ],
  );
  assert.deepEqual(
    analysis.unclassified.map((item) => [item.location.line, item.reason]),
    [
      [3, "orb-not-resolved"],
      [12, "no lifecycle rule covers this image"],
      [21, "no lifecycle rule covers this image"],
    ],
  );
  const both = await scanRepository(resolve(fixtures, "positive"), [detector, containerDetector]);
  assert.equal(both.findings.length, analysis.findings.length);
});

test("floating, untracked and supported CircleCI and GitLab images are never findings", async () => {
  const root = await repository({
    ".gitlab-ci.yml": "image: node:lts\nservices:\n  - acme/tool:1\n  - node:24\n",
    ".circleci/config.yml": "jobs:\n  a:\n    docker:\n      - image: cimg/node:14.21-browsers\n",
  });
  const analysis = await detector.analyze({ root });
  assert.deepEqual(
    analysis.findings.map((finding) => finding.id),
    ["container.node.eol-21-and-older:.circleci/config.yml:4"],
  );
  assert.deepEqual(
    analysis.unclassified.map((item) => item.reference),
    ["node:lts", "acme/tool:1"],
  );
});

test("every curated ci-images rule has migration guidance with real verification commands", async () => {
  const rules = validateRegistryV2(
    parseRegistry(await readFile("node_modules/@velella/ebb/registry/ci-images.json", "utf8")),
  ).rules;
  assert.equal(rules.length, 5);
  for (const rule of rules) {
    assert.ok(rule.migration && rule.migration.constraints.length >= 1 && rule.migration.steps.length >= 1, rule.id);
    assert.ok(
      rule.migration.verification.some((check) => check.command === "gitlab-ci-lint || circleci config validate"),
      rule.id,
    );
  }
});

test("a migration packet for an Azure hosted-image finding names the file, steps, and verification", async () => {
  const result = await scanRepository(resolve(fixtures, "positive"), [detector]);
  const finding = result.findings.find(
    (item) => item.id === "ci-images.azure-pipelines.ubuntu-20.04:azure-pipelines.yml:2",
  );
  assert.ok(finding);
  const packet = validateMigrationPacket(createMigrationPacket(result, finding.id));
  assert.ok(packet.affectedFiles.includes("azure-pipelines.yml"));
  assert.ok(packet.steps.some((step) => step.id === "retarget-vm-image"));
  assert.ok(packet.steps.some((step) => step.id === "align-vm-image-surfaces"));
  assert.ok(packet.verification.some((check) => check.command === "gitlab-ci-lint || circleci config validate"));
});

test("Jenkins, Bitbucket, Travis, Buildkite, Woodpecker, Drone and Cloud Build are read", async () => {
  const analysis = await detector.analyze({ root: resolve(fixtures, "more-ci") });
  const found: Record<string, number[]> = {};
  for (const { location } of analysis.findings) (found[location.path] ??= []).push(location.line ?? 0);
  assert.deepEqual(found, {
    ".buildkite/pipeline.yml": [5, 11],
    ".drone.yml": [4, 9],
    ".travis.yml": [1, 4, 8, 9],
    ".woodpecker/build.yaml": [3, 6],
    "bitbucket-pipelines.yml": [1, 5, 11],
    "cloudbuild.yaml": [2],
    Jenkinsfile: [3, 6, 12],
  });
  assert.deepEqual(
    analysis.unclassified.map((item) => [item.location.path, item.location.line, item.reference]),
    [
      [".travis.yml", 5, "node lts/*"],
      ["bitbucket-pipelines.yml", 15, "$IMAGE"],
      ["cloudbuild.yaml", 4, "gcr.io/cloud-builders/docker"],
      ["cloudbuild.yaml", 5, "$_BUILDER"],
      ["Jenkinsfile", 13, "node:${NODE}"],
      ["Jenkinsfile", 14, "node:$"],
    ],
  );
  assert.match(
    analysis.findings.find((finding) => finding.location.path === ".travis.yml" && finding.location.line === 4)
      ?.summary ?? "",
    /uses node 14\. This is about the runtime version, not a Travis CI retirement\./,
  );
});

test("ci-images does not read CI files vendored under bower_components", async () => {
  const travis = "language: node_js\nnode_js:\n  - 0.10\n";
  const root = await repository({ ".travis.yml": travis, "assets/bower_components/Flot/.travis.yml": travis });
  const findings = await detector.scan({ root });
  assert.deepEqual(
    findings.map((finding) => finding.location.path),
    [".travis.yml"],
  );
});
