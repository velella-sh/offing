import process from "node:process";

import { AgentFileError } from "../agent-instructions.js";
import { applySetup, installSetupSkills, planSetup } from "../setup.js";
import type { SetupEntry, SetupPlan } from "../setup.js";
import type { CliCommand, CommandContext } from "./types.js";
import { t } from "../i18n.js";

const usage = (): string => t("Usage: {command}", { command: "offing setup [path] [--yes] [--dry-run]" });

/** What `setup` accepts besides a path. */
const FLAGS = new Set(["--yes", "-y", "--dry-run"]);

/** The line printed for each planned change to one instruction file. */
const PLAN_LINES: Readonly<Record<SetupEntry["change"], (file: string) => string>> = {
  created: (file) => t("Would create {file}", { file }),
  added: (file) => t("Would add the Offing section to {file}", { file }),
  updated: (file) => t("Would update the Offing section in {file}", { file }),
  unchanged: (file) => t("Already current: {file}", { file }),
};

/** The flags and the single path, or `undefined` when the arguments are not `setup`'s. */
function readChoice(args: readonly string[]): { root: string; dryRun: boolean; yes: boolean } | undefined {
  const positional = args.filter((argument) => !argument.startsWith("-"));
  if (args.some((argument) => argument.startsWith("-") && !FLAGS.has(argument)) || positional.length > 1)
    return undefined;
  return {
    root: positional[0] ?? ".",
    dryRun: args.includes("--dry-run"),
    yes: args.includes("--yes") || args.includes("-y"),
  };
}

/** Prints the detected hosts, one verb line per instruction file with its diff, and the Skill offers. */
function printPlan(plan: SetupPlan): void {
  process.stdout.write(`${t("Detected: {list}", { list: plan.detected.join(", ") })}\n\n`);
  for (const entry of plan.entries) {
    process.stdout.write(`${PLAN_LINES[entry.change](entry.file)} (${entry.hosts.join(", ")})\n`);
    if (entry.diff) process.stdout.write(`\n${entry.diff}\n\n`);
  }
  if (plan.skills.length > 0) {
    process.stdout.write(`\n${t("Skill install (supported hosts):")}\n`);
    for (const offer of plan.skills) process.stdout.write(`  ${offer.host}: ${offer.command}\n`);
  }
}

/**
 * The answer to "may I write this?" when the caller gave no `--yes`. A return value other than `undefined` is the
 * exit code to hand back: a usage error with nobody to ask, or the plain refusal of a "no".
 */
async function confirmWrite(ctx: CommandContext): Promise<number | undefined> {
  if (!process.stdin.isTTY)
    return ctx.fail(
      "usage",
      t("Confirmation needed: pass --yes to write these changes, or --dry-run to only print them."),
    );
  const readline = await import("node:readline/promises");
  const prompt = readline.createInterface({ input: process.stdin, output: process.stdout });
  const answer = await prompt.question(`${t("Apply these changes?")} [y/N] `);
  prompt.close();
  if (/^y(es)?$/i.test(answer.trim())) return undefined;
  process.stdout.write(`${t("Nothing was written.")}\n`);
  return 0;
}

/**
 * Skill install uses the network; only with `--yes`, never in dry-run, never on interactive file confirm alone.
 * Without `--yes` the command is only shown.
 */
function installSkills(plan: SetupPlan, root: string, yes: boolean, ctx: CommandContext): number {
  if (plan.skills.length === 0) return 0;
  if (!yes) {
    process.stdout.write(`${t("Pass --yes to install the Skill, or run the command above.")}\n`);
    return 0;
  }
  const result = installSetupSkills(plan, { cwd: root });
  if (result.installed.length > 0)
    process.stdout.write(`${t("Installed the Skill for {list}.", { list: result.installed.join(", ") })}\n`);
  for (const failure of result.failed)
    process.stderr.write(`${t("Skill install failed for {list}.", { list: `${failure.host}: ${failure.detail}` })}\n`);
  if (result.failed.length > 0)
    return ctx.fail(
      "internal",
      t("Skill install failed for {list}.", { list: result.failed.map((item) => item.host).join(", ") }),
    );
  return 0;
}

/** `setup`: adds the Offing section to the instruction file of every detected agent host, and offers the Skill. */
export const command: CliCommand = {
  name: "setup",
  flags: ["--yes", "--dry-run", "--proposal", "--output", "--public-snapshot", "--replay-evidence"],
  example: "offing setup --dry-run",
  usage: [
    "  offing setup [path] [--yes] [--dry-run]",
    "  offing setup <path|owner/repo> --proposal --output <directory> [--public-snapshot] [--replay-evidence <file>]",
  ],
  usageSlots: [54],
  async run(args, ctx) {
    if (args.includes("--proposal")) {
      const { runSetupProposal } = await import("./internal/adoption.js");
      return runSetupProposal(args, ctx);
    }
    const choice = readChoice(args);
    if (!choice) return ctx.fail("usage", usage());
    const { root, dryRun, yes } = choice;
    try {
      const plan = await planSetup(root);
      if (plan.entries.length === 0) {
        process.stdout.write(
          `${t("No agent host configuration found (looked for Claude Code, Codex, Cursor, Gemini CLI, GitHub Copilot, Kilo Code, Windsurf, Cline, and Aider).")}\n${t("Run `offing init --agents` to add the section to AGENTS.md or CLAUDE.md.")}\n`,
        );
        return 0;
      }
      printPlan(plan);
      const filesNeedWrite = plan.entries.some((entry) => entry.change !== "unchanged");
      if (!filesNeedWrite && plan.skills.length === 0) {
        process.stdout.write(`${t("Nothing to change.")}\n`);
        return 0;
      }
      if (dryRun) {
        process.stdout.write(`${t("Dry run: nothing was written.")}\n`);
        return 0;
      }
      if (filesNeedWrite && !yes) {
        const refused = await confirmWrite(ctx);
        if (refused !== undefined) return refused;
      }
      if (filesNeedWrite) {
        const written = await applySetup(root, plan);
        process.stdout.write(`${t("Updated {file}.", { file: written.join(", ") })}\n`);
      } else {
        process.stdout.write(`${t("Instruction files are already current.")}\n`);
      }
      return installSkills(plan, root, yes, ctx);
    } catch (error) {
      if (error instanceof AgentFileError) return ctx.failError(error);
      throw error;
    }
  },
};
