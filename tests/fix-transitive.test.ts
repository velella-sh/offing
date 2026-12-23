import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import { addTransitiveOverrides, planTransitiveOverrides, type PackageManagerRun } from "../src/fix/transitive.js";
import type { FixPlan } from "../src/fix/types.js";
import { runCli } from "./cli-runner.js";

const manifest = (extra: object = {}) =>
  `${JSON.stringify({ name: "sample", dependencies: { karma: "5.2.3" }, ...extra }, null, 2)}\n`;

const locks = {
  "package-lock.json": (version: string) =>
    `${JSON.stringify(
      {
        lockfileVersion: 3,
        packages: {
          "": { name: "sample", dependencies: { karma: "5.2.3" } },
          "node_modules/karma": { version: "5.2.3", dependencies: { "socket.io": "^2.3.0" } },
          "node_modules/socket.io": { version },
        },
      },
      null,
      2,
    )}\n`,
  "pnpm-lock.yaml": (version: string) =>
    `lockfileVersion: '9.0'\nsnapshots:\n  karma@5.2.3:\n    dependencies:\n      socket.io: ${version}\n  socket.io@${version}: {}\n`,
  "yarn.lock": (version: string) =>
    `karma@5.2.3:\n  version "5.2.3"\n  dependencies:\n    socket.io "^2.3.0"\n\nsocket.io@^2.3.0:\n  version "${version}"\n`,
};

/** Answers `view` from fixed registry data and writes `resolves` as the refreshed lockfile. */
function packageManager(name: keyof typeof locks, range: string, resolves: string, commands: string[]) {
  const run: PackageManagerRun = async (command, args, cwd) => {
    commands.push([command, ...args].join(" "));
    if (args[0] !== "view") {
      await writeFile(join(cwd, name), locks[name](resolves));
      return "";
    }
    if (args[1] === "socket.io") return JSON.stringify(["2.3.0", "2.5.1", "3.0.0-rc1", "4.8.0"]);
    return JSON.stringify({ "socket.io": range });
  };
  return run;
}

async function plan(files: Record<string, string>, run: PackageManagerRun) {
  const root = await mkdtemp(join(tmpdir(), "offing-transitive-"));
  try {
    for (const [name, text] of Object.entries(files)) await writeFile(join(root, name), text);
    const scan = await scanRepository(root, builtInDetectors, { noCache: true });
    const reasons: string[] = [];
    const patches = await planTransitiveOverrides(scan, (_, reason) => reasons.push(reason), run);
    for (const [name, text] of Object.entries(files)) assert.equal(await readFile(join(root, name), "utf8"), text);
    return { patches, reasons };
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

for (const [name, section] of [
  ["package-lock.json", '"overrides"'],
  ["pnpm-lock.yaml", '"pnpm"'],
  ["yarn.lock", '"resolutions"'],
] as const) {
  test(`overrides a transitive package and refreshes ${name}`, async () => {
    const commands: string[] = [];
    const files = { "package.json": manifest(), [name]: locks[name]("2.3.0") };
    const { patches, reasons } = await plan(files, packageManager(name, "^2.3.0", "2.5.1", commands));
    assert.deepEqual(reasons, []);
    assert.deepEqual(
      patches.map(({ path }) => path),
      ["package.json", name],
    );
    assert.ok(patches[0]?.diff.includes(section));
    assert.ok(patches[0]?.diff.includes('"socket.io": "2.5.1"'));
    assert.ok(commands.some((command) => command.includes("--ignore-scripts")));
  });
}

const npmFiles = (extra?: object) => ({
  "package.json": manifest(extra),
  "package-lock.json": locks["package-lock.json"]("2.3.0"),
});

test("reports the blocking parent when no release fits its range", async () => {
  const commands: string[] = [];
  const run = packageManager("package-lock.json", "~2.3.0", "2.5.1", commands);
  const { patches, reasons } = await plan(npmFiles(), run);
  assert.deepEqual(patches, []);
  assert.match(reasons[0] ?? "", /karma@5\.2\.3 requires socket\.io@~2\.3\.0.*Path: karma > socket\.io\./);
  assert.ok(commands.every((command) => command.startsWith("npm view")));
});

test("keeps an existing override for the same package and merges beside others", async () => {
  const run = packageManager("package-lock.json", "^2.3.0", "2.5.1", []);
  const taken = await plan(npmFiles({ overrides: { karma: { "socket.io": "2.3.0" } } }), run);
  assert.deepEqual(taken.patches, []);
  assert.match(taken.reasons[0] ?? "", /already pins socket\.io/);
  const merged = await plan(npmFiles({ overrides: { debug: "4.3.4" } }), run);
  assert.ok(merged.patches[0]?.diff.includes('"socket.io": "2.5.1"'));
  assert.ok(merged.patches[0]?.diff.includes('+    "debug": "4.3.4",'));
});

test("refuses when the refreshed lockfile still has the affected release", async () => {
  const { patches, reasons } = await plan(npmFiles(), packageManager("package-lock.json", "^2.3.0", "2.3.0", []));
  assert.deepEqual(patches, []);
  assert.match(reasons[0] ?? "", /did not apply/);
});

test("refuses a workspace repository without running anything", async () => {
  const commands: string[] = [];
  const run = packageManager("package-lock.json", "^2.3.0", "2.5.1", commands);
  const { reasons } = await plan(npmFiles({ workspaces: ["a"] }), run);
  assert.match(reasons[0] ?? "", /Workspaces/);
  assert.deepEqual(commands, []);
});

async function inRepository<T>(files: Record<string, string>, use: (root: string) => Promise<T>): Promise<T> {
  const root = await mkdtemp(join(tmpdir(), "offing-transitive-"));
  try {
    for (const [name, text] of Object.entries(files)) await writeFile(join(root, name), text);
    return await use(root);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

test("adds the overrides and their refusals to a fix plan, but not over another fixer's file", async () => {
  const run = packageManager("package-lock.json", "^2.3.0", "2.5.1", []);
  await inRepository(npmFiles(), async (root) => {
    const scan = await scanRepository(root, builtInDetectors, { noCache: true });
    const added: FixPlan = { patches: [], refusals: [] };
    await addTransitiveOverrides(scan, added, run);
    assert.deepEqual(
      added.patches.map(({ path, fixer }) => [path, fixer]),
      [
        ["package.json", "npm-transitive-override"],
        ["package-lock.json", "npm-transitive-override"],
      ],
    );
    const busy: FixPlan = { patches: [{ path: "package.json", diff: "", fixer: "other" }], refusals: [] };
    await addTransitiveOverrides(scan, busy, run);
    assert.equal(busy.patches.length, 1);
  });
  await inRepository(npmFiles({ workspaces: ["a"] }), async (root) => {
    const scan = await scanRepository(root, builtInDetectors, { noCache: true });
    const plan: FixPlan = { patches: [], refusals: [] };
    await addTransitiveOverrides(scan, plan, run);
    assert.equal(plan.refusals[0]?.fixer, "npm-transitive-override");
  });
});

test("fix --lockfile prints why a transitive package was left alone", async () => {
  await inRepository(npmFiles({ workspaces: ["a"] }), async (root) => {
    const { code, stderr } = await runCli(["fix", root, "--lockfile"]);
    assert.equal(code, 0, stderr);
    assert.match(stderr, /Workspaces are not supported yet/);
  });
});
