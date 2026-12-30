import process from "node:process";

import { AgentFileError } from "../agent-instructions.js";
import type { Severity } from "../domain.js";
import { severityValues } from "../domain.js";
import { builtInHostHooks } from "../agent-hooks/registry.js";
import { clearAgentMemory, enableAgentMemory, memoryInstructions } from "../agent-memory/init-handlers.js";
import { initAgents } from "../init-agents.js";
import type { AgentFileName } from "../init-agents.js";
import { detectedHookHosts, initHooks } from "../init-hooks.js";
import type { InitHooksResult } from "../init-hooks.js";
import { initPersonal } from "../init-personal.js";
import {
  planInitSetup,
  applyInitSetup,
  hasWritables,
  initAgent,
  planSummary,
  listAnd,
  siteSuggestion,
} from "../init.js";
import type { InitStep } from "../init.js";
import type { CliCommand, CommandContext } from "./types.js";
import { t } from "../i18n.js";

/** `init` with no flags asks what to set up (guided); `init --agents`, `--hooks`, and `--personal` do one thing without asking. */
export const command: CliCommand = {
  name: "init",
  flags: [
    "--ci",
    "--job",
    "--merge-queue",
    "--session",
    "--agents",
    "--hooks",
    "--personal",
    "--hooks-for",
    "--list",
    "--remove",
    "--file",
    "--fail-on",
    "--yes",
    "--dry-run",
    "--agent-memory",
    "--clear-agent-memory",
  ],
  example: "offing init --hooks --dry-run",
  usage: [
    "  offing init [path] [--file AGENTS.md|CLAUDE.md] [--fail-on <severity>] [--yes] [--dry-run]   # ask what to set up; apply the defaults for CI, the pre-push hook, and agents",
    "  offing init agent [path] [--file AGENTS.md|CLAUDE.md] [--dry-run]   # detect agent host and write matching config",
    "  offing init --agents [path] [--file AGENTS.md|CLAUDE.md] [--dry-run]",
    "  offing init --hooks [path] [--fail-on <severity>] [--dry-run]   # git pre-push hook; combine with --agents",
    "  offing init --personal [--fail-on <severity>] [--yes] [--dry-run]   # global config and pre-push hook for every repository",
    "  offing init --hooks-for <host> [path] [--dry-run]   # post-edit hook for one detected agent host\n  offing init --hooks --list [path]   # show agent hook stability and availability\n  offing init --hooks --remove [--hooks-for <host>] [path] [--dry-run]   # remove managed agent hooks",
    "  offing init --ci <observe|protect|enforce|remove> [path] [--job <workflow>#<job> | --merge-queue] [--dry-run | --yes]",
    "  offing init --agent-memory [path] [--dry-run]   # remember repeated hook rejections for this project, locally; off by default\n  offing init --agents --agent-memory [path]   # write the suggestions into a managed block; --agents --dry-run previews them\n  offing init --clear-agent-memory [path] [--dry-run]   # delete this project's memory and turn it off",
  ],
  usageSlots: [49, 50, 51, 52, 53],
  run(args, ctx) {
    return runInit(args, ctx);
  },
};

async function confirmOnTerminal(summary: string, defaultYes = false): Promise<boolean> {
  if (!process.stdin.isTTY)
    throw new AgentFileError(t("Confirmation needs a terminal; pass --yes to confirm, or --dry-run to preview."));
  const { createInterface } = await import("node:readline/promises");
  const rl = createInterface({ input: process.stdin, output: process.stdout });
  try {
    const answer = (await rl.question(`${summary}\n${t("Continue?")} [${defaultYes ? "Y" : "y"}/N] `)).trim();
    return defaultYes ? !/^n(o)?$/i.test(answer) : /^y(es)?$/i.test(answer);
  } finally {
    rl.close();
  }
}

const initUsage = (): string =>
  `${t("Usage: {command}", {
    command:
      "offing init [agent] [--agents] [--hooks] [--personal] [--hooks-for <host>] [--list | --remove] [path] [--file AGENTS.md|CLAUDE.md] [--fail-on <severity>] [--yes] [--dry-run] [--agent-memory] [--clear-agent-memory]",
  })}\n`;
