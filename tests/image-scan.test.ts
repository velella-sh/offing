import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { gzipSync } from "node:zlib";
import { Ajv2020 } from "ajv/dist/2020.js";
import { Pack, WriteEntry } from "tar";

import { runGitHubAction } from "../src/github-action.js";
import { parseImageInput } from "../src/github-action/inputs.js";
import { scanImage } from "../src/image-scan/index.js";
import type { ScanResult } from "../src/domain.js";
import { runCli } from "./cli-runner.js";

const request = JSON.stringify({ name: "request", version: "2.88.2" });
const manifest = JSON.stringify([{ Config: "config.json", Layers: ["base.tar", "top.tar"] }]);

async function tar(records: Record<string, string | Buffer | WriteEntry>): Promise<Buffer> {
  const pack = new Pack({ portable: true });
  for (const [path, content] of Object.entries(records)) {
    pack.add(content instanceof WriteEntry ? content : new WriteEntry({ path }, content));
  }
  pack.end();
  const chunks: Uint8Array[] = [];
  for await (const chunk of pack) chunks.push(chunk);
  return Buffer.concat(chunks);
}

async function fixture(root: string): Promise<string> {
  const base = await tar({
    "etc/os-release": 'ID=debian\nVERSION_ID="10"\n',
    "usr/local/bin/node": "inert test file",
    "app/node_modules/request/package.json": request,
    "old/node_modules/request/package.json": request,
    "opaque/node_modules/request/package.json": request,
    "var/lib/dpkg/status":
      "Package: bash\nStatus: install ok installed\nVersion: 5.2.15-2\n\nPackage: omitted\nStatus: deinstall ok config-files\nVersion: 1\n",
  });
  const top = await tar({
    "etc/os-release": 'ID=alpine\nVERSION_ID="3.18.12"\n',
    "old/.wh.node_modules": "",
    "opaque/.wh..wh..opq": "",
    "opaque/node_modules/ok/package.json": JSON.stringify({ name: "ok", version: "1.0.0" }),
    "lib/apk/db/installed": "P:busybox\nV:1.36.1-r1\n\nP:ignored\n",
    "usr/lib/python3.11/site-packages/adal-1.dist-info/METADATA": "Name: adal\nVersion: 1.2.7\n",
    "usr/lib/python3.11/site-packages/bad.dist-info/METADATA": "Name: bad name\nVersion: 1\n",
    "app/node_modules/bad/package.json": "not JSON",
  });
  const archive = join(root, "fixture.tar.gz");
  const config = JSON.stringify({
    os: "linux",
    config: { Env: ["NODE_VERSION=22.0.0", false, "NODE_VERSION=18.20.8"] },
  });
  // Members need not appear in manifest order. Test gzip at both archive levels.
  await writeFile(
    archive,
    gzipSync(
      await tar({ "top.tar": gzipSync(top), "base.tar": base, "config.json": config, "manifest.json": manifest }),
    ),
  );
  return archive;
}

