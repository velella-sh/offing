import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { access, mkdtemp, readdir, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";

import { materializeExample } from "../tools/examples.js";

const roots: string[] = [];

async function materialize(name: string): Promise<string> {
  const directory = await materializeExample(name);
  roots.push(dirname(directory));
  return directory;
}

after(async () => {
  await Promise.all(roots.map((root) => rm(root, { recursive: true, force: true })));
});

test("an example is materialized with the manifest names scanners read", async () => {
  const directory = await materialize("gallery/php");

  await access(join(directory, "composer.json"));
  await access(join(directory, "composer.lock"));
  assert.deepEqual(
    (await readdir(directory)).filter((name) => name.endsWith(".fixture")),
    [],
    "no stored name remains in the materialized copy",
  );
});

test("a Dockerfile example is materialized with its real name", async () => {
  const directory = await materialize("codemods/dockerfile-legacy");

  await access(join(directory, "before.Dockerfile"));
  await access(join(directory, "after.Dockerfile"));
});

test("the whole gallery is materialized at once", async () => {
  const directory = await materialize("gallery");

  await access(join(directory, "kubernetes/expected.json"));
  await access(join(directory, "container/Dockerfile"));
  await access(join(directory, "java/spring-boot/pom.xml"));
});

test("an example outside examples/ is rejected", async () => {
  await assert.rejects(materializeExample("../package.json"), /not an example/);
  await assert.rejects(materializeExample("/etc/passwd"), /not an example/);
});

test("a name that starts with examples/ resolves to the same example", async () => {
  const directory = await materialize("examples/gallery/php");

  assert.equal(basename(directory), "php");
  await access(join(directory, "composer.json"));
});

test("examples/ itself is not an example", async () => {
  await assert.rejects(materializeExample("examples/"), /not an example/);
  await assert.rejects(materializeExample("."), /not an example/);
});

const tool = fileURLToPath(new URL("../tools/examples.js", import.meta.url));

function runTool(args: readonly string[], temporary?: string) {
  const env = temporary ? { ...process.env, TMPDIR: temporary, TMP: temporary, TEMP: temporary } : process.env;
  return spawnSync(process.execPath, [tool, ...args], { encoding: "utf8", env });
}

test("the tool prints its usage and exits 2 without an example name", () => {
  const result = runTool([]);

  assert.equal(result.status, 2);
  assert.equal(result.stdout, "");
  assert.match(result.stderr, /^Usage: node dist\/tools\/examples\.js <example> \[offing command \.\.\.\]/);
  assert.match(result.stderr, /Example: node dist\/tools\/examples\.js gallery\/kubernetes scan/);
});

test("the tool prints the materialized directory and leaves it in place without a command", async () => {
  const result = runTool(["gallery/php"]);

  assert.equal(result.status, 0, result.stderr);
  const directory = result.stdout.trim();
  roots.push(dirname(directory));
  assert.equal(basename(directory), "php");
  await access(join(directory, "composer.json"));
});

test("the tool runs an Offing command inside the example and removes the copy afterwards", async () => {
  const temporary = await mkdtemp(join(tmpdir(), "offing-examples-tool-"));
  roots.push(temporary);
  const result = runTool(["gallery/php", "--version"], temporary);

  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^\d+\.\d+\.\d+/);
  assert.deepEqual(await readdir(temporary), [], "the temporary copy is removed after the command");
});

test("the tool passes the Offing command's exit code through", () => {
  const result = runTool(["gallery/php", "no-such-command"]);

  assert.equal(result.status, 2);
  assert.match(result.stderr, /Unknown command: no-such-command/);
});

test("the tool fails for a name outside examples/", () => {
  const result = runTool(["../package.json"]);

  assert.equal(result.status, 1);
  assert.match(result.stderr, /`\.\.\/package\.json` is not an example under/);
});
