import { devinAdapter } from "../devin.js";
import { hooksFileReport } from "../setup-report.js";
import type { HostHook } from "../types.js";

export const hostHook: HostHook = {
  adapter: devinAdapter,
  stability: "beta",
  markers: [".devin"],
  binaries: ["devin"],
  async setup(options) {
    // Loaded on demand: the per-edit hook needs only the adapter, not the installer and its parsers.
    const { initDevinHooks } = await import("../../init-agents.js");
    const { dryRun, remove } = options;
    return hooksFileReport(
      await initDevinHooks(options),
      dryRun,
      remove,
      "Devin Local now runs Offing after write, edit, and apply_patch.",
    );
  },
};