const agentUsage = (): string =>
  `${t("Usage: {command}", { command: "offing init agent [path] [--file AGENTS.md|CLAUDE.md] [--dry-run]" })}\n`;

/** The `init` flags that choose what to set up, and the operands and values they take. */
interface InitOptions {
  readonly agents: boolean;
  readonly hooks: boolean;
  readonly personal: boolean;
  readonly hooksFor: string | undefined;
  readonly guided: boolean;
  readonly list: boolean;
  readonly remove: boolean;
  readonly dryRun: boolean;
  readonly yes: boolean;
  readonly root: string;
  readonly gate: string | undefined;
  readonly file: string | undefined;
  readonly agentMemory: boolean;
  readonly clearAgentMemory: boolean;
}

/** One agent instruction file and what the run did to it, as both `init agent` and `init --agents` report it. */
interface AgentSectionChange {
  readonly file: string;
  readonly change: "created" | "added" | "updated" | "unchanged";
  readonly diff: string;
}

/** The lines `init` prints for one change to an agent file, before and after it is made. */
const SECTION_LINES = {
  created: {
    planned: (file: string) => t("Would create {file}", { file }),
    done: (file: string) => t("Created {file}", { file }),
  },
  added: {
    planned: (file: string) => t("Would add the Offing section to {file}", { file }),
    done: (file: string) => t("Added the Offing section to {file}", { file }),
  },
  updated: {
    planned: (file: string) => t("Would update the Offing section in {file}", { file }),
    done: (file: string) => t("Updated the Offing section in {file}", { file }),
  },
};

/** The line `init` prints for one agent-section file, in the tense the run needs. */
function agentSectionReport(change: AgentSectionChange, dryRun: boolean): string {
  if (change.change === "unchanged")
    return `${t("{file} already has the current Offing section; nothing to change.", { file: change.file })}\n`;
  const lines = SECTION_LINES[change.change];
  return dryRun ? `${lines.planned(change.file)}:\n\n${change.diff}\n` : `${lines.done(change.file)}.\n`;
}

/** `init agent`: detect the agent host and write the matching config. */
async function runInitAgent(args: readonly string[], ctx: CommandContext): Promise<number> {
  const agentArgs = args.slice(1);
  const dryRun = agentArgs.includes("--dry-run");
  const fileIndex = agentArgs.indexOf("--file");
  const fileValue = fileIndex === -1 ? undefined : agentArgs[fileIndex + 1];
  if (fileIndex !== -1 && fileValue !== "AGENTS.md" && fileValue !== "CLAUDE.md") {
    return ctx.fail("usage", t("--file must be AGENTS.md or CLAUDE.md."), agentUsage());
  }
  const flags = new Set(["--dry-run", "--file"]);
  const positional = agentArgs.filter(
    (argument, index) =>
      !flags.has(argument) && (fileIndex === -1 || index !== fileIndex + 1) && !argument.startsWith("-"),
  );
  const unknown = agentArgs.filter((argument) => argument.startsWith("-") && !flags.has(argument));
  if (unknown.length > 0 || positional.length > 1) return ctx.fail("usage", agentUsage().trimEnd());
  try {
    const result = await initAgent({
      root: positional[0] ?? ".",
      dryRun,
      ...(fileValue ? { file: fileValue as AgentFileName } : {}),
    });
    for (const entry of result.entries) process.stdout.write(agentSectionReport(entry, dryRun));
    return 0;
  } catch (error) {
    if (error instanceof AgentFileError) return ctx.failError(error);
    throw error;
  }
}

/** The flags that choose what `init` sets up, and the host named by `--hooks-for`. */
function initFlags(args: readonly string[]) {
  const agents = args.includes("--agents");
  const hooks = args.includes("--hooks");
  const personal = args.includes("--personal");
  const hooksForIndex = args.indexOf("--hooks-for");
  const hooksFor = hooksForIndex === -1 ? undefined : args[hooksForIndex + 1];
  const agentMemory = args.includes("--agent-memory");
  const clearAgentMemory = args.includes("--clear-agent-memory");
  return {
    agentMemory,
    clearAgentMemory,
    agents,
    hooks,
    personal,
    hooksFor,
    hooksForIndex,
    list: args.includes("--list"),
    remove: args.includes("--remove"),
    guided: !agents && !hooks && !personal && !hooksFor && !agentMemory && !clearAgentMemory,
  };
}

