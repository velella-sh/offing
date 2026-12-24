// The `/offing upgrade <name> <version>` comment command. The comment is untrusted: only two validated words reach
// the planner, and only for a commenter GitHub says can write to the repository.
import { resolve } from "node:path";

import { BOT_EMAIL, githubRequest } from "./action-fix-pr.js";
import { record } from "./agent-drivers/result.js";
import { planUpgrade, type UpgradePlan } from "./upgrade/direct.js";
import { publishUpgrade } from "./upgrade/publish.js";

export interface UpgradeCommentOptions {
  root: string;
  repository: string;
  token: string;
  apiUrl: string;
  login: string;
  name: string;
  version: string;
}

/** `write` covers the maintain role; the legacy field GitHub returns never says more for triage or read. */
export async function canWrite(options: UpgradeCommentOptions): Promise<boolean> {
  if (!/^[a-z0-9-]+(?:\[bot\])?$/i.test(options.login)) return false;
  const reply = await githubRequest(
    options,
    "GET",
    `/repos/${options.repository}/collaborators/${encodeURIComponent(options.login)}/permission`,
  ).catch(() => undefined);
  const permission = record(reply)?.permission;
  return permission === "admin" || permission === "write";
}

function notes(plan: UpgradePlan): string[] {
  return [...plan.warnings.map((warning) => `Warning: ${warning}`), ...plan.refusals].map(
    (note) => `- \`${note.replace(/[`\r\n\t]+/g, " ")}\``,
  );
}

/** Plans and publishes the upgrade, and returns the reply to post. */
export async function upgradeReply(options: UpgradeCommentOptions): Promise<string> {
  const { name, version } = options;
  const target = `\`${name}\` to \`${version}\``;
  try {
    const plan = await planUpgrade(resolve(options.root), name, version);
    if (plan.changes.length === 0) return [`Nothing to change to upgrade ${target}.`, "", ...notes(plan)].join("\n");
    const done = await publishUpgrade(plan, {
      ...options,
      root: resolve(options.root),
      identity: { name: "github-actions[bot]", email: BOT_EMAIL },
    });
    if (done.status === "protected") return `\`${done.branch}\` has commits Offing did not make, so it was left alone.`;
    if (done.status === "deferred") return `No pull request was opened to upgrade ${target}: ${done.reason}`;
    return [`Pull request ${done.status} to upgrade ${target}: ${done.url ?? done.branch}`, "", ...notes(plan)].join(
      "\n",
    );
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    console.log(`::warning title=Offing upgrade failed::${message.replace(/[\r\n]+/g, " ")}`);
    return `Could not upgrade ${target}: \`${message.replace(/[`\r\n\t]+/g, " ").slice(0, 500)}\``;
  }
}
