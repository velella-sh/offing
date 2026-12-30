import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readdir, readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";

import ebbPackage from "@velella/ebb/package.json" with { type: "json" };

// Every public Ebb entry point, ecosystem and table needs a line in docs/ebb-coverage.json: the Offing file that
// uses it, or the reason Offing does not. An Ebb update that adds one fails here until it is decided.
type Coverage = Record<string, { consumer?: string; reason?: string }>;

const jsonNames = async (directory: string) =>
  (await readdir(resolve("node_modules/@velella/ebb", directory))).filter((name) => name.endsWith(".json"));

const unlisted = (actual: string[], listed: Coverage) => actual.filter((name) => !Object.hasOwn(listed, name));

const list = JSON.parse(await readFile(resolve("docs/ebb-coverage.json"), "utf8")) as Record<
  "entryPoints" | "ecosystems" | "tables",
  Coverage
>;

const shipped = {
  entryPoints: Object.keys(ebbPackage.exports),
  ecosystems: (await jsonNames("registry")).map((name) => name.slice(0, -".json".length)),
  tables: await jsonNames("registry/tables"),
};

test("every Ebb entry point, ecosystem and table is listed, and nothing listed is gone", () => {
  for (const [kind, names] of Object.entries(shipped)) {
    const listed = list[kind as keyof typeof shipped];
    assert.deepEqual(unlisted(names, listed), [], `add these ${kind} to docs/ebb-coverage.json`);
    assert.deepEqual(
      Object.keys(listed).filter((name) => !names.includes(name)),
      [],
      `Ebb no longer ships these ${kind}`,
    );
  }
  assert.deepEqual(unlisted([...shipped.tables, "new-table.json"], list.tables), ["new-table.json"]);
});

test("every entry names an existing consumer or a reason", async () => {
  for (const [name, entry] of Object.values(list).flatMap((group) => Object.entries(group))) {
    assert.equal(Object.keys(entry).length, 1, name);
    assert.ok(entry.reason?.trim() || (entry.consumer && existsSync(resolve(entry.consumer))), name);
  }
  for (const [name, { consumer }] of Object.entries(list.entryPoints)) {
    if (!consumer) continue;
    const specifier = `@velella/ebb${name.slice(1).replace(/\*$/, "")}`;
    const text = await readFile(resolve(consumer), "utf8");
    assert.ok(
      text.includes(`"${specifier}${name.endsWith("*") ? "" : '"'}`),
      `${consumer} does not import ${specifier}`,
    );
  }
});