/** The `--file` and `--fail-on` values and where they sit in `args`. */
function initValueOptions(args: readonly string[]) {
  const fileIndex = args.indexOf("--file");
  const gateIndex = args.indexOf("--fail-on");
  return {
    fileIndex,
    fileValue: fileIndex === -1 ? undefined : args[fileIndex + 1],
    gateIndex,
    gate: gateIndex === -1 ? "high" : args[gateIndex + 1],
  };
}

type InitFlags = ReturnType<typeof initFlags>;
type InitValues = ReturnType<typeof initValueOptions>;

/** "a, b, or c": the hosts `--hooks-for` accepts, read from the discovered host modules. */
function listHosts(ids: readonly string[]): string {
  return ids.length < 2
    ? ids.join("")
    : t("{list}, or {last}", { list: ids.slice(0, -1).join(", "), last: ids.at(-1) ?? "" });
}

/** Flag combinations that cannot mean one thing, in the order `init` refuses them. */
function initCombinationProblem(flags: InitFlags, hostIds: readonly string[], ctx: CommandContext): number | undefined {
  if (flags.hooksForIndex !== -1 && (flags.hooksFor === undefined || !hostIds.includes(flags.hooksFor)))
    return ctx.fail("usage", t("--hooks-for needs a host: {list}.", { list: listHosts(hostIds) }), initUsage());
  if (flags.personal && (flags.agents || flags.hooks || flags.hooksFor))
    return ctx.fail("usage", t("--personal cannot be combined with --agents, --hooks, or --hooks-for."), initUsage());
  return memoryCombinationProblem(flags, ctx) ?? agentHookCombinationProblem(flags, ctx);
}

function memoryCombinationProblem(flags: InitFlags, ctx: CommandContext): number | undefined {
  const other = flags.hooks || flags.personal || flags.hooksFor !== undefined;
  if (flags.agentMemory && (other || flags.clearAgentMemory))
    return ctx.fail("usage", t("--agent-memory can only be combined with --agents."), initUsage());
  if (flags.clearAgentMemory && (other || flags.agents))
    return ctx.fail("usage", t("--clear-agent-memory cannot be combined with another setup option."), initUsage());
  return undefined;
}

function agentHookCombinationProblem(flags: InitFlags, ctx: CommandContext): number | undefined {
  if (flags.list && (!flags.hooks || flags.remove || flags.hooksFor || flags.agents))
    return ctx.fail("usage", t("--list needs --hooks and cannot be combined with another setup option."), initUsage());
  if (flags.remove && (!flags.hooks || flags.agents))
    return ctx.fail("usage", t("--remove needs --hooks and can be scoped with --hooks-for."), initUsage());
  return undefined;
}

/** A `--file` or `--fail-on` used where `init` does not accept it. */
function initValueProblem(flags: InitFlags, values: InitValues, ctx: CommandContext): number | undefined {
  if (
    values.fileIndex !== -1 &&
    ((!flags.agents && !flags.guided) || (values.fileValue !== "AGENTS.md" && values.fileValue !== "CLAUDE.md"))
  ) {
    return ctx.fail(
      "usage",
      t("--file must be AGENTS.md or CLAUDE.md, and needs --agents or the guided init."),
      initUsage(),
    );
  }
  if (
    values.gateIndex !== -1 &&
    ((!((flags.hooks && !flags.list && !flags.remove) || flags.personal) && !flags.guided) ||
      !severityValues.includes(values.gate as Severity))
  ) {
    return ctx.fail(
      "usage",
      t("--fail-on needs the guided init, --hooks or --personal, and a severity ({list}).", {
        list: severityValues.join(", "),
      }),
      initUsage(),
    );
  }
  return undefined;
}

