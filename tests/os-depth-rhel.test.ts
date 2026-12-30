import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";

import { containerDetector } from "../src/detectors/container/index.js";
import { parseRpmDatabase } from "../src/detectors/container/rpmdb.js";
import { tree } from "./os-depth-fixtures.js";

/** An RPM header of string tags: the index, then the store the index points into. */
function header(tags: ReadonlyArray<readonly [number, string]>): Buffer {
  const index = Buffer.alloc(8 + tags.length * 16);
  index.writeUInt32BE(tags.length, 0);
  let offset = 0;
  const store = tags.map(([tag, value], position) => {
    const bytes = Buffer.from(`${value}\0`);
    index.writeUInt32BE(tag, 8 + position * 16);
    index.writeUInt32BE(offset, 16 + position * 16);
    offset += bytes.length;
    return bytes;
  });
  return Buffer.concat([index, ...store]);
}

async function image(label?: string): Promise<string> {
  const root = await tree({ "etc/os-release": 'ID=rhel\nVERSION_ID="9.4"\n', "var/lib/rpm/.keep": "" });
  const path = join(root, "var/lib/rpm/rpmdb.sqlite");
  const database = new DatabaseSync(path);
  database.exec("CREATE TABLE Packages (hnum INTEGER PRIMARY KEY, blob BLOB)");
  const tags: Array<[number, string]> = [
    [1000, "php"],
    [1001, "8.2.13"],
    [1002, "1.module+el9"],
    [1022, "x86_64"],
  ];
  if (label) tags.push([5096, label]);
  database.prepare("INSERT INTO Packages (blob) VALUES (?)").run(header(tags));
  database.close();
  return root;
}

test("a RHEL Application Stream is reported with its own date", async () => {
  const root = await image("php:8.2:9040020240101:rhel9");
  assert.equal(parseRpmDatabase(await readFile(join(root, "var/lib/rpm/rpmdb.sqlite")))[0]?.stream, "8.2");
  const { findings } = await containerDetector.analyze({ root });
  const php = findings.find(({ ruleId }) => ruleId.includes("appstream.rhel9.php.8.2"));
  assert.equal(php?.deadline, "2029-05-31");
  assert.match(php?.summary ?? "", /Application Stream 8\.2/);
});

test("a claim for another stream does not apply", async () => {
  const { findings } = await containerDetector.analyze({ root: await image("php:8.3:9040020240101:rhel9") });
  assert.equal(
    findings.some(({ ruleId }) => ruleId.includes("appstream")),
    false,
  );
});
