import { codexAdapter } from "../codex.js";
import { hooksFileReport } from "../setup-report.js";
import type { HostHook } from "../types.js";

export const hostHook: HostHook = {
  adapter: codexAdapter,
  stability: "stable",
  markers: [".codex"],
  binaries: ["codex"],
  async setup(options) {
    // Loaded on demand: the per-edit hook needs only the adapter, not the installer and its parsers.
    const { initCodexHooks } = await import("../../init-agents.js");
    const { dryRun, remove } = options;
    return hooksFileReport(await initCodexHooks(options), dryRun, remove, "Codex now runs Offing after apply_patch.");
  },
};