/** The path operand and the unknown flags, skipping the values `init`'s options take. */
function initWords(args: readonly string[], flags: InitFlags, values: InitValues) {
  const known = new Set([
    "--agents",
    "--hooks",
    "--personal",
    "--hooks-for",
    "--list",
    "--remove",
    "--yes",
    "-y",
    "--dry-run",
    "--file",
    "--fail-on",
    "--agent-memory",
    "--clear-agent-memory",
  ]);
  const positional = args.filter(
    (argument, index) =>
      !known.has(argument) &&
      (values.fileIndex === -1 || index !== values.fileIndex + 1) &&
      (values.gateIndex === -1 || index !== values.gateIndex + 1) &&
      (flags.hooksForIndex === -1 || index !== flags.hooksForIndex + 1) &&
      !argument.startsWith("-"),
  );
  const unknown = args.filter((argument) => argument.startsWith("-") && !known.has(argument));
  return { positional, unknown };
}

/** Operands and flags as `init` accepts them, or the exit code of the first refusal it hits. */
function parseInitOptions(args: string[], hostIds: readonly string[], ctx: CommandContext): InitOptions | number {
  const flags = initFlags(args);
  const values = initValueOptions(args);
  const combination = initCombinationProblem(flags, hostIds, ctx);
  if (combination !== undefined) return combination;
  const value = initValueProblem(flags, values, ctx);
  if (value !== undefined) return value;
  const { positional, unknown } = initWords(args, flags, values);
  if (unknown.length > 0 || positional.length > 1 || (flags.personal && positional.length > 0))
    return ctx.fail("usage", initUsage().trimEnd());
  return {
    agents: flags.agents,
    hooks: flags.hooks,
    personal: flags.personal,
    hooksFor: flags.hooksFor,
    guided: flags.guided,
    list: flags.list,
    remove: flags.remove,
    dryRun: args.includes("--dry-run"),
    yes: args.includes("--yes") || args.includes("-y"),
    root: positional[0] ?? ".",
    gate: values.gate,
    file: values.fileValue,
    agentMemory: flags.agentMemory,
    clearAgentMemory: flags.clearAgentMemory,
  };
}

const bypassNote = (): string => t("Bypass it once with `git push --no-verify` or `OFFING_SKIP=1 git push`.");

/** `init --personal`: the global config and pre-push hook for every repository. */
async function runPersonalInit(options: InitOptions): Promise<number> {
  const result = await initPersonal({
    gate: options.gate as Severity,
    dryRun: options.dryRun,
    confirm: options.yes ? async () => true : confirmOnTerminal,
  });
  if (result.change === "unchanged")
    process.stdout.write(
      `${t("The global Offing config and pre-push hook are already current; nothing to change.")}\n`,
    );
  else if (result.change === "declined") process.stdout.write(`${t("Nothing was changed.")}\n`);
  else if (options.dryRun)
    process.stdout.write(
      `${t("Would write the global config and pre-push hook in {directory}", { directory: result.hooksDirectory })}:\n\n${result.diff}\n`,
    );
  else
    process.stdout.write(
      `${t(
        "Wrote {file} and the pre-push hook in {directory}; every repository now blocks a push at {severity} or above.",
        {
          file: result.configFile,
          directory: result.hooksDirectory,
          severity: options.gate ?? "",
        },
      )}\n${bypassNote()}\n`,
    );
  return 0;
}

const managedHookLine = (manager: string, file: string): string =>
  t("{manager} manages the Git hooks here, so Offing did not write one. Add this to {file}", { manager, file });

/** What `init --hooks` did to the pre-push hook, plus the bypass note for a hook it wrote. */
function printHooksResult(result: InitHooksResult, dryRun: boolean, gate: string | undefined): void {
  if (result.change === "managed") {
    process.stdout.write(`${managedHookLine(result.manager ?? "", result.file)}:\n\n${result.snippet}\n`);
  } else if (result.change === "unchanged")
    process.stdout.write(
      `${t("{file} already has the current Offing hook; nothing to change.", { file: result.file })}\n`,
    );
  else {
    const file = result.file;
    const planned =
      result.change === "created" ? t("Would create {file}", { file }) : t("Would update {file}", { file });
    const done =
      result.change === "created"
        ? t("Created {file}; it blocks a push at {severity} or above.", { file, severity: gate ?? "" })
        : t("Updated {file}; it blocks a push at {severity} or above.", { file, severity: gate ?? "" });
    process.stdout.write(dryRun ? `${planned}:\n\n${result.diff}\n` : `${done}\n`);
  }
  if (result.change !== "managed") process.stdout.write(`${bypassNote()}\n`);
}

