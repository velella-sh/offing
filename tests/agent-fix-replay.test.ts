import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { checkAgentGuard } from "../src/agent-guard.js";
import { hookResponse } from "../src/agent-hooks/command.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import { packageFixCommand } from "../src/fix-hint.js";

// A recorded replay: no model and no key. The "agent" does only what the hook's own `Run:` line says.
const requested = { name: "fixture", private: true, dependencies: { jade: "^1.11.0" } };
const COMMAND = "npm uninstall jade && npm install pug";

type Manifest = { dependencies: Record<string, string> };

function payload(host: string, root: string, content: string) {
  const path = join(root, "package.json");
  if (host === "codex") {
    const lines = content.split("\n").map((line) => `+${line}`);
    const command = ["*** Begin Patch", "*** Add File: package.json", ...lines, "*** End Patch"].join("\n");
    return { cwd: root, hook_event_name: "PreToolUse", tool_name: "apply_patch", tool_input: { command } };
  }
  return {
    cwd: root,
    hook_event_name: host === "cursor" ? "preToolUse" : "PostToolUse",
    tool_name: "Write",
    tool_input: { file_path: path, content },
  };
}

/** Applies the command to the manifest the way npm would, without a network. */
function apply(command: string, manifest: Manifest): Manifest {
  const match = /^npm uninstall (\S+) && npm install (\S+)$/.exec(command);
  assert.ok(match?.[1] && match[2], command);
  const { [match[1]]: _removed, ...kept } = manifest.dependencies;
  return { ...manifest, dependencies: { ...kept, [match[2]]: "*" } };
}

for (const host of ["claude-code", "codex", "cursor"]) {
  test(`${host}: the fix command from one session leaves nothing to repeat in the next`, async () => {
    const root = await mkdtemp(join(tmpdir(), "offing-fix-replay-"));
    try {
      await mkdir(root, { recursive: true });
      const run = async (manifest: Manifest) => {
        const content = JSON.stringify(manifest, null, 2);
        if (host === "claude-code") await writeFile(join(root, "package.json"), content);
        const answer = await hookResponse([host], JSON.stringify(payload(host, root, content)));
        return `${answer.stdout}${answer.stderr}`;
      };

      const first = await run(requested);
      assert.ok(first.includes(`Run: ${COMMAND}`), first);

      const fixed = apply(COMMAND, requested);
      await writeFile(join(root, "package.json"), JSON.stringify(fixed, null, 2));
      assert.equal(await run(fixed), "");
      const next = await scanRepository(root, builtInDetectors);
      assert.deepEqual(next.findings, []);
      assert.equal(JSON.parse(await readFile(join(root, "package.json"), "utf8")).dependencies.pug, "*");
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });
}

test("the guard answer carries the command and the suggested version", async () => {
  const dependency = await checkAgentGuard({
    schemaVersion: "offing.agent-guard.request.v1",
    purl: "pkg:npm/jade@1.11.0",
  });
  assert.equal(dependency.fixCommand, COMMAND);
  const runtime = await checkAgentGuard({
    schemaVersion: "offing.agent-guard.request.v1",
    snippet: { path: "Dockerfile", content: "FROM node:16\n" },
  });
  assert.match(runtime.suggestedVersion ?? "", /^\d+$/);
  assert.equal(runtime.fixCommand, undefined);
  const action = await checkAgentGuard({
    schemaVersion: "offing.agent-guard.request.v1",
    snippet: {
      path: ".github/workflows/ci.yml",
      content: "on: push\njobs:\n  a:\n    steps:\n      - uses: actions/checkout@v4\n",
    },
  });
  assert.equal(action.suggestedVersion, "v5");
});

test("no command for API names, stdlib modules or unsafe input", () => {
  assert.equal(packageFixCommand("pkg:npm/%40hapi/joi@17.0.0", "joi"), "npm uninstall @hapi/joi && npm install joi");
  assert.equal(
    packageFixCommand("pkg:pypi/sklearn", "scikit-learn"),
    "pip uninstall -y sklearn && pip install scikit-learn",
  );
  for (const replacement of ["URL", "Array.prototype.sort", "fetch", "latest", "url", "a or b", "x; rm -rf /", "-g"])
    assert.equal(packageFixCommand("pkg:npm/request", replacement), undefined, replacement);
  assert.equal(packageFixCommand("pkg:npm/a%20b", "pug"), undefined);
  assert.equal(packageFixCommand("pkg:cargo/a", "b"), undefined);
});
