import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { after, test } from "node:test";
import { gunzipSync, gzipSync } from "node:zlib";

import { containerDetector } from "../src/detectors/container/index.js";
import { imageDistribution } from "../src/detectors/container/os-packages.js";
import { parseImageReference } from "../src/detectors/container/parse-image.js";
import { readRootfs } from "../src/detectors/container/rootfs.js";
import { parseRpmDatabase } from "../src/detectors/container/rpmdb.js";

const samples = resolve("tests/fixtures/os-packages");
const roots: string[] = [];
after(() => Promise.all(roots.map((root) => rm(root, { recursive: true, force: true }))));

async function tree(files: Record<string, string | Buffer>): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-os-packages-"));
  roots.push(root);
  for (const [path, contents] of Object.entries(files)) {
    await mkdir(join(root, path, ".."), { recursive: true });
    await writeFile(join(root, path), contents);
  }
  return root;
}

async function analyzePackages(root: string) {
  const result = await containerDetector.analyze({ root });
  return {
    findings: result.findings
      .filter(({ ruleId }) => ruleId.startsWith("distro."))
      .map(({ ruleId, location }) => `${ruleId} ${location.path}:${location.line ?? "-"}`),
    unclassified: result.unclassified ?? [],
  };
}

test("install lines report the exact line, and everything unknown is no-data", async () => {
  const root = await tree({
    Dockerfile: [
      "FROM debian:bookworm",
      "RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get -y -t bookworm install \\",
      "    apt=2.6.1 \\",
      "    curl git=1:2.39 > /dev/null",
      "FROM node:22-alpine",
      "RUN apk --no-cache add --virtual .build apt=3.2.1-r0 gcc~13",
      "FROM registry.access.redhat.com/ubi8/ubi",
      "RUN yum install -y bash-4.4.19-14.el8 java-17-openjdk",
      "FROM some/image",
      "RUN apt-get install -y apt=2.6.1 $EXTRA ./local.deb",
      'RUN ["apt-get", "install", "apt"]',
      "RUN echo apt-get install apt && apt-get update",
    ].join("\n"),
  });
  const { findings, unclassified } = await analyzePackages(root);
  assert.deepEqual(findings.sort(), [
    "distro.alpine.apt.eol-2027-05-01 Dockerfile:6",
    "distro.debian.apt.eol-2028-06-30 Dockerfile:3",
    "distro.redhat.bash.eos-2029-05-31 Dockerfile:8",
  ]);
  assert.deepEqual(
    unclassified.map(({ reference, location, reason }) => `${location.line} ${reference} ${reason}`),
    [
      "4 curl no-data: the install line does not pin a version",
      "4 git=1:2.39 no-data: Ebb has no lifecycle rule for this debian version",
      "6 gcc no-data: the install line does not pin a version",
      "8 java-17-openjdk no-data: the install line does not pin a version",
      "10 apt=2.6.1 no-data: the base image does not state a supported distribution",
    ],
  );
});

test("only an image that states its distribution has one", () => {
  const of = (reference: string) => {
    const image = parseImageReference(reference);
    return image && imageDistribution(image);
  };
  assert.equal(of("python:3.12-slim-bookworm"), "debian");
  assert.equal(of("redhat/ubi9-minimal"), "redhat");
  assert.equal(of("python:3.12"), undefined);
  assert.equal(of("example.com/library/debian:12"), undefined);
});

