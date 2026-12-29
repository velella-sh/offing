import type { AdoptionDecision, ProposalEvidence } from "./contracts.js";
import type { InstallationState } from "../ci-adoption/discover.js";
import { readAdoptionFile } from "../ci-adoption/files.js";
import type { ScanResult } from "../domain.js";

const contributorPaths = ["CONTRIBUTING.md", ".github/CONTRIBUTING.md", "docs/CONTRIBUTING.md"];
const prohibited =
  /(?:do not|must not|no|prohibit\w*)[^.\n]{0,80}(?:automated|bot[- ](?:opened|generated)|ai[- ]generated)[^.\n]{0,80}(?:contributions?|pull requests?|changes?|patches?)/iu;

export async function contributionRestricted(root: string): Promise<boolean> {
  const policies = await Promise.all(contributorPaths.map((path) => readAdoptionFile(root, path)));
  return policies.some((text) => text !== null && prohibited.test(text));
}

export function ineligible(
  state: InstallationState,
  restricted: boolean,
  duplicate: boolean,
): Exclude<AdoptionDecision, { status: "ready" }> | undefined {
  if (restricted) return { status: "refused", reason: "Contribution guidelines restrict automated proposals." };
  if (duplicate) return { status: "refused", reason: "An equivalent pull request is already known." };
  if (state === "direct" || state === "shared") return { status: "refused", reason: "Offing is already installed." };
  if (state === "unknown") return { status: "review", reason: "Reusable workflow coverage could not be established." };
  return undefined;
}

export function selectEvidence(scan: ScanResult): ProposalEvidence | undefined {
  for (const { ruleId, severity, location, sources } of scan.findings) {
    const source = sources.find(({ url }) => url?.startsWith("https://"));
    if (source?.url && location.line !== undefined && location.line > 0) {
      return { rule: ruleId, severity, path: location.path, line: location.line, source: source.url };
    }
  }
  return undefined;
}
