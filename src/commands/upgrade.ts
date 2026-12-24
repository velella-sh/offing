import { resolve } from "node:path";
import process from "node:process";

import { OffingError } from "../offing-error.js";
import type { UpgradePlan } from "../upgrade/direct.js";
import type { CliCommand, CommandContext } from "./types.js";

const USAGE = "Usage: offing upgrade <name> <version> [path] [--dry-run | --pr]";

async function openPullRequest(root: string, plan: UpgradePlan, ctx: CommandContext): Promise<number> {
  // Loaded on demand: every command, the edit hook included, pays for what this module imports.
  const { originRepository } = await import("../actions-rescue.js");
  const { githubFleetToken } = await import("../fleet/remote.js");
  const { git } = await import("../fix/git.js");
  const { publishUpgrade } = await import("../upgrade/publish.js");
  const token = await githubFleetToken();
  if (!token) return ctx.fail("usage", "Set GITHUB_TOKEN or GH_TOKEN, or run gh auth login.");
  // The configured address still names the repository when a `url.insteadOf` rule routes it through a mirror.
  const urls = await Promise.all(
    [
      ["remote", "get-url", "origin"],
      ["config", "--get", "remote.origin.url"],
    ].map(async (args) => (await git(root, args)).trim()),
  );
  const repository = urls.map((url) => originRepository(url)).find(Boolean);
  if (!repository) return ctx.fail("usage", "--pr needs a github.com origin remote.");
  const { status, branch, url, reason } = await publishUpgrade(plan, { root, repository, token });
  if (status === "deferred") {
    process.stderr.write(`No pull request was opened: ${reason}\n`);
    return 1;
  }
  if (status === "protected")
    return ctx.fail("usage", `${branch} has commits Offing did not make; review or delete it first.`);
  process.stdout.write(`Pull request ${status}: ${url ?? branch}\n`);
  return 0;
}

async function apply(root: string, plan: UpgradePlan, flags: ReadonlySet<string>, ctx: CommandContext) {
  if (flags.has("--dry-run")) {
    const { renderDiff } = await import("../agent-instructions.js");
    for (const { path, before, after } of plan.changes)
      process.stdout.write(`${renderDiff(path, before.replace(/\n$/, ""), after.replace(/\n$/, ""))}\n`);
    return 0;
  }
  if (flags.has("--pr")) return openPullRequest(root, plan, ctx);
  const { writeChanges } = await import("../upgrade/publish.js");
  await writeChanges(root, plan.changes);
  for (const { path } of plan.changes) process.stdout.write(`Updated ${path}\n`);
  return 0;
}

export const command: CliCommand = {
  name: "upgrade",
  flags: ["--dry-run", "--pr"],
  example: "offing upgrade nodejs 24 --dry-run",
  usage: [
    "  offing upgrade <name> <version> [path] [--dry-run | --pr]   # move a runtime, image or direct npm package to a version; --pr opens a pull request",
  ],
  async run(args, ctx) {
    const flags = new Set(args.filter((argument) => argument.startsWith("-")));
    const [name, version, path = ".", ...rest] = args.filter((argument) => !argument.startsWith("-"));
    const known = [...flags].every((flag) => flag === "--dry-run" || flag === "--pr");
    if (!name || !version || rest.length > 0 || !known || flags.size > 1) return ctx.fail("usage", USAGE);
    const root = resolve(path);
    try {
      const { planUpgrade } = await import("../upgrade/direct.js");
      const plan = await planUpgrade(root, name, version);
      for (const warning of plan.warnings) process.stderr.write(`warning: ${name} ${version}: ${warning}\n`);
      for (const refusal of plan.refusals) process.stderr.write(`warning: ${refusal}\n`);
      if (plan.changes.length === 0) {
        process.stderr.write(`Nothing to change for ${name} ${version}.\n`);
        return plan.refusals.length === 0 ? 0 : 1;
      }
      return await apply(root, plan, flags, ctx);
    } catch (error) {
      if (error instanceof OffingError) return ctx.failError(error);
      return ctx.fail("usage", error instanceof Error ? error.message : String(error));
    }
  },
};
