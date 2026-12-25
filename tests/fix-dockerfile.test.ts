import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { after, test } from "node:test";

import { builtInDetectors as detectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import type { Finding, ScanResult } from "../src/domain.js";
import { dockerfileBaseImageFixer } from "../src/fix/dockerfile.js";
import { buildReceipt } from "../src/receipt.js";
import { buildVerifyResult } from "../src/verify-result.js";

const fixtures = resolve("tests/fixtures/fix-dockerfile");
const temporaryRoots: string[] = [];

after(async () => {
  await Promise.all(temporaryRoots.map((root) => rm(root, { recursive: true, force: true })));
});

async function repository(files: Record<string, string>): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-fix-dockerfile-"));
  temporaryRoots.push(root);
  for (const [path, contents] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), contents);
  }
  return root;
}

function reasonOf(
  refusals: Array<{ path: string; line: number | undefined; reason: string }>,
  path: string,
  line: number,
): string | undefined {
  return refusals.find((refusal) => refusal.path === path && refusal.line === line)?.reason;
}

test("the fixer output matches the after fixture and refuses ambiguous, distro-changing and digest-pinned images", async () => {
  const before = await readFile(join(fixtures, "before.image.fixture"), "utf8");
  const after = await readFile(join(fixtures, "after.image.fixture"), "utf8");
  const compose = "services:\n  web:\n    image: node:20\n";
  const root = await repository({ Dockerfile: before, "deploy/compose.yaml": compose });
  const refusals: Array<{ path: string; line: number | undefined; reason: string }> = [];
  const patches = await dockerfileBaseImageFixer.plan(await scanRepository(root, detectors), (finding, reason) =>
    refusals.push({ path: finding.location.path, line: finding.location.line, reason }),
  );

  assert.deepEqual(
    patches.map((patch) => patch.path),
    ["deploy/compose.yaml", "Dockerfile"],
  );
  // renderDiff emits one hunk spanning the first to the last change, so rebuild the new side of it and compare with the fixture.
  const dockerfile = patches[1];
  const hunk = dockerfile!.diff.split("\n").slice(2);
  const start = Number(/^@@ -(\d+)/.exec(hunk[0]!)![1]) - 1;
  const rebuilt = hunk
    .slice(1)
    .filter((line) => !line.startsWith("-"))
    .map((line) => line.slice(1));
  assert.deepEqual(rebuilt, after.split("\n").slice(start, start + rebuilt.length));
  assert.ok(dockerfile!.diff.includes("\n-FROM node:20 AS build\n"));
  assert.ok(dockerfile!.diff.includes("\n+FROM node:24 AS build\n"));
  assert.ok(dockerfile!.diff.includes("\n+FROM --platform=linux/amd64 node:24 AS runtime\n"));

  assert.equal(reasonOf(refusals, "Dockerfile", 9), "The rule's replacement does not name a tag for this image.");
  assert.ok(dockerfile!.diff.includes("\n+FROM node:24-alpine AS edge\n"));
  assert.equal(
    reasonOf(refusals, "Dockerfile", 15),
    "The image is pinned by digest; rewriting the tag would leave the digest pointing at the old image.",
  );
  assert.equal(await readFile(join(root, "Dockerfile"), "utf8"), before);
  assert.equal(await readFile(join(root, "deploy", "compose.yaml"), "utf8"), compose);
});

test("the planned patch is idempotent: scanning the fixed file plans nothing", async () => {
  const root = await repository({ Dockerfile: await readFile(join(fixtures, "after.image.fixture"), "utf8") });
  assert.deepEqual(await dockerfileBaseImageFixer.plan(await scanRepository(root, detectors)), []);
});

test("a supported release line with a scheduled end of life is left alone", async () => {
  const root = await repository({ Dockerfile: "FROM node:22\n" });
  const refusals: string[] = [];
  const patches = await dockerfileBaseImageFixer.plan(await scanRepository(root, detectors), (_, reason) =>
    refusals.push(reason),
  );
  assert.deepEqual(patches, []);
  assert.deepEqual(refusals, []);
});

test("a scheduled end of support is left alone, because the line still works", async () => {
  const root = await repository({ Dockerfile: "FROM python:3.11\n" });
  const scan = await scanRepository(root, detectors);
  assert.ok(scan.findings.some((finding) => finding.ruleId.startsWith("container.python.")));
  const refusals: string[] = [];
  const patches = await dockerfileBaseImageFixer.plan(scan, (_, reason) => refusals.push(reason));
  assert.deepEqual(patches, []);
  assert.deepEqual(refusals, []);
});

