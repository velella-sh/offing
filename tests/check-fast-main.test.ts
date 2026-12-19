import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { chmod, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { delimiter, join, resolve } from "node:path";
import { test } from "node:test";

const SCRIPT = resolve(import.meta.dirname, "../tools/check-fast.js");
const skip = process.platform === "win32" ? "the npx stub is a POSIX shell script" : false;

interface Sandbox {
  root: string;
  log: string;
  run(env?: Record<string, string>): { status: number | null; stdout: string; stderr: string };
}

function git(root: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=t", "-c", "user.email=t@example.com", ...args], {
    cwd: root,
    stdio: "ignore",
  });
}

/**
 * A throwaway repository whose `origin/main` is its first commit, with an `npx` stub on PATH that records
 * each call and exits with NPX_EXIT. The real formatter, compiler, and linter never run.
 */
async function sandbox(options: { originMain?: boolean } = {}): Promise<Sandbox> {
  const root = await mkdtemp(join(tmpdir(), "offing-check-fast-"));
  const bin = join(root, ".bin");
  const log = join(root, "npx.log");
  await mkdir(bin);
  await writeFile(join(bin, "npx"), `#!/bin/sh\necho "$*" >> "${log}"\nexit "\${NPX_EXIT:-0}"\n`);
  await chmod(join(bin, "npx"), 0o755);
  await writeFile(join(root, ".gitignore"), ".bin/\nnpx.log\ndist/\nran.txt\n");
  await writeFile(join(root, "package.json"), '{ "type": "module" }\n');
  await mkdir(join(root, "tests"));
  await writeFile(join(root, "tests", "keep.test.ts"), "");
  git(root, "init", "-q");
  git(root, "add", ".");
  git(root, "commit", "-q", "-m", "base");
  if (options.originMain !== false) git(root, "update-ref", "refs/remotes/origin/main", "HEAD");
  return {
    root,
    log,
    run(env = {}) {
      const inherited = { ...process.env };
      delete inherited.NODE_TEST_CONTEXT;
      const result = spawnSync(process.execPath, [SCRIPT], {
        cwd: root,
        encoding: "utf8",
        env: { ...inherited, ...env, PATH: `${bin}${delimiter}${process.env.PATH ?? ""}` },
      });
      return { status: result.status, stdout: result.stdout, stderr: result.stderr };
    },
  };
}

async function readLog(log: string): Promise<string[]> {
  try {
    return (await readFile(log, "utf8")).trim().split("\n").filter(Boolean);
  } catch {
    return [];
  }
}

test("check:fast says so and runs nothing when nothing changed", { skip }, async () => {
  const box = await sandbox();
  try {
    const result = box.run();
    assert.equal(result.status, 0);
    assert.match(result.stdout, /check:fast: no changes against origin\/main\./);
    assert.deepEqual(await readLog(box.log), []);
  } finally {
    await rm(box.root, { recursive: true, force: true });
  }
});

test("check:fast formats, type-checks, lints, and runs only the affected tests", { skip }, async () => {
  const box = await sandbox();
  try {
    await mkdir(join(box.root, "tools"));
    await writeFile(join(box.root, "tools", "widget.ts"), "export const widget = 1;\n");
    await writeFile(join(box.root, "tests", "widget.test.ts"), "");
    await writeFile(join(box.root, "settings.yml"), "a: 1\n");
    const marker = join(box.root, "ran.txt");
    await mkdir(join(box.root, "dist", "tests"), { recursive: true });
    await writeFile(
      join(box.root, "dist", "tests", "widget.test.js"),
      `import { writeFileSync } from "node:fs";\nimport { test } from "node:test";\ntest("widget", () => writeFileSync(${JSON.stringify(marker)}, "ok"));\n`,
    );

    const result = box.run();
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(await readLog(box.log), [
      "biome format tests/widget.test.ts tools/widget.ts",
      "tsc -b tsconfig.json",
      "eslint --flag unstable_native_nodejs_ts_config --max-warnings=0 tools/widget.ts",
    ]);
    assert.equal(await readFile(marker, "utf8"), "ok", "the affected compiled test ran");
    assert.match(result.stdout, /check:fast: no matching test for settings\.yml\./);
    assert.match(result.stdout, /check:fast passed in \d+\.\ds\. The merge queue still runs everything/);
  } finally {
    await rm(box.root, { recursive: true, force: true });
  }
});

test("check:fast skips the formatter and linter when no changed file needs them", { skip }, async () => {
  const box = await sandbox();
  try {
    await writeFile(join(box.root, "notes.txt"), "x\n");
    const result = box.run();
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(await readLog(box.log), ["tsc -b tsconfig.json"]);
    assert.match(result.stdout, /no matching test for notes\.txt/);
  } finally {
    await rm(box.root, { recursive: true, force: true });
  }
});

test("check:fast fails with the command that failed", { skip }, async () => {
  const box = await sandbox();
  try {
    await writeFile(join(box.root, "config.json"), "{}\n");
    const result = box.run({ NPX_EXIT: "3" });
    assert.equal(result.status, 1);
    assert.match(result.stderr, /npx biome format config\.json exited with 3/);
    assert.doesNotMatch(result.stdout, /check:fast passed/);
  } finally {
    await rm(box.root, { recursive: true, force: true });
  }
});

test("check:fast fails when origin/main is missing", { skip }, async () => {
  const box = await sandbox({ originMain: false });
  try {
    const result = box.run();
    assert.equal(result.status, 1);
    assert.match(result.stderr, /git exited with \d+/);
    assert.deepEqual(await readLog(box.log), []);
  } finally {
    await rm(box.root, { recursive: true, force: true });
  }
});
