import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";

import { corpusCachePath } from "../benchmarks/corpus-cache.js";
import { FETCH_MARKER } from "../benchmarks/corpus-fetch.js";
import type { CorpusRepositoryEntry } from "../benchmarks/corpus-harness.js";
import { loadPublicCorpus } from "../benchmarks/public-corpus.js";

// The command line measures pinned corpus checkouts from a local cache and never fetches. These tests
// fill a temporary cache with two tiny stand-in checkouts under the pinned keys, so a full run stays offline.

const tool = fileURLToPath(new URL("../tools/codemod-coverage.js", import.meta.url));
const dist = fileURLToPath(new URL("..", import.meta.url));
const day = "2026-11-27";

let workspace = "";
let total = 0;
let express: CorpusRepositoryEntry;
let got: CorpusRepositoryEntry;

const table = (rows: string[]) =>
  ["| Rule | Patched | Refused | Unfixed |", "| --- | ---: | ---: | ---: |", ...rows].join("\n");

async function writeFiles(root: string, files: Record<string, string>): Promise<void> {
  for (const [path, contents] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), contents);
  }
}

/** A cache holding a complete checkout of express and, when `marker` is given, a sparse one of got. */
async function cache(name: string, options: { expressMarker?: string; gotMarker?: string } = {}): Promise<string> {
  const directory = join(workspace, name);
  await writeFiles(corpusCachePath(directory, express), {
    ".tool-versions": "nodejs 20.3.1\n",
    "setup.cfg": "[options]\npython_requires = >=3.9,<4\n",
    "runtime.txt": "python-3.9.2\n",
    ...(options.expressMarker ? { [FETCH_MARKER]: `${options.expressMarker}\n` } : {}),
  });
  await writeFiles(corpusCachePath(directory, got), {
    ".tool-versions": "nodejs 20.3.1\n",
    ...(options.gotMarker ? { [FETCH_MARKER]: `${options.gotMarker}\n` } : {}),
  });
  return directory;
}

function measure(args: readonly string[]) {
  const env: NodeJS.ProcessEnv = { ...process.env };
  delete env.OFFING_CORPUS_CACHE;
  delete env.OFFING_CORPUS_CONCURRENCY;
  return spawnSync(process.execPath, [tool, ...args], { encoding: "utf8", env });
}

before(async () => {
  workspace = await mkdtemp(join(tmpdir(), "offing-codemod-coverage-"));
  const corpus = await loadPublicCorpus();
  total = corpus.repositories.length;
  const find = (name: string) => {
    const entry = corpus.repositories.find(({ repository }) => repository === name);
    assert.ok(entry, `${name} is pinned in the public corpus`);
    return entry;
  };
  express = find("expressjs/express");
  got = find("sindresorhus/got");
});

after(() => rm(workspace, { recursive: true, force: true }));

test("a run over one cached checkout writes the baseline and current tables to a file", async () => {
  const directory = await cache("complete");
  const output = join(workspace, "coverage.md");

  const result = measure([
    "--cache",
    directory,
    "--repo",
    express.repository,
    "--date",
    day,
    "--baseline",
    dist,
    "--build",
    dist,
    "--output",
    output,
  ]);

  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, "");
  const current = table([
    "| `python.runtime.eol-3.9-and-older` | 0 | 1 | 1 |",
    "| `nodejs.runtime.eol-20` | 1 | 0 | 0 |",
  ]);
  const causes = [
    "### Uncovered by cause",
    [
      "| Cause | Findings | Rules |",
      "| --- | ---: | --- |",
      "| no automatic fixer | 1 | `python.runtime.eol-3.9-and-older` |",
      "| The python_requires constraint needs a single literal lower bound. | 1 | `python.runtime.eol-3.9-and-older` |",
    ].join("\n"),
  ].join("\n\n");
  assert.equal(
    await readFile(output, "utf8"),
    [
      "# Codemod plan coverage",
      `Pinned checkouts measured on ${day}: 1 of ${total}.`,
      "Detectors: all.",
      "## Baseline",
      current,
      causes,
      "## Current",
      current,
      causes,
    ].join("\n\n") + "\n",
  );
});

