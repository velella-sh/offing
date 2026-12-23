import { describeRescue, rescueCheckout, rescueOrganization } from "./actions-rescue.js";
import type { OrganizationRescue, RescueAccess } from "./actions-rescue.js";

export interface RescueReporting {
  setOutput(name: string, value: string): Promise<void>;
  writeSummary(body: string): Promise<void>;
}

async function rescueRun(env: NodeJS.ProcessEnv): Promise<OrganizationRescue> {
  const event = env.GITHUB_EVENT_NAME;
  if (event !== "schedule" && event !== "workflow_dispatch") {
    throw new Error("actions-rescue runs on schedule and workflow_dispatch events only.");
  }
  const token = env["INPUT_GITHUB-TOKEN"];
  if (!token) throw new Error("actions-rescue needs a github-token that can write workflows.");
  const access: RescueAccess = {
    token,
    apiUrl: env.GITHUB_API_URL ?? "https://api.github.com",
    origin: env.GITHUB_SERVER_URL ?? "https://github.com",
    attribution: env.INPUT_ATTRIBUTION !== "false",
  };
  const organization = env["INPUT_ACTIONS-RESCUE-ORGANIZATION"];
  if (organization) return rescueOrganization(organization, access);
  const repository = env.GITHUB_REPOSITORY;
  const workspace = env.GITHUB_WORKSPACE;
  if (!repository || !workspace) throw new Error("actions-rescue needs a checked out repository.");
  return { results: [await rescueCheckout(workspace, repository, access)], failures: [] };
}

/** The Action's `actions-rescue` entry point: it publishes the rescue pull requests instead of running a scan. */
export async function runActionRescue(env: NodeJS.ProcessEnv, reporting: RescueReporting): Promise<boolean> {
  if (env["INPUT_ACTIONS-RESCUE"] !== "true") return false;
  const { results, failures } = await rescueRun(env);
  const lines = [
    ...results.map(describeRescue),
    ...failures.map(({ repository, reason }) => `${repository}: failed: ${reason}`),
  ];
  const report = lines.join("\n") || "No repository was selected.";
  console.log(report);
  await reporting.writeSummary(`\n### Offing workflow rescue\n\n\`\`\`text\n${report.replaceAll("```", "")}\n\`\`\`\n`);
  await reporting.setOutput("rescue-pr-urls", JSON.stringify(results.flatMap(({ url }) => (url ? [url] : []))));
  if (failures.length > 0) process.exitCode = 1;
  return true;
}