/**
 * `init --agents`: the Offing section, plus the memory suggestions. Those are only previewed by `--dry-run`
 * and only written with `--agent-memory`, so plain `init --agents` behaves as it always has.
 */
async function runAgentsInit(options: InitOptions): Promise<void> {
  const target = {
    root: options.root,
    dryRun: options.dryRun,
    ...(options.file ? { file: options.file as AgentFileName } : {}),
  };
  process.stdout.write(agentSectionReport(await initAgents(target), options.dryRun));
  if (!options.dryRun && !options.agentMemory) return;
  if (options.agentMemory) process.stdout.write(await enableAgentMemory(options.root, options.dryRun));
  const memory = await memoryInstructions(target);
  if (!memory) return;
  if (memory.malformed > 0)
    process.stdout.write(`${t("Skipped {count} unreadable agent memory record(s).", { count: memory.malformed })}\n`);
  if (memory.change === "unchanged")
    process.stdout.write(`${t("{file}: no new agent memory suggestion.", { file: memory.file })}\n`);
  else if (options.dryRun)
    process.stdout.write(`${t("Agent memory would change {file}", { file: memory.file })}:\n\n${memory.diff}\n`);
  else process.stdout.write(`${t("Updated the agent memory block in {file}.", { file: memory.file })}\n`);
}

/** Runs whichever setup the parsed options ask for and prints what it changed. */
async function applyInit(options: InitOptions, ctx: CommandContext): Promise<number> {
  try {
    if (options.list || options.remove) return await applyAgentHooks(options, ctx);
    if (options.guided)
      return await guidedInit(ctx, {
        root: options.root,
        gate: options.gate as Severity,
        dryRun: options.dryRun,
        ...(options.file !== undefined ? { file: options.file as AgentFileName } : {}),
        yes: options.yes,
      });
    if (options.personal) return await runPersonalInit(options);
    if (options.clearAgentMemory) process.stdout.write(await clearAgentMemory(options.root, options.dryRun));
    if (options.agents) await runAgentsInit(options);
    else if (options.agentMemory) process.stdout.write(await enableAgentMemory(options.root, options.dryRun));
    if (options.hooks)
      printHooksResult(
        await initHooks({
          root: options.root,
          gate: options.gate as Severity,
          dryRun: options.dryRun,
        }),
        options.dryRun,
        options.gate,
      );
    return options.hooksFor ? await applyAgentHooks(options, ctx) : 0;
  } catch (error) {
    if (error instanceof AgentFileError) return ctx.failError(error);
    throw error;
  }
}

async function runInit(args: string[], ctx: CommandContext): Promise<number> {
  if (args.some((arg) => arg === "--ci" || arg.startsWith("--ci="))) {
    const { runCiInstallation } = await import("./internal/adoption.js");
    return runCiInstallation(args, ctx);
  }
  if (args[0] === "agent") return runInitAgent(args, ctx);
  const hostIds = args.includes("--hooks-for") ? (await builtInHostHooks()).map((hook) => hook.adapter.id) : [];
  const options = parseInitOptions(args, hostIds, ctx);
  if (typeof options === "number") return options;
  return applyInit(options, ctx);
}

async function applyAgentHooks(options: InitOptions, ctx: CommandContext): Promise<number> {
  const hosts = await builtInHostHooks();
  if (options.remove) {
    let changed = false;
    for (const host of hosts) {
      if (options.hooksFor && host.adapter.id !== options.hooksFor) continue;
      const report = await host.setup({ root: options.root, dryRun: options.dryRun, remove: true });
      if (report === "") continue;
      changed = true;
      process.stdout.write(`${host.adapter.id}: ${report}`);
    }
    if (!changed) process.stdout.write(`${t("No managed Offing agent hooks found.")}\n`);
    return 0;
  }

  const detected = await detectedHookHosts(hosts, options.root);
  if (options.list) {
    for (const host of hosts) {
      const availability = detected.includes(host) ? t("detected") : t("not detected");
      process.stdout.write(`${host.adapter.id} (${host.stability}, ${availability})\n`);
    }
    return 0;
  }
  const host = detected.find((candidate) => candidate.adapter.id === options.hooksFor);
  if (!host)
    return ctx.fail(
      "usage",
      t("Agent host {host} was not detected. Run offing init --hooks --list.", { host: options.hooksFor ?? "" }),
    );
  const report = await host.setup({ root: options.root, dryRun: options.dryRun });
  process.stdout.write(`${host.adapter.id}: ${report}`);
  return 0;
}

