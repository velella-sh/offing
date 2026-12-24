import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test, { type TestContext } from "node:test";
import { validateRegistryV2 } from "@velella/ebb/registry";

import { importSpecifiers } from "../src/detectors/npm/specifiers.js";
import { npmDetector } from "../src/detectors/npm/index.js";
import { pythonDetector } from "../src/detectors/python/index.js";
import { scriptBlock } from "../src/detectors/python/script-block.js";
import { scriptManifestEdit } from "../src/fix/codemods/packages/python.js";
import { applyEdits, type Edit } from "../src/fix/codemods/shared/edits.js";
import { getActiveData } from "../src/ebb-data.js";
import { scanRepository } from "../src/engine/index.js";
import { planFixReport, renderPatches } from "../src/fix/index.js";

async function repository(context: TestContext, files: Record<string, string>): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-script-deps-"));
  context.after(() => rm(root, { recursive: true, force: true }));
  for (const [name, contents] of Object.entries(files)) await writeFile(join(root, name), contents);
  return root;
}

async function fix(root: string) {
  const result = await scanRepository(root, [npmDetector, pythonDetector]);
  const plan = await planFixReport(result);
  if (plan.patches.length > 0) {
    execFileSync("git", ["apply"], { cwd: root, input: renderPatches(plan.patches) });
  }
  return { result, plan };
}

const PYTHON = `# /// script
# requires-python = ">=3.8"
# dependencies = [
#   "sklearn==0.0",
#   "rich",
# ]
# ///
print("sklearn==0.0")
`;

test("a PEP 723 block is read at its own lines and fixed in place", async (context) => {
  const root = await repository(context, { "tool.py": PYTHON });
  const { result } = await fix(root);
  const found = result.findings.map(({ ruleId, location }) => [ruleId, location.path, location.line]);
  assert.deepEqual(
    found
      .filter(([rule]) => String(rule).startsWith("python."))
      .map(([, path, line]) => `${path}:${line}`)
      .sort(),
    ["tool.py:2", "tool.py:4"],
  );

  const after = await readFile(join(root, "tool.py"), "utf8");
  assert.match(after, /^# requires-python = ">=3\.\d+"$/m);
  // Code outside the block is left alone.
  assert.match(after, /print\("sklearn==0\.0"\)/);
});

// No bundled Python successor names a version range yet, so the swap is tested on the edit itself.
test("a successor swap stays inside the script block", () => {
  const edits = scriptManifestEdit(PYTHON.replace("sklearn==0.0", "old==1.0"), "old", "new", "vers:pypi/2.0");
  assert.notEqual(typeof edits, "string");
  const after = applyEdits(PYTHON.replace("sklearn==0.0", "old==1.0"), edits as Edit[]);
  assert.match(after, /#   "new==2\.0",/);
  assert.match(after, /print\("sklearn==0\.0"\)/);
});

test("fix swaps a script dependency unless the script has its own lockfile", async (context) => {
  const data = await getActiveData();
  const read = data.readSync.bind(data);
  const registry = validateRegistryV2(structuredClone(read("registry/python.json")));
  const sklearn = registry.rules.find(({ id }) => id === "python.package.sklearn.deprecated");
  assert.ok(sklearn?.replacements?.[0]);
  sklearn.replacements[0].vers = "vers:pypi/2.0";
  context.mock.method(data, "readSync", (path: string) => (path === "registry/python.json" ? registry : read(path)));
  const script = '# /// script\n# dependencies = ["sklearn==1.0"]\n# ///\n';
  const root = await repository(context, { "free.py": script, "locked.py": script, "locked.py.lock": "" });

  const { plan } = await fix(root);
  assert.equal(await readFile(join(root, "free.py"), "utf8"), script.replace("sklearn==1.0", "scikit-learn==2.0"));
  assert.equal(await readFile(join(root, "locked.py"), "utf8"), script);
  assert.match(plan.refusals.map(({ reason }) => reason).join("\n"), /locked\.py\.lock/);
});

test("only one closed script block counts", () => {
  assert.equal(scriptBlock("# /// script\n# dependencies = []\n"), undefined);
  assert.equal(scriptBlock("# /// script\n# ///\n\n# /// script\n# ///\n"), undefined);
  assert.deepEqual(scriptBlock("# /// script\r\n# a = 1\r\n# ///\r\n"), [{ index: 1, prefix: "# ", toml: "a = 1" }]);
});

test("specifiers are read from code, not from comments or strings", () => {
  const source = [
    'import Router from "npm:koa-router@>=10.0.0";',
    'export * from "jsr:@std/path@1.0.0";',
    'const lazy = await import("npm:/@scope/name@^1/sub");',
    '// import x from "npm:commented@1";',
    "const text = 'import x from \"npm:quoted@1\"';",
    "const built = await import(`npm:left-pad@${version}`);",
    'const joined = require("npm:" + name);',
  ].join("\n");
  const { literal, computed } = importSpecifiers(source, "typescript");

  assert.deepEqual(
    literal.map(({ registry, name, range, subpath, line }) => [registry, name, range, subpath, line]),
    [
      ["npm", "koa-router", ">=10.0.0", "", 1],
      ["jsr", "@std/path", "1.0.0", "", 2],
      ["npm", "@scope/name", "^1", "/sub", 3],
    ],
  );
  assert.equal(source.slice(literal[0]?.start).startsWith("npm:koa-router"), true);
  assert.deepEqual(
    computed.map(({ line }) => line),
    [6, 7],
  );
});

test("an npm: import is judged and renamed where it is written", async (context) => {
  const script = [
    'import Router from "npm:koa-router@^10.0.0";',
    'import "jsr:@std/assert@1";',
    "new Router();",
    "",
  ].join("\n");
  const root = await repository(context, { "serve.ts": script });
  const { result } = await fix(root);

  const [finding] = result.findings;
  assert.equal(result.findings.length, 1);
  assert.equal(finding?.ruleId, "npm.package.koa-router.deprecated");
  assert.deepEqual(finding?.location, { path: "serve.ts", line: 1 });
  assert.match(JSON.stringify(result.unclassified), /jsr:@std\/assert@1/);
  assert.equal(
    await readFile(join(root, "serve.ts"), "utf8"),
    script.replace("npm:koa-router@^10.0.0", "npm:@koa/router@^12.0.0"),
  );
});

test("a version the successor range cannot keep is refused", async (context) => {
  const root = await repository(context, { "serve.ts": 'import Router from "npm:koa-router@10.0.0";\n' });
  const { plan } = await fix(root);
  assert.deepEqual(plan.patches, []);
  assert.match(plan.refusals[0]?.reason ?? "", /version style/);
});
