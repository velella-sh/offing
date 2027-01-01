// Trusted adapter for the v0.1.9 recording of the agent-hooks and init-agents package.
// Exercises pure protocol parsing, response bytes, hook JSON edits, patch previews and settings merges,
// plus fixture-cache session-start output and deterministic pre-write responses.
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const originalCli = resolve(import.meta.dirname, "../.original/dist/src/cli.js");
const sessionFixtures = new Map();
const temporaryRoots = [];
process.once("exit", () => {
  for (const root of temporaryRoots) {
    try {
      rmSync(root, { recursive: true, force: true });
    } catch {
      // Best effort cleanup for recording scratch directories.
    }
  }
});

function sessionEnvironment(cache, version) {
  return {
    ...process.env,
    OFFING_CACHE_DIR: cache,
    OFFING_DATA_VERSION: version,
    OFFING_NO_CACHE: "0",
  };
}

function ensureSessionFixture(kind) {
  if (sessionFixtures.has(kind)) return sessionFixtures.get(kind);
  const root = mkdtempSync(join(tmpdir(), `offing-record-session-${kind}-`));
  temporaryRoots.push(root);
  const cache = join(root, "cache");
  const clock = join(root, "clock.mjs");
  writeFileSync(
    clock,
    'const fixed = Date.parse("2026-12-29T12:00:00.000Z");\n' +
      "const RealDate = Date;\n" +
      "globalThis.Date = class extends RealDate {\n" +
      "  constructor(...args) { super(...(args.length ? args : [fixed])); }\n" +
      "  static now() { return fixed; }\n" +
      "};\n",
  );
  if (kind === "cache") {
    writeFileSync(join(root, ".nvmrc"), "18\n");
    const scan = spawnSync(
      process.execPath,
      ["--import", pathToFileURL(clock).href, originalCli, "scan", ".", "--json"],
      { cwd: root, env: sessionEnvironment(cache, "bundled"), encoding: "utf8" },
    );
    if (scan.status !== 0) throw new Error(`session fixture scan failed: ${scan.stderr}`);
  }
  const fixture = { root, cache, clock };
  sessionFixtures.set(kind, fixture);
  return fixture;
}

function runSessionStartCase(input) {
  const kind = input.fixture === "invalid-data" ? "cache" : input.fixture;
  const fixture = ensureSessionFixture(kind);
  const version = input.fixture === "invalid-data" ? "invalid-dataset" : "bundled";
  const args = Array.isArray(input.args) ? input.args : [];
  const result = spawnSync(
    process.execPath,
    ["--import", pathToFileURL(fixture.clock).href, originalCli, "hook", "session-start", ...args],
    {
      cwd: fixture.root,
      env: sessionEnvironment(fixture.cache, version),
      input: "{}\n",
      encoding: "utf8",
    },
  );
  if (result.error) throw result.error;
  return { stdout: result.stdout, stderr: result.stderr, exitCode: result.status ?? 1 };
}

function replaceRoot(value, root) {
  if (typeof value === "string") return value.replaceAll("$ROOT", root);
  if (Array.isArray(value)) return value.map((item) => replaceRoot(item, root));
  if (value && typeof value === "object") {
    return Object.fromEntries(
      Object.entries(value).map(([key, item]) => [key, replaceRoot(item, root)]),
    );
  }
  return value;
}

async function runPrewriteResponse(input, importOriginal) {
  const { preWriteResponse } = await importOriginal("agent-hooks/pre-write.js");
  const root = mkdtempSync(join(tmpdir(), "offing-record-prewrite-"));
  temporaryRoots.push(root);
  try {
    for (const [name, content] of Object.entries(input.files ?? {})) {
      const file = join(root, name);
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, content);
    }
    const payload = replaceRoot(input.payload, root);
    const env = replaceRoot(input.env ?? {}, root);
    process.env.OFFING_DATA_VERSION = "bundled";
    const response = await preWriteResponse(
      input.host,
      payload,
      env,
      input.gate ?? "medium",
    );
    return { stdout: response.stdout, stderr: response.stderr, exitCode: response.exitCode };
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

const hostModules = {
  "claude-code": "agent-hooks/claude-code.js",
  cline: "agent-hooks/cline.js",
  codex: "agent-hooks/codex.js",
  copilot: "agent-hooks/copilot.js",
  cursor: "agent-hooks/cursor.js",
  devin: "agent-hooks/devin.js",
  gemini: "agent-hooks/gemini.js",
};

const parseExport = {
  "claude-code": "parseClaudeCodePayload",
  cline: "parseClinePayload",
  codex: "parseCodexPayload",
  copilot: "parseCopilotPayload",
  cursor: "parseCursorPayload",
  devin: "parseDevinPayload",
  gemini: "parseGeminiPayload",
};

const adapterExport = {
  "claude-code": "claudeCodeAdapter",
  cline: "clineAdapter",
  codex: "codexAdapter",
  copilot: "copilotAdapter",
  cursor: "cursorAdapter",
  devin: "devinAdapter",
  gemini: "geminiAdapter",
};

export async function run(input, importOriginal) {
  switch (input.op) {
    case "findingsForEdit": {
      const { findingsForEdit } = await importOriginal("agent-hooks/index.js");
      return findingsForEdit(input.findings, input.edit);
    }
    case "host.parse": {
      const mod = await importOriginal(hostModules[input.host]);
      const value = mod[parseExport[input.host]](input.payload, input.env ?? {});
      return value === undefined ? undefined : value;
    }
    case "host.respond": {
      const mod = await importOriginal(hostModules[input.host]);
      return mod[adapterExport[input.host]].respond(input.findings);
    }
    case "codex.patchFileNames": {
      const { patchFileNames } = await importOriginal("agent-hooks/codex.js");
      return patchFileNames(input.command);
    }
    case "json.insert": {
      const { insertHook } = await importOriginal("agent-hooks/json-edit.js");
      return insertHook(input.text, input.spec);
    }
    case "json.remove": {
      const { removeHook } = await importOriginal("agent-hooks/json-edit.js");
      return removeHook(input.text, input.spec);
    }
    case "pending.patches": {
      const { pendingPatches } = await importOriginal("agent-hooks/pending-patch.js");
      return pendingPatches(input.command);
    }
    case "pending.preview": {
      const { previewPatch } = await importOriginal("agent-hooks/pending-patch.js");
      const value = previewPatch(input.patch, input.original);
      return value === undefined ? undefined : value;
    }
    case "setup.report": {
      const { hooksFileReport } = await importOriginal("agent-hooks/setup-report.js");
      return hooksFileReport(input.result, input.dryRun, input.remove, input.done);
    }
    case "registry.builtIn": {
      const { builtInHostHooks } = await importOriginal("agent-hooks/registry.js");
      const hooks = await builtInHostHooks();
      return hooks.map((hook) => ({
        id: hook.adapter.id,
        stability: hook.stability,
        markers: hook.markers,
        binaries: hook.binaries,
      }));
    }
    case "init.merge": {
      const mod = await importOriginal("init-agents.js");
      const fn = mod[input.fn];
      if (typeof fn !== "function") throw new Error(`missing init-agents export ${input.fn}`);
      return fn(input.document);
    }
    case "init.constants": {
      const mod = await importOriginal("init-agents.js");
      const result = {};
      for (const key of input.keys) result[key] = mod[key];
      return result;
    }
    case "session.start":
      return runSessionStartCase(input);
    case "prewrite.response":
      return runPrewriteResponse(input, importOriginal);
    default:
      throw new Error(`unknown agent-hooks adapter op ${JSON.stringify(input.op)}`);
  }
}
