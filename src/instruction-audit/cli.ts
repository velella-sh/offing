import { resolve } from "node:path";
import { parseArgs } from "node:util";
import { configureActiveData } from "../ebb-data.js";
import { auditInstructions } from "./index.js";
import { renderInstructionAudit } from "./report.js";

export async function runInstructionAudit(args: string[]): Promise<number> {
  const { values, positionals } = parseArgs({
    args,
    allowPositionals: true,
    options: {
      instructions: { type: "boolean" },
      json: { type: "boolean" },
      format: { type: "string" },
      "data-version": { type: "string" },
    },
  });
  if (positionals.length > 1 || positionals[0] === "-")
    throw new Error("Instruction audit takes one local repository root.");
  if (values.format && values.format !== "json" && values.format !== "markdown")
    throw new Error("Instruction audit supports json and markdown formats.");
  if (values.json && values.format === "markdown") throw new Error("Choose one instruction audit output format.");
  const version = values["data-version"] ?? process.env.OFFING_DATA_VERSION;
  if (version) configureActiveData({ pinnedVersion: version });
  const result = await auditInstructions(resolve(positionals[0] ?? "."));
  process.stdout.write(renderInstructionAudit(result, values.json === true || values.format === "json"));
  if (result.evidence.some(({ status }) => status === "error")) return 5;
  if (result.issues.some(({ reason }) => ["unreadable", "invalid-ignore-config", "discovery-limit"].includes(reason)))
    return 3;
  return 0;
}
