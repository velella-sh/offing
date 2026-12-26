import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

test("the directory table records status and identifies the published Offing package", async () => {
  const markdown = await readFile("docs/internal/MCP_LISTINGS.md", "utf8");
  const lines = markdown.split(/\r?\n/);
  const header = lines.findIndex((line) =>
    line.startsWith("| Directory | Listing URL | Status | Checked (UTC) | npm package |"),
  );
  assert.notEqual(header, -1, "The directory table must include URL, status, date, and package columns");

  const knownPackage = "`@velella/offing`";
  let registryPackage: string | undefined;
  for (const row of lines.slice(header + 2)) {
    if (!row.startsWith("| ")) break;
    const [, directory, url, status, checked, packageName] = row.split("|").map((cell) => cell.trim());
    assert.ok(directory && status, `Missing directory or status: ${row}`);
    assert.match(url ?? "", /^https:\/\/\S+$/, `${directory} needs an HTTPS URL`);
    assert.match(checked ?? "", /^(?:\d{4}-\d{2}-\d{2}|—)$/, `${directory} needs a verification date or a dash`);
    if (status === "Listed" || packageName !== "—") {
      assert.equal(packageName, knownPackage, `${directory} must use the published Offing package`);
    }
    if (directory === "Official MCP Registry") {
      registryPackage = packageName;
    }
  }
  assert.equal(registryPackage, knownPackage, "The published registry entry must identify its npm package");
});
