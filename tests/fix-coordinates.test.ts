import assert from "node:assert/strict";
import { readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { after, test } from "node:test";
import { validateRegistryV2 } from "@velella/ebb/registry";

import { builtInDetectors as detectors } from "../src/detectors/index.js";
import { loadDataFile } from "../src/ebb-data.js";
import { scanRepository } from "../src/engine/index.js";
import { renameCodemodsFixer } from "../src/fix/codemods/index.js";
import { planCoordinateReplacements } from "../src/fix/codemods/packages/coordinates.js";
import { applyPatches } from "./codemod-helpers.js";
import { copyFixtureTree } from "./fixture-copies.js";

const fixtures = resolve("tests/fixtures/coordinates");
const temporaryRoots: string[] = [];

after(async () => {
  await Promise.all(temporaryRoots.map((root) => rm(root, { recursive: true, force: true })));
});

const sample = (name: string) => copyFixtureTree(join(fixtures, name), temporaryRoots);

async function fix(root: string) {
  const refusals: string[] = [];
  const result = await scanRepository(root, detectors);
  const patches = await renameCodemodsFixer.plan(result, (_, reason) => refusals.push(reason));
  if (patches.length > 0) await applyPatches(root, patches);
  return { patches, refusals };
}

const read = (root: string, path: string) => readFile(join(root, path), "utf8");
const original = (name: string, path: string) => readFile(join(fixtures, name, `${path}.fixture`), "utf8");

test("Maven: a relocated dependency moves to its new coordinates and keeps its version", async () => {
  const root = await sample("maven");
  assert.deepEqual((await fix(root)).refusals, []);
  assert.equal(
    await read(root, "pom.xml"),
    (await original("maven", "pom.xml"))
      .replace("<groupId>mysql</groupId>", "<groupId>com.mysql</groupId>")
      .replace("mysql-connector-java", "mysql-connector-j"),
  );
});

test("Gradle: a literal coordinate string moves and a lockfile refuses the swap", async () => {
  const root = await sample("gradle");
  assert.deepEqual((await fix(root)).refusals, []);
  assert.match(await read(root, "build.gradle"), /'org\.slf4j:slf4j-reload4j:2\.0\.16'/);

  const locked = await sample("gradle");
  await writeFile(join(locked, "gradle.lockfile"), "");
  const { patches, refusals } = await fix(locked);
  assert.deepEqual(patches, []);
  assert.match(refusals.join(), /gradle\.lockfile/);
});

test("NuGet: both renamed packages move in one patch", async () => {
  const root = await sample("nuget");
  assert.deepEqual((await fix(root)).refusals, []);
  assert.equal(
    await read(root, "App.csproj"),
    (await original("nuget", "App.csproj"))
      .replace('"Polly-Signed"', '"Polly"')
      .replace('"StackExchange.Redis.StrongName"', '"StackExchange.Redis"'),
  );
});

test("Go: go.mod, go.sum and the import path move together", async () => {
  const root = await sample("go");
  assert.deepEqual((await fix(root)).refusals, []);
  assert.match(await read(root, "go.mod"), /^require github\.com\/rabbitmq\/amqp091-go v1\.1\.0$/m);
  assert.match(await read(root, "go.sum"), /^github\.com\/rabbitmq\/amqp091-go v1\.1\.0\/go\.mod h1:/m);
  assert.match(await read(root, "queue.go"), /^\tamqp "github\.com\/rabbitmq\/amqp091-go"$/m);
});

test("Go: an unreviewed version or a replace directive is left alone", async () => {
  for (const [from, to, reason] of [
    ["v1.1.0", "v1.0.1", /Only v1\.0\.0 and v1\.1\.0/],
    ["v1.1.0", "v1.1.0\n\nreplace github.com/streadway/amqp => ../amqp", /replace/],
  ] as const) {
    const root = await sample("go");
    await writeFile(join(root, "go.mod"), (await original("go", "go.mod")).replace(from, to));
    const { patches, refusals } = await fix(root);
    assert.deepEqual(patches, []);
    assert.match(refusals.join(), reason);
  }
});

// No RubyGems rule names a single successor yet, so this one is supplied.
test("RubyGems: a reviewed successor replaces the gem and its requirement", async () => {
  const root = await sample("ruby");
  const [template] = validateRegistryV2(await loadDataFile("registry/ruby.json")).rules.filter(
    ({ purl }) => purl === "pkg:gem/paperclip",
  );
  assert.ok(template);
  const successor = "pkg:gem/new-gem";
  const rule = {
    ...template,
    replacements: [{ purl: successor, name: "new-gem", kind: "successor" as const, vers: "vers:gem/>=2.0.0" }],
  };
  const patches = await planCoordinateReplacements(
    {
      ...(await scanRepository(root, detectors)),
      findings: [
        {
          id: "gem",
          ruleId: rule.id,
          detector: "ruby",
          title: rule.title,
          summary: rule.summary,
          severity: rule.severity,
          confidence: "exact",
          location: { path: "Gemfile", line: 3 },
          sources: rule.sources,
        },
      ],
    },
    undefined,
    { [rule.id]: successor },
    async () => [{ ...rule, purl: "pkg:gem/old-gem" }],
  );
  if (patches.length > 0) await applyPatches(root, patches);
  assert.match(await read(root, "Gemfile"), /^gem "new-gem", ">= 2\.0\.0"$/m);
});
