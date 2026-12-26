import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

// docs/internal/README.md: the folders a new user never has to open.
const INTERNAL = /(?:url: |velella\.sh\/offing)\/(?:internal|decisions|rfcs|roadmap-archive)\//;

test("the navigation and llms.txt lead only to user guides", async () => {
  for (const file of ["docs/_data/navigation.yml", "docs/llms.txt"]) {
    assert.doesNotMatch(await readFile(file, "utf8"), INTERNAL, `${file} links an internal page`);
  }
});
