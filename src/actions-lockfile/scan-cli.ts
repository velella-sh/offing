import { resolve } from "node:path";
import { parseArgs } from "node:util";
import type { CommandContext } from "../commands/types.js";
import { renderActionLocks, scanActionLocks } from "./scan-adapter.js";

const string = { type: "string" } as const;
const boolean = { type: "boolean" } as const;

export async function runActionLocksCli(args: string[], ctx: CommandContext): Promise<number> {
  const { values, positionals } = parseArgs({
    args,
    options: { "actions-lock": boolean, json: boolean, base: string, head: string },
    allowPositionals: true,
  });
  if (positionals.length > 1) throw new Error("--actions-lock takes one local repository root.");
  const { base, head } = values;
  if ((base === undefined) !== (head === undefined)) throw new Error("--actions-lock needs both --base and --head.");
  const report = await scanActionLocks(
    resolve(positionals[0] ?? "."),
    base !== undefined && head !== undefined ? { base, head } : undefined,
  );
  process.stdout.write(
    ctx.jsonErrors || values.json ? JSON.stringify(report, null, 2) + "\n" : renderActionLocks(report),
  );
  return 0;
}