test("scan image tarball through CLI and Action with the same lifecycle evidence", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-image-test-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const archive = await fixture(root);
  const cli = await runCli(["scan", "--image", "fixture.tar.gz", "--json", "--fail-on", "high"], { cwd: root });
  assert.equal(cli.code, 1, cli.stderr);
  const result: ScanResult = JSON.parse(cli.stdout);
  const schema: object = JSON.parse(await readFile("schemas/scan.v1.schema.json", "utf8"));
  const validate = new Ajv2020({ strict: false, validateFormats: false }).compile(schema);
  assert.ok(validate(result), JSON.stringify(validate.errors));
  assert.ok(result.data?.version);
  assert.deepEqual(
    result.image?.components
      .filter(({ kind }) => kind === "os" || kind === "runtime")
      .map(({ purl, version, status }) => [purl, version, status]),
    [
      ["pkg:generic/alpine", "3.18.12", "affected"],
      ["pkg:generic/nodejs", "18.20.8", "affected"],
    ],
  );
  assert.equal(result.image?.components.filter(({ purl }) => purl === "pkg:npm/request").length, 1);
  for (const purl of ["pkg:apk/alpine/busybox", "pkg:deb/alpine/bash", "pkg:pypi/adal", "pkg:npm/ok"]) {
    assert.ok(
      result.image?.components.some((component) => component.purl === purl),
      purl,
    );
  }
  const found = result.findings.find(({ ruleId }) => ruleId === "npm.package.request.deprecated");
  assert.ok(found);
  assert.deepEqual(found.location, { path: "app/node_modules/request/package.json", jsonPointer: "/version" });
  assert.ok(found.sources[0]?.url.startsWith("https://"));
  const text = await runCli(["scan", "--image", archive], { cwd: root });
  assert.equal(text.code, 0, text.stderr);
  assert.ok(result.image);
  const { components } = result.image;
  const unknown = components.filter(({ status }) => status === "no-data").length;
  assert.ok(text.stdout.includes(`Image: ${JSON.stringify(archive)}`));
  assert.match(text.stdout, /OS: pkg:generic\/alpine@3\.18\.12/);
  assert.match(text.stdout, /Runtime: pkg:generic\/nodejs@18\.20\.8/);
  assert.ok(
    text.stdout.includes(
      `Components checked: ${components.length} (${unknown} without lifecycle data; use JSON for details)`,
    ),
  );
  assert.doesNotMatch(text.stdout, /Runtime: pkg:apk\//);

  const reportPath = join(root, "report.json");
  const action = await runGitHubAction({
    root,
    image: { target: "fixture.tar.gz" },
    reportPath,
    failOnSeverity: "high",
    sarifPath: join(root, "report.sarif"),
  });
  assert.ok(action.failed);
  assert.deepEqual(action.annotations, []);
  assert.deepEqual(action.result.findings, result.findings);
  assert.deepEqual(action.result.image, result.image);
  assert.match(await readFile(join(root, "report.sarif"), "utf8"), /offing-image/);
});

test("report the coverage gap for an image without supported metadata", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-image-empty-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  await writeFile(
    join(root, "empty.tar"),
    await tar({
      "manifest.json": JSON.stringify([{ Config: "config.json", Layers: [] }]),
      "config.json": '{"os":"linux"}',
    }),
  );
  const text = await runCli(["scan", "--image", "empty.tar"], { cwd: root });
  assert.equal(text.code, 0, text.stderr);
  assert.match(text.stdout, /Components checked: 0 \(0 without lifecycle data/);
  assert.match(text.stdout, /No lifecycle findings for the observed image components\./);
  assert.match(text.stdout, /No supported OS, runtime or package metadata was identified/);
});

test("rejects unsafe and incomplete image inputs before reporting a clean result", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-image-invalid-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  await assert.rejects(scanImage({ target: root }), /regular image archive/);
  await assert.rejects(scanImage({ target: "image:--help" }), /literal Docker image reference/);
  await assert.rejects(scanImage({ target: "fixture.tar", pull: true }), /pulling requires/);
  const cases: { members: Record<string, string>; message: RegExp }[] = [
    { members: { "manifest.json": "[]" }, message: /exactly one/ },
    { members: { "manifest.json": manifest, "config.json": '{"os":"windows"}' }, message: /Linux image/ },
    { members: { "manifest.json": manifest, "config.json": '{"os":"linux"}' }, message: /Missing image layer/ },
    { members: { "other.json": "{}" }, message: /Missing manifest/ },
    { members: { "../manifest.json": manifest }, message: /Unsafe image archive path/ },
  ];
  for (const { members, message } of cases) {
    const archive = join(root, "invalid.tar");
    await writeFile(archive, await tar(members));
    await assert.rejects(scanImage({ target: archive }), message);
  }
  const archive = await fixture(root);
  await assert.rejects(scanImage({ target: archive }, process.cwd(), true), /inside the scan root/);
});

test("rejects incompatible CLI and Action scan options", async () => {
  const ref = await runCli(["scan", "image:--help"]);
  assert.equal(ref.code, 2, ref.stderr);
  assert.match(ref.stderr, /literal Docker image reference/);
  for (const args of [["--image-pull"], ["--image"], ["--image", "fixture.tar", "--sbom", "other.json"]]) {
    const result = await runCli(["scan", ...args]);
    assert.equal(result.code, 2, result.stderr);
  }
  assert.deepEqual(parseImageInput(" image:node:18 ", "true"), { target: "image:node:18", pull: true });
  assert.throws(() => parseImageInput("fixture.tar", "true"), /requires an image/);
  assert.throws(() => parseImageInput("fixture.tar", "maybe"), /true or false/);
  await assert.rejects(
    runGitHubAction({ root: ".", reportPath: "unused", image: { target: "fixture.tar" }, mode: "diff" }),
    /image requires scan mode/,
  );
});
