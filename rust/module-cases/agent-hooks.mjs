// Trusted adapter for the v0.1.9 recording of the agent-hooks and init-agents package.
// Exercises pure protocol parsing, response bytes, hook JSON edits, patch previews and settings merges.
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
    default:
      throw new Error(`unknown agent-hooks adapter op ${JSON.stringify(input.op)}`);
  }
}