test("selected detectors and accepted sparse markers are named and their counts combined", async () => {
  const directory = await cache("sparse", { gotMarker: "sparse:older-declarations" });

  const result = measure([
    "--cache",
    directory,
    "--repo",
    express.repository,
    "--repo",
    got.repository,
    "--detector",
    "python",
    "--detector",
    "npm",
    "--accept-sparse-marker",
    "sparse:older-declarations",
    "--date",
    day,
    "--concurrency",
    "2",
  ]);

  assert.equal(result.status, 0, result.stderr);
  assert.equal(
    result.stdout,
    [
      "# Codemod plan coverage",
      `Pinned checkouts measured on ${day}: 2 of ${total}.`,
      "Detectors: npm, python.",
      "Additional accepted sparse markers: sparse:older-declarations.",
      "## Current",
      table(["| `python.runtime.eol-3.9-and-older` | 0 | 1 | 1 |", "| `nodejs.runtime.eol-20` | 2 | 0 | 0 |"]),
      [
        "### Uncovered by cause",
        [
          "| Cause | Findings | Rules |",
          "| --- | ---: | --- |",
          "| no automatic fixer | 1 | `python.runtime.eol-3.9-and-older` |",
          "| The python_requires constraint needs a single literal lower bound. | 1 | `python.runtime.eol-3.9-and-older` |",
        ].join("\n"),
      ].join("\n\n"),
    ].join("\n\n") + "\n",
  );
});

test("a checkout made for other detector declarations counts as missing unless its marker is accepted", async () => {
  const directory = await cache("stale", { expressMarker: "sparse:stale" });

  const result = measure(["--cache", directory, "--repo", express.repository, "--detector", "npm", "--date", day]);

  assert.equal(result.status, 1);
  assert.match(result.stderr, /Offline run: 1 corpus entry is not in the cache\./);
  assert.ok(result.stderr.includes(`  ${express.repository}@${express.commit}`));
});

test("a baseline directory without the engine, detectors, and fix planner is refused", async () => {
  const directory = await cache("baseline");
  const baseline = join(workspace, "empty-baseline");
  await writeFiles(baseline, {
    "src/engine/index.js": "export {};\n",
    "src/detectors/index.js": "export const builtInDetectors = 'not a list';\n",
    "src/fix/index.js": "export {};\n",
  });

  const result = measure(["--cache", directory, "--repo", express.repository, "--baseline", baseline]);

  assert.equal(result.status, 1);
  assert.match(result.stderr, /The baseline dist directory is missing its engine, detectors, or fix planner\./);
});

test("a measured build directory without the engine, detectors, and fix planner is refused", async () => {
  const directory = await cache("measured");
  const build = join(workspace, "empty-measured");
  await writeFiles(build, {
    "src/engine/index.js": "export {};\n",
    "src/detectors/index.js": "export const builtInDetectors = 'not a list';\n",
    "src/fix/index.js": "export {};\n",
  });

  const result = measure(["--cache", directory, "--repo", express.repository, "--build", build]);

  assert.equal(result.status, 1);
  assert.match(result.stderr, /The measured dist directory is missing its engine, detectors, or fix planner\./);
});

test("invalid arguments stop the run before anything is scanned", () => {
  const empty = join(workspace, "empty-cache");
  const cases: Array<{ args: string[]; message: RegExp }> = [
    { args: [], message: /Set OFFING_CORPUS_CACHE or pass --cache to point to exact pinned checkouts\./ },
    { args: ["--cache", empty, "--date", `+00${day}`], message: /Expected a valid YYYY-MM-DD date\./ },
    { args: ["--cache", empty, "--detector", "no-such-detector"], message: /Unknown detector\./ },
    {
      args: ["--cache", empty, "--accept-sparse-marker", "sparse:old"],
      message: /Explicit --detector scope is required when accepting older sparse checkout markers\./,
    },
    { args: ["--cache", empty, "--repo", "nobody/nothing"], message: /Unknown pinned corpus repository\./ },
    {
      args: ["--cache", empty, "--repo", express.repository, "--repo", got.repository],
      message: /Offline run: 2 corpus entries are not in the cache\./,
    },
  ];
  for (const { args, message } of cases) {
    const result = measure(args);
    assert.equal(result.status, 1, args.join(" "));
    assert.equal(result.stdout, "", args.join(" "));
    assert.match(result.stderr, message, args.join(" "));
  }
});
