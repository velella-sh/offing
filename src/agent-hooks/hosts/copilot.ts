import { copilotAdapter } from "../copilot.js";
import { hooksFileReport } from "../setup-report.js";
import type { HostHook } from "../types.js";

export const hostHook: HostHook = {
  adapter: copilotAdapter,
  stability: "beta",
  markers: [".copilot", ".github/hooks", ".github/copilot-instructions.md"],
  binaries: ["copilot"],
  async setup(options) {
    // Loaded on demand: the per-edit hook needs only the adapter, not the installer and its parsers.
    const { initCopilotHooks } = await import("../../init-agents.js");
    const { dryRun, remove } = options;
    return hooksFileReport(
      await initCopilotHooks(options),
      dryRun,
      remove,
      "GitHub Copilot now runs Offing after create and edit.",
    );
  },
};
