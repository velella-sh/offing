import { OffingError } from "../../offing-error.js";
import { readRunnerText } from "../../test-runners/files.js";
import process from "node:process";
import { resolve } from "node:path";
import { parseArgs } from "node:util";
import { renderDiff } from "../../agent-instructions.js";
import { writeProposal } from "../../adoption-kit/artifacts.js";
import { proposeLocal, proposeRemote } from "../../adoption-kit/index.js";
import { installationChoice } from "../../ci-adoption/contracts.js";
import { planInstallation } from "../../ci-adoption/index.js";
import { jobTarget } from "../../ci-adoption/step.js";
import { writeWorkflowEdit } from "../../ci-adoption/files.js";
import { githubFleetHost, validRepositoryPath } from "../../fleet/remote.js";
import type { CommandContext } from "../types.js";

function ciArguments(args: string[]) {
  const { values, positionals } = parseArgs({
    args,
    allowPositionals: true,
    options: {
      ci: { type: "string" },
      job: { type: "string" },
      "merge-queue": { type: "boolean" },
      "dry-run": { type: "boolean" },
      yes: { type: "boolean", short: "y" },
    },
  });
  const mode = installationChoice(values.ci);
  if (!mode || positionals.length > 1 || (!values["dry-run"] && !values.yes)) {
    throw new Error("Use offing init --ci <observe|protect|enforce|remove> [path] with --dry-run or --yes.");
  }
  const job = values.job === undefined ? undefined : jobTarget(values.job);
  if (values.job !== undefined && !job) throw new Error("--job must be .github/workflows/<file>#<job-id>.");
  return {
    mode,
    root: positionals[0] ?? ".",
    dryRun: values["dry-run"] === true,
    options: { ...(job ? { job } : {}), ...(values["merge-queue"] ? { mergeQueue: true } : {}) },
  };
}

export async function runCiInstallation(args: string[], ctx: CommandContext): Promise<number> {
  try {
    const { mode, dryRun, options, ...target } = ciArguments(args);
    const root = resolve(target.root);
    const plan = await planInstallation(root, mode, options);
    if (plan.status !== "ready") {
      process.stdout.write(`${plan.reason}\n`);
      return plan.status === "unchanged" ? 0 : 1;
    }
    const { path, before, after } = plan.edit;
    if (dryRun) process.stdout.write(`${renderDiff(path, before ?? "", after ?? "")}\n`);
    else {
      await writeWorkflowEdit(root, plan.edit);
      process.stdout.write(`Updated ${path}.\n`);
    }
    return 0;
  } catch (error) {
    return ctx.fail("usage", error instanceof Error ? error.message : "Could not plan CI installation.");
  }
}

async function readEvidence(path: string | undefined): Promise<unknown> {
  if (!path) return undefined;
  const text = await readRunnerText(path, 16 * 1024 * 1024);
  if (text === undefined) throw new Error("Replay evidence must be a readable JSON report.");
  return JSON.parse(text) as unknown;
}

export async function runSetupProposal(args: string[], ctx: CommandContext): Promise<number> {
  try {
    const { values, positionals } = parseArgs({
      args,
      allowPositionals: true,
      options: {
        proposal: { type: "boolean" },
        output: { type: "string" },
        "public-snapshot": { type: "boolean" },
        "replay-evidence": { type: "string" },
      },
    });
    const [target = "."] = positionals;
    if (!values.proposal || !values.output || positionals.length > 1) {
      return ctx.fail(
        "usage",
        "Use offing setup <path|owner/repo> --proposal --output <directory> [--public-snapshot] [--replay-evidence <file>].",
      );
    }
    if (values["public-snapshot"] && (!validRepositoryPath(target) || target.split("/").length !== 2)) {
      return ctx.fail("usage", "--public-snapshot requires a GitHub owner/repository.");
    }
    const proposal = values["public-snapshot"]
      ? await proposeRemote(githubFleetHost(), target)
      : await proposeLocal(resolve(target));
    const evidence = await readEvidence(values["replay-evidence"]);
    await writeProposal(resolve(values.output), proposal, evidence);
    process.stdout.write(`${proposal.decision.status}: ${values.output}\n`);
    return proposal.decision.status === "error" ? 1 : 0;
  } catch (error) {
    const kind = error instanceof OffingError ? error.kind : "usage";
    return ctx.fail(kind, error instanceof Error ? error.message : "Could not generate proposal.");
  }
}