/**
 * `init` with no flags: detects the CI provider and agent hosts, and applies what it finds (the GitHub Actions
 * workflow or the matching platform template, the pre-push hook, the Offing agent section) after one confirmation.
 */
async function guidedInit(
  ctx: CommandContext,
  options: {
    root: string;
    gate: Severity;
    dryRun?: boolean;
    file?: AgentFileName;
    yes?: boolean;
  },
): Promise<number> {
  if (!options.yes && !options.dryRun && !process.stdin.isTTY) {
    return ctx.fail(
      "usage",
      t("Confirmation needed: pass --yes to write these changes, or --dry-run to only print them."),
    );
  }
  const plan = await planInitSetup({
    root: options.root,
    gate: options.gate,
    ...(options.file ? { file: options.file } : {}),
  });
  process.stdout.write(
    `${t("Detected: {list}", {
      list: `${plan.detectedCi.length > 0 ? listAnd(plan.detectedCi) : t("no CI")}; ${plan.detectedAgents.length > 0 ? plan.detectedAgents.join(", ") : t("no agent hosts")}`,
    })}\n`,
  );
  if (plan.site) process.stdout.write(siteSuggestion(plan.site));
  if (options.dryRun) {
    printGuidedSteps(plan.steps, options.dryRun === true, options.gate);
    process.stdout.write(`${t("Dry run: nothing was written.")}\n`);
    return 0;
  }
  if (!hasWritables(plan)) {
    printGuidedSteps(plan.steps, false, options.gate);
    return 0;
  }
  if (!options.yes && !(await confirmOnTerminal(planSummary(plan), true))) {
    process.stdout.write(`${t("Nothing was changed.")}\n`);
    return 0;
  }
  const result = await applyInitSetup({ plan, gate: options.gate });
  printGuidedSteps(result.steps, false, options.gate);
  return 0;
}

function unchangedStepLine({ kind, file }: InitStep): string {
  if (kind === "agents") return t("{file} already has the current Offing section; nothing to change.", { file });
  if (kind === "ci") return t("{file} already has the current Offing workflow; nothing to change.", { file });
  return t("{file} already has the current Offing hook; nothing to change.", { file });
}

/** The sentence for one step, ending with what the written file does. */
function stepLine(line: string, kind: InitStep["kind"], severity: Severity): string {
  if (kind === "ci") return t("{line}; it scans pull requests and pushes to main.", { line });
  if (kind === "hooks") return t("{line}; it blocks a push at {severity} or above.", { line, severity });
  return `${line}.`;
}

function printGuidedSteps(steps: InitStep[], dryRun: boolean, gate: Severity): void {
  for (const step of steps) {
    if (step.change === "advice") {
      process.stdout.write(`${t("Add this Offing template to {file}", { file: step.file })}:\n\n${step.snippet}\n`);
      continue;
    }
    if (step.change === "managed") {
      process.stdout.write(`${managedHookLine(step.manager ?? "", step.file)}:\n\n${step.snippet}\n`);
      continue;
    }
    if (step.change === "unchanged") {
      process.stdout.write(`${unchangedStepLine(step)}\n`);
      continue;
    }
    const lines = SECTION_LINES[step.change];
    const line = dryRun ? lines.planned(step.file) : lines.done(step.file);
    process.stdout.write(`${stepLine(line, step.kind, gate)}\n`);
    if (dryRun && step.diff) process.stdout.write(`\n${step.diff}\n`);
    if (step.kind === "hooks") process.stdout.write(`${bypassNote()}\n`);
  }
}
