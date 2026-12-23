import { geminiAdapter } from "../gemini.js";
import { hooksFileReport } from "../setup-report.js";
import type { HostHook } from "../types.js";

export const hostHook: HostHook = {
  adapter: geminiAdapter,
  stability: "beta",
  markers: [".gemini"],
  binaries: ["gemini"],
  async setup(options) {
    // Loaded on demand: the per-edit hook needs only the adapter, not the installer and its parsers.
    const { initGeminiHooks } = await import("../../init-agents.js");
    const { dryRun, remove } = options;
    return hooksFileReport(
      await initGeminiHooks(options),
      dryRun,
      remove,
      "Gemini CLI now runs Offing after write_file and replace.",
    );
  },
};