test("a .NET image that is already out of support is refused, because its replacement names no tag", async () => {
  const root = await repository({ Dockerfile: "FROM mcr.microsoft.com/dotnet/sdk:8.0\n" });
  const refusals: string[] = [];
  const patches = await dockerfileBaseImageFixer.plan(await scanRepository(root, detectors), (_, reason) =>
    refusals.push(reason),
  );
  assert.deepEqual(patches, []);
  assert.deepEqual(refusals, ["The rule's replacement does not name a tag for this image."]);
});

test("a workflow job image judged by a runtime rule is refused instead of skipped", async () => {
  const root = await repository({
    ".github/workflows/ci.yml": [
      "jobs:",
      "  elixir:",
      "    container: elixir:1.14.3-alpine",
      "    steps:",
      "      - run: echo ok",
      "  otp:",
      "    container: elixir:1.16.3-otp-26.2.5-alpine",
      "    steps:",
      "      - run: echo ok",
      "  dotnet:",
      "    container: mcr.microsoft.com/dotnet/sdk:8.0",
      "    steps:",
      "      - run: echo ok",
      "",
    ].join("\n"),
  });
  const refusals: string[] = [];
  const patches = await dockerfileBaseImageFixer.plan(await scanRepository(root, detectors), (_, reason) =>
    refusals.push(reason),
  );
  assert.deepEqual(patches, []);
  assert.deepEqual(refusals, [
    "The rule's replacement does not name a tag for this image.",
    "The rule's replacement does not name a tag for this image.",
    "The rule's replacement does not name a tag for this image.",
  ]);
});

test("a replacement that names more than one tag is refused", async () => {
  const root = await repository({ Dockerfile: "FROM node:20\n" });
  const scan = await scanRepository(root, detectors);
  const finding = scan.findings.find((item) => item.ruleId.startsWith("container.node."))!;
  const refusals: string[] = [];
  const patches = await dockerfileBaseImageFixer.plan(
    { ...scan, findings: [{ ...finding, replacement: "A node image such as node:22 or node:24" }] },
    (_, reason) => refusals.push(reason),
  );
  assert.deepEqual(patches, []);
  assert.deepEqual(refusals, ["The rule's replacement names more than one tag; the target is ambiguous."]);
});

test("a Dockerfile without a trailing newline is left alone", async () => {
  const root = await repository({ Dockerfile: "FROM node:20" });
  const refusals: string[] = [];
  const patches = await dockerfileBaseImageFixer.plan(await scanRepository(root, detectors), (_, reason) =>
    refusals.push(reason),
  );
  assert.deepEqual(patches, []);
  assert.deepEqual(refusals, ["The file does not end with a newline."]);
});

test("the fixer refuses each unrewritable image with its own reason and never guesses a target", async () => {
  const root = await repository({
    Dockerfile: [
      "FROM node:22-alpine AS newer",
      "FROM node AS untagged",
      "FROM node:20 AS ambiguous",
      "FROM node:lts AS floating",
      "FROM node:20 AS unlined",
      "",
    ].join("\n"),
  });
  const finding = (line: number | undefined, summary: string, replacement: string): Finding =>
    ({
      id: `f${line ?? "none"}`,
      ruleId: "container.image.end-of-life",
      detector: "container",
      title: "Base image is end of life",
      summary,
      severity: "high",
      confidence: "exact",
      location: { path: "Dockerfile", ...(line === undefined ? {} : { line }) },
      replacement,
      sources: [],
    }) as Finding;
  const result = {
    schemaVersion: "offing.scan.v1",
    root,
    scannedAt: "2026-11-06T00:00:00.000Z",
    diagnostics: [],
    findings: [
      finding(1, "The base image uses node:22-alpine. Upgrade it.", "Use node:21-alpine"),
      finding(2, "The base image uses node. Upgrade it.", "Use node:22"),
      finding(3, "The base image uses node:20. Upgrade it.", "Use node:22 or node:24"),
      finding(4, "The base image uses node:lts. Upgrade it.", "Use node:22"),
      finding(undefined, "The base image uses node:20. Upgrade it.", "Use node:22"),
    ],
  } as ScanResult;
  const refusals: Array<{ line: number | undefined; reason: string }> = [];
  const patches = await dockerfileBaseImageFixer.plan(result, (found, reason) =>
    refusals.push({ line: found.location.line, reason }),
  );

  assert.deepEqual(patches, []);
  assert.equal(
    refusals.find((refusal) => refusal.line === 1)?.reason,
    'The rule\'s replacement tag "21-alpine" is not newer than the current tag "22-alpine".',
  );
  assert.equal(refusals.find((refusal) => refusal.line === 2)?.reason, "The image has no tag to rewrite.");
  assert.equal(
    refusals.find((refusal) => refusal.line === 3)?.reason,
    "The rule's replacement names more than one tag; the target is ambiguous.",
  );
  assert.equal(refusals.find((refusal) => refusal.line === 4)?.reason, "The image tag does not name a release line.");
  assert.equal(refusals.find((refusal) => refusal.line === undefined)?.reason, "The finding names no line to rewrite.");
});

