import assert from "node:assert/strict";
import { cp, mkdtemp, rm, writeFile, readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { sourceHash, staleTranslations } from "../tools/check-translations.js";

const root = process.cwd();

test("every translation records the hash of its current English source", () => {
  assert.deepEqual(staleTranslations(root), []);
});

test("a change to the English text makes every language stale, and a release pin bump does not", async () => {
  const copy = await mkdtemp(join(tmpdir(), "offing-i18n-"));
  try {
    for (const path of ["README.md", "docs/QUICKSTART.md", "docs/i18n"]) {
      await cp(join(root, path), join(copy, path), { recursive: true });
    }
    const readme = await readFile(join(copy, "README.md"), "utf8");
    assert.equal(sourceHash(readme.replace(/offing@v[\d.]+/, "offing@v99.0.0")), sourceHash(readme));
    await writeFile(join(copy, "README.md"), `${readme}\nA deliberate change.\n`);
    assert.equal(staleTranslations(copy).filter((problem) => problem.includes("stale")).length, 5);
  } finally {
    await rm(copy, { recursive: true, force: true });
  }
});
