import process from "node:process";
import { resolve } from "node:path";
import { parseArgs } from "node:util";

import { FleetForecastInputError, readForecastJson, readPreviousForecast } from "../fleet-forecast/input.js";
import { OffingError } from "../offing-error.js";
import { writeOrgDashboard } from "../org-dashboard/export.js";
import type { CliCommand, CommandContext } from "./types.js";

const usage =
  "  offing org-dashboard <fleet.json> --out <dir> [--previous <forecast.json>]  # export an organization dashboard";

async function run(args: string[], ctx: CommandContext): Promise<number> {
  let parsed: ReturnType<typeof parseArgs>;
  try {
    const options = { out: { type: "string" }, previous: { type: "string" } } as const;
    parsed = parseArgs({ args, allowPositionals: true, options });
  } catch {
    return ctx.fail("usage", usage);
  }
  const [file] = parsed.positionals;
  const { out, previous } = parsed.values;
  if (!file || parsed.positionals.length !== 1 || typeof out !== "string" || !out.trim()) {
    return ctx.fail("usage", usage);
  }
  try {
    const before = typeof previous === "string" ? await readPreviousForecast(previous) : undefined;
    await writeOrgDashboard(await readForecastJson(file), resolve(out), before);
  } catch (error) {
    if (error instanceof OffingError || error instanceof FleetForecastInputError) {
      return ctx.fail("usage", error.message);
    }
    throw error;
  }
  process.stdout.write("Exported organization dashboard data and page configuration.\n");
  return 0;
}

export const command: CliCommand = {
  name: "org-dashboard",
  flags: ["--out", "--previous"],
  example: "offing org-dashboard fleet.json --out dashboard",
  usage: [usage],
  run,
};