const rewritten = async (files: Record<string, string>) => {
  const root = await repository(files);
  const refusals: string[] = [];
  const patches = await dockerfileBaseImageFixer.plan(await scanRepository(root, detectors), (_, reason) =>
    refusals.push(reason),
  );
  return {
    added: patches.flatMap((patch) =>
      patch.diff.split("\n").filter((line) => /^\+(?!\+\+).*(?:FROM|image:)/.test(line)),
    ),
    warnings: patches.flatMap((patch) => patch.warnings ?? []),
    refusals,
  };
};

test("a variant the new release publishes is kept without a warning", async () => {
  const result = await rewritten({ Dockerfile: "FROM node:20-bookworm-slim\n" });
  assert.deepEqual(result.added, ["+FROM node:24-bookworm-slim"]);
  assert.deepEqual(result.warnings, []);
});

test("an unpublished codename or Alpine minor moves to the next one and warns", async () => {
  const slim = await rewritten({ Dockerfile: "FROM node:20-bullseye-slim\n" });
  assert.deepEqual(slim.added, ["+FROM node:24-bookworm-slim"]);
  assert.match(slim.warnings.join(), /debian bullseye to bookworm/);
  const alpine = await rewritten({ Dockerfile: "FROM node:20-alpine3.19\n" });
  assert.deepEqual(alpine.added, ["+FROM node:24-alpine3.23"]);
  assert.match(alpine.warnings.join(), /alpine3\.19 to alpine3\.23/);
});

test("a Debian release moves to the next one in the same form", async () => {
  const result = await rewritten({ Dockerfile: "FROM debian:bullseye-slim\nFROM debian:11\n" });
  assert.deepEqual(result.added, ["+FROM debian:bookworm-slim", "+FROM debian:12"]);
  assert.equal(result.warnings.length, 2);
});

test("a variant with no published successor is refused", async () => {
  const result = await rewritten({ Dockerfile: "FROM node:20-buster\n" });
  assert.deepEqual(result.added, []);
  assert.deepEqual(result.refusals, ['Ebb lists no published "22" tag that keeps the "buster" variant.']);
});

test("Compose and Kubernetes manifest images are upgraded with the same variant", async () => {
  const compose = await rewritten({ "docker-compose.yml": "services:\n  web:\n    image: node:20-alpine\n" });
  assert.deepEqual(compose.added, ["+    image: node:24-alpine"]);
  const manifest = await rewritten({
    "k8s/deployment.yaml": [
      "apiVersion: apps/v1",
      "kind: Deployment",
      "spec:",
      "  template:",
      "    spec:",
      "      initContainers:",
      "        - image: node:20-bullseye",
      "          name: setup",
      "      containers:",
      "        - name: web",
      '          image: "node:20-bookworm-slim"',
      "",
    ].join("\n"),
    "values.yaml": "containers:\n  - image: node:20\n",
  });
  assert.deepEqual(manifest.added, ["+        - image: node:24-bookworm", '+          image: "node:24-bookworm-slim"']);
});

test("every committed sample is upgraded", async () => {
  const names = ["alpine.Dockerfile", "slim.Dockerfile", "debian.Dockerfile", "compose.yaml", "k8s/deployment.yaml"];
  const files: Record<string, string> = {};
  for (const name of names) {
    const stored = `${name.replace(/\.Dockerfile$/, ".image")}.fixture`;
    files[name] = await readFile(resolve("tests/fixtures/image-variant-bump", stored), "utf8");
  }
  const result = await rewritten(files);
  assert.equal(result.added.length, names.length);
  assert.deepEqual(result.refusals, []);
});

test("a Node.js fix moves past a line with an announced end of life, so the after-scan is clean", async () => {
  const root = await repository({ Dockerfile: "FROM node:20-alpine\n" });
  const before = await scanRepository(root, detectors);
  const patches = await dockerfileBaseImageFixer.plan(before);
  assert.ok(patches[0]!.diff.includes("\n+FROM node:24-alpine"));
  await writeFile(join(root, "Dockerfile"), "FROM node:24-alpine\n");
  const rescan = await scanRepository(root, detectors);
  const receipt = buildVerifyResult(buildReceipt(before, rescan), before, rescan);
  assert.equal(receipt.verdict, "passed");
});
