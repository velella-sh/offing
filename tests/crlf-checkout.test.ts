import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";

// A Windows runner with core.autocrlf checks files out with CRLF; findings and their lines must not move.
const files = {
  ".github/workflows/ci.yml":
    "jobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n",
  Dockerfile: "FROM node:16\nRUN true\n",
  ".nvmrc": "16\n",
  "package.json": '{\n  "engines": { "node": "16" }\n}\n',
};

async function scan(ending: string) {
  const root = await mkdtemp(join(tmpdir(), "offing-crlf-"));
  try {
    await mkdir(join(root, ".github/workflows"), { recursive: true });
    for (const [path, content] of Object.entries(files))
      await writeFile(join(root, path), content.replaceAll("\n", ending));
    const { findings } = await scanRepository(root, builtInDetectors, {
      noCache: true,
      scannedAt: "2026-01-01T00:00:00.000Z",
    });
    return findings.map(({ id, location }) => ({ id, location }));
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

test("a CRLF checkout reports the same findings as an LF one", async () => {
  const lf = await scan("\n");
  assert.ok(lf.length > 0);
  assert.deepEqual(await scan("\r\n"), lf);
});
