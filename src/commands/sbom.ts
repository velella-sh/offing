import process from "node:process";

import { enrichSbomFile } from "../sbom/enrich.js";
import { withPrepared } from "./runtime.js";
import type { CliCommand } from "./types.js";

export const command: CliCommand = {
  name: "sbom",
  flags: ["--data-version"],
  example: "offing sbom enrich bom.json",
  usage: [
    "  offing sbom enrich <bom.json> [--data-version <version>]   # print enriched CycloneDX or SPDX JSON; leaves the input unchanged",
  ],
  usageSlots: [45],
  run(args, ctx) {
    return withPrepared("sbom", args, ctx, async (state) => {
      const { args: full, dataVersionIndex } = state;
      const operands = full
        .slice(1)
        .filter(
          (_, index) =>
            dataVersionIndex === -1 || (index + 1 !== dataVersionIndex && index + 1 !== dataVersionIndex + 1),
        );
      const path = operands[1];
      if (operands.length !== 2 || operands[0] !== "enrich" || path === undefined || path.startsWith("-")) {
        return ctx.fail("usage", "Usage: offing sbom enrich <bom.json> [--data-version <version>]");
      }
      const bom = await enrichSbomFile(path);
      process.stdout.write(`${JSON.stringify(bom, null, 2)}\n`);
      return 0;
    });
  },
};
