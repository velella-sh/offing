import assert from "node:assert/strict";
import { test } from "node:test";

import {
  MAXIMUM_INPUT_BYTES,
  parseBazelVersion,
  parseFlakeLock,
  parseModuleBazel,
} from "../src/detectors/nix-bazel/parse.js";

const parsers = [parseFlakeLock, parseBazelVersion, parseModuleBazel];

test("junk and oversized input give nothing instead of an error", () => {
  for (const parse of parsers) {
    for (const junk of ["", "\u0000", "\uFEFF", "}}}{{{", "\r\n\r\n", "x".repeat(MAXIMUM_INPUT_BYTES + 1)]) {
      assert.deepEqual(parse(junk), []);
    }
  }
});

function lock(inputs: object, nodes: object = {}): string {
  return JSON.stringify({ nodes: { root: { inputs }, ...nodes }, root: "root", version: 7 }, undefined, 2);
}

const values = (contents: string): string[] => parseFlakeLock(contents).map(({ value }) => value);

test("flake.lock reads the channel of every supported nixpkgs input form", () => {
  const forms = [
    { type: "github", owner: "nixos", repo: "nixpkgs", ref: "nixos-24.05-small" },
    { type: "indirect", id: "nixpkgs", ref: "nixpkgs-24.05-darwin" },
    { type: "git", url: "https://github.com/NixOS/nixpkgs.git", ref: "refs/heads/release-24.05" },
    { type: "tarball", url: "https://channels.nixos.org/nixos-24.05/nixexprs.tar.xz" },
  ];
  for (const original of forms) assert.deepEqual(values(lock({ a: "a" }, { a: { original } })), ["24.05"]);
});

test("flake.lock follows the root's `follows` and ignores what only a dependency uses", () => {
  const original = { type: "github", owner: "NixOS", repo: "nixpkgs", ref: "nixos-23.11" };
  const nodes = { dep: { inputs: { nixpkgs: "old" } }, old: { original } };
  assert.deepEqual(values(lock({ dep: "dep" }, nodes)), []);
  assert.deepEqual(values(lock({ dep: "dep", nixpkgs: ["dep", "nixpkgs"] }, nodes)), ["23.11"]);
});

test("flake.lock ignores other repositories and refs that name no channel", () => {
  for (const original of [
    { type: "github", owner: "someone", repo: "nixpkgs", ref: "nixos-23.11" },
    { type: "github", owner: "NixOS", repo: "nixpkgs", ref: "nixos-unstable" },
    { type: "github", owner: "NixOS", repo: "nixpkgs" },
  ]) {
    assert.deepEqual(values(lock({ a: "a" }, { a: { original } })), []);
  }
});

test(".bazelversion reads a release or a release line from the first line only", () => {
  assert.deepEqual(parseBazelVersion("7.4.1\r\nignored\n"), [{ value: "7.4.1", line: 1 }]);
  assert.deepEqual(parseBazelVersion("6.x\n"), [{ value: "6.0", line: 1 }]);
  for (const other of ["latest", "last_green", "8.0.0rc1", "fork/7.0.0", "\n7.0.0"]) {
    assert.deepEqual(parseBazelVersion(other), []);
  }
});

test("MODULE.bazel gives the newest major below the upper bound", () => {
  const major = (list: string) => parseModuleBazel(`module(bazel_compatibility = [${list}])`)[0]?.value;
  assert.equal(major('">=6.0.0", "<8.0.0"'), "7.0.0");
  assert.equal(major('"<8.1.0"'), "8.0.0");
  assert.equal(major("'<=6.4.0', '-6.1.0'"), "6.0.0");
  assert.equal(major('">=6.0.0"'), undefined);
  assert.deepEqual(parseModuleBazel('\n\nmodule(\n  bazel_compatibility = ["<7.0.0"],  # why\n)\n'), [
    { value: "6.0.0", line: 4 },
  ]);
});
