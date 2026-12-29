import { readRunnerText } from "../../test-runners/files.js";
import process from "node:process";
import { resolve } from "node:path";
import { parseArgs } from "node:util";
import { renderDiff } from "../../agent-instructions.js";
import { writeProposal } from "../../adoption-kit/artifacts.js";
import { buildAdoptionProposal } from "../../adoption-kit/index.js";
import { snapshotHead, withLocalSnapshot, withRemoteSnapshot } from "../../adoption-kit/snapshot.js";
import { installationChoice } from "../../ci-adoption/contracts.js";
import { planInstallation } from "../../ci-adoption/index.js";
import { writeWorkflowEdit } from "../../ci-adoption/files.js";
import { githubFleetHost, validRepositoryPath } from "../../fleet/remote.js";
import type { CommandContext } from "../types.js";

export async function runCiInstallation(args: string[], ctx: CommandContext): Promise<number> {
  try {
    const { values, positionals } = parseArgs({
      args,
      allowPositionals: true,
      options: { ci: { type: "string" }, "dry-run": { type: "boolean" }, yes: { type: "boolean", short: "y" } },
    });
    const mode = installationChoice(values.ci);
    if (!mode || positionals.length > 1 || (!values["dry-run"] && !values.yes)) {
      return ctx.fail("usage", "Use offing init --ci <observe|protect|enforce|remove> [path] with --dry-run or --yes.");
    }
    const root = resolve(positionals[0] ?? ".");
    const plan = await planInstallation(root, mode);
    if (plan.status !== "ready") {
      process.stdout.write(`${plan.reason}\n`);
      return plan.status === "unchanged" ? 0 : 1;
    }
    const { path, before, after } = plan.edit;
    if (values["dry-run"]) process.stdout.write(`${renderDiff(path, before ?? "", after ?? "")}\n`);
    else {
      await writeWorkflowEdit(root, plan.edit);
      process.stdout.write(`Updated ${path}.\n`);
    }
    return 0;
  } catch (error) {
    return ctx.fail("usage", error instanceof Error ? error.message : "Could not plan CI installation.");
  }
}

async function remoteProposal(name: string) {
  const host = githubFleetHost();
  const repo = await host.readRepository?.(name);
  if (!repo?.defaultBranch || repo.archived || repo.disabled) throw new Error("Public repository cannot be proposed.");
  const base = await host.readDefaultBranchHead(repo);
  const proposal = await withRemoteSnapshot(host, repo, base, (root) => buildAdoptionProposal(root, base));
  if ((await host.readDefaultBranchHead(repo)) !== base)
    throw new Error("Repository base moved during proposal generation.");
  return proposal;
}

async function localProposal(root: string) {
  const base = snapshotHead(root);
  const proposal = await withLocalSnapshot(root, base, (directory) => buildAdoptionProposal(directory, base));
  if (snapshotHead(root) !== base) throw new Error("Repository base moved during proposal generation.");
  return proposal;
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
        "Use offing setup <path|owner/repo> --proposal --output <new-directory> [--public-snapshot].",
      );
    }
    if (values["public-snapshot"] && (!validRepositoryPath(target) || target.split("/").length !== 2)) {
      return ctx.fail("usage", "--public-snapshot requires a GitHub owner/repository.");
    }
    const proposal = values["public-snapshot"] ? await remoteProposal(target) : await localProposal(resolve(target));
    const replay = values["replay-evidence"]
      ? await readRunnerText(values["replay-evidence"], 16 * 1024 * 1024)
      : undefined;
    if (values["replay-evidence"] && replay === undefined)
      throw new Error("Replay evidence must be a readable JSON report.");
    const evidence: unknown = replay === undefined ? undefined : JSON.parse(replay);
    await writeProposal(resolve(values.output), proposal, evidence);
    process.stdout.write(`${proposal.decision.status}: ${values.output}\n`);
    return proposal.decision.status === "error" ? 1 : 0;
  } catch (error) {
    return ctx.fail("usage", error instanceof Error ? error.message : "Could not generate proposal.");
  }
}