// The expected result of each digest-pinned sample listed in tests/fixtures/os-packages/README.md.
const expected = {
  debian: {
    path: "var/lib/dpkg/status",
    unknown: "80 of 88",
    findings: [
      "adduser:9",
      "apt:48",
      "base-passwd:110",
      "coreutils:182",
      "debconf:228",
      "findutils:377",
      "grep:436",
      "hostname:483",
    ].map((entry) => entry.replace(/(.+):(\d+)/, "distro.debian.$1.eol-2028-06-30 var/lib/dpkg/status:$2")),
  },
  ubuntu: {
    path: "var/lib/dpkg/status",
    unknown: "91 of 101",
    findings: [
      "adduser:9",
      "apt:41",
      "base-passwd:113",
      "coreutils:186",
      "debconf:234",
      "dpkg:310",
      "findutils:367",
      "grep:430",
      "hostname:480",
      "tar:2273",
    ].map((entry) => entry.replace(/(.+):(\d+)/, "distro.ubuntu.$1.eol-2027-06-01 var/lib/dpkg/status:$2")),
  },
  alpine: { path: "lib/apk/db/installed", unknown: "15 of 15", findings: [] },
  ubi: {
    path: "var/lib/rpm/rpmdb.sqlite",
    unknown: "3 of 4",
    findings: ["distro.redhat.openssl.eos-2032-05-31 var/lib/rpm/rpmdb.sqlite:-"],
  },
};

/** The `ubi` database is committed as text, so it is rebuilt before it is read. */
async function ubi(): Promise<string> {
  const read = (file: string) => readFile(join(samples, "ubi", file), "utf8");
  return tree({
    "usr/lib/os-release": await read("usr/lib/os-release"),
    "var/lib/rpm/rpmdb.sqlite": gunzipSync(Buffer.from(await read("rpmdb.sqlite.gz.base64"), "base64")),
  });
}

test("digest-pinned sample images have a stable result", async () => {
  for (const [name, sample] of Object.entries(expected)) {
    const { findings, unclassified } = await analyzePackages(name === "ubi" ? await ubi() : join(samples, name));
    assert.deepEqual(findings.sort(), sample.findings, name);
    assert.deepEqual(
      unclassified.map(({ reference, location }) => `${location.path} ${reference}`),
      [`${sample.path} ${sample.unknown} installed packages`],
      name,
    );
  }
});

function tarEntry(name: string, data: Buffer): Buffer {
  const header = Buffer.alloc(512);
  header.write(name, 0);
  header.write(data.length.toString(8).padStart(11, "0"), 124);
  header.write("0", 156);
  return Buffer.concat([header, data, Buffer.alloc((512 - (data.length % 512)) % 512)]);
}

test("an archive keeps a whole database that is larger than a text file", async () => {
  const status = `${"Package: filler\nStatus: deinstall ok config-files\nVersion: 1\n\n".repeat(6000)}Package: apt\nStatus: install ok installed\nVersion: 2.6.1\n`;
  const root = await tree({
    "image.tar.gz": gzipSync(
      Buffer.concat([
        tarEntry("etc/os-release", Buffer.from("ID=debian\nVERSION_ID=12\n")),
        tarEntry("var/lib/dpkg/status", Buffer.from(status)),
        Buffer.alloc(1024),
      ]),
    ),
  });
  const snapshot = await readRootfs(join(root, "image.tar.gz"));
  assert.deepEqual(
    snapshot?.packages?.installed.map(({ name, path }) => `${name} ${path}`),
    ["apt image.tar.gz!var/lib/dpkg/status"],
  );
});

test("a database that cannot be read is no-data, and damaged input never throws", async () => {
  const root = await tree({
    "etc/os-release": "ID=rhel\nVERSION_ID=8\n",
    "var/lib/rpm/Packages": Buffer.from([0, 5, 6, 1]),
  });
  const { unclassified } = await analyzePackages(root);
  assert.deepEqual(
    unclassified.map(({ reason, location }) => `${location.path} ${reason}`),
    ["var/lib/rpm/Packages no-data: the package database could not be read"],
  );
  const header = Buffer.alloc(100, 0xff);
  header.write("SQLite format 3\0", "latin1");
  assert.deepEqual(parseRpmDatabase(header), []);
  header.writeUInt16BE(512, 16);
  assert.deepEqual(parseRpmDatabase(Buffer.concat([header, Buffer.alloc(1024, 0x0d)])), []);
});
