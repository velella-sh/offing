import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { chmod, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { delimiter, join, resolve } from "node:path";
import { test, type TestContext } from "node:test";
import { promisify } from "node:util";
import { readCohort } from "../tools/state-of-eol/cohort.js";

const run = promisify(execFile);
const scanScript = resolve("dist/tools/state-of-eol/scan.js");
const cohortScript = resolve("dist/tools/state-of-eol/cohort.js");
const posixOnly = { skip: process.platform === "win32" ? "The fake gh executable is a POSIX script." : false };

async function scratch(t: TestContext): Promise<string> {
  const directory = await mkdtemp(join(tmpdir(), "offing-study-cli-"));
  t.after(() => rm(directory, { recursive: true, force: true }));
  return directory;
}

async function fails(script: string, args: string[], message: RegExp, env: NodeJS.ProcessEnv = process.env) {
  await assert.rejects(
    run(process.execPath, [script, ...args], { env }),
    (error: { code?: number; stderr?: string }) => {
      assert.equal(error.code, 1);
      assert.match(error.stderr ?? "", message);
      return true;
    },
  );
}

test("the study scan refuses missing or out-of-range inputs before collecting evidence", async (t) => {
  const directory = await scratch(t);
  const out = join(directory, "raw");
  await fails(scanScript, [], /Pass --out <new directory> for raw scan evidence\./);
  await fails(
    scanScript,
    ["--out", out, "--start", "0"],
    /Invalid start rank\. Expected an integer between 1 and 1000\./,
  );
  await fails(scanScript, ["--out", out, "--count", "1001"], /Invalid repository count\./);
  await fails(scanScript, ["--out", out, "--count", "1.5"], /Invalid repository count\./);
  await fails(
    scanScript,
    ["--out", out, "--jobs", "5"],
    /Invalid worker count\. Expected an integer between 1 and 4\./,
  );
  await fails(scanScript, ["--out", out, "--cohort", join(directory, "missing.json")], /ENOENT/);
});

test("the study scan never reuses an existing evidence directory", async (t) => {
  const out = join(await scratch(t), "raw");
  await mkdir(out);
  await writeFile(join(out, "0001.json"), "{}\n");
  await fails(scanScript, ["--out", out, "--start", "999", "--count", "5", "--jobs", "1"], /EEXIST/);
  assert.equal(await readFile(join(out, "0001.json"), "utf8"), "{}\n");
});

test("the cohort command verifies the recorded cohort and rejects unknown modes", async (t) => {
  const { stdout } = await run(process.execPath, [cohortScript, "--verify"]);
  assert.equal(stdout, "Verified 1000 pinned repositories and cutoff ranks.\n");
  await fails(cohortScript, [], /Usage: node dist\/tools\/state-of-eol\/cohort\.js --verify\|--record/);
  await fails(cohortScript, ["--verify", "a.json", "b.json"], /Usage:/);
  const malformed = join(await scratch(t), "cohort.json");
  await writeFile(malformed, JSON.stringify({ schemaVersion: "offing.state-of-eol.cohort.v1" }));
  await fails(cohortScript, ["--verify", malformed], /Malformed State of EOL cohort file\./);
});

const fakeGh = `#!/usr/bin/env node
const args = process.argv.slice(2);
const field = (name) => args.find((value) => value.startsWith(name + "="))?.slice(name.length + 1);
const query = field("q") ?? "";
if (!field("query")?.includes("search(query: $q")) process.exit(3);
if (process.env.FAKE_GH_MODE === "errors") {
  process.stdout.write(JSON.stringify({ errors: [{ message: "rate limited" }] }));
  process.exit(0);
}
if (process.env.FAKE_GH_MODE === "malformed") {
  process.stdout.write(JSON.stringify({ data: { search: { repositoryCount: 1, pageInfo: { endCursor: null, hasNextPage: false }, nodes: [{ nameWithOwner: "bad name" }] } } }));
  process.exit(0);
}
const ceiling = Number(/stars:<(\\d+)/.exec(query)?.[1] ?? 100000);
const pushedAt = new Date(Date.now() - 86400000).toISOString();
const nodes = Array.from({ length: 100 }, (_, index) => {
  const stars = ceiling - 1 - index;
  return {
    nameWithOwner: "sample/repo-" + stars,
    stargazerCount: stars,
    pushedAt,
    isArchived: false,
    isDisabled: false,
    isFork: stars === 99990,
    isPrivate: false,
    defaultBranchRef: stars === 99980 ? null : { name: "main", target: { oid: stars.toString(16).padStart(40, "0") } },
  };
});
process.stdout.write(JSON.stringify({ data: { search: { repositoryCount: 100, pageInfo: { endCursor: null, hasNextPage: false }, nodes } } }));
`;

async function withFakeGh(t: TestContext) {
  const directory = await scratch(t);
  const bin = join(directory, "bin");
  await mkdir(bin);
  await writeFile(join(bin, "gh"), fakeGh);
  await chmod(join(bin, "gh"), 0o755);
  return { directory, env: { ...process.env, PATH: `${bin}${delimiter}${process.env.PATH ?? ""}` } };
}

test("the cohort command records a verified 1,000-repository cohort from GitHub search", posixOnly, async (t) => {
  const { directory, env } = await withFakeGh(t);
  const destination = join(directory, "cohort.json");
  const { stdout } = await run(process.execPath, [cohortScript, "--record", destination], { env });
  assert.equal(stdout, `Recorded 1000 repositories in ${destination}.\n`);
  const cohort = await readCohort(destination);
  assert.equal(cohort.repositories.length, 1000);
  assert.equal(cohort.repositories[0]?.repository, "sample/repo-99999");
  assert.ok(!cohort.repositories.some(({ repository }) => repository === "sample/repo-99990"));
  assert.ok(!cohort.repositories.some(({ repository }) => repository === "sample/repo-99980"));
  assert.deepEqual(cohort.cutoff, { stars: cohort.repositories.at(-1)?.stars, available: 1, selected: 1 });
  const { stdout: verified } = await run(process.execPath, [cohortScript, "--verify", destination]);
  assert.match(verified, /^Verified 1000 pinned repositories/);
  await fails(cohortScript, ["--record", destination], /EEXIST/, env);
  assert.equal((await readCohort(destination)).repositories.length, 1000);
});

test("the cohort command rejects error or malformed GitHub search responses", posixOnly, async (t) => {
  const { directory, env } = await withFakeGh(t);
  const destination = join(directory, "cohort.json");
  for (const mode of ["errors", "malformed"]) {
    await fails(cohortScript, ["--record", destination], /GitHub returned an incomplete search response\./, {
      ...env,
      FAKE_GH_MODE: mode,
    });
  }
  await assert.rejects(readFile(destination), /ENOENT/);
});
