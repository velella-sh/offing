import { findMarkedIssue, githubRequest, type TrackingIssueTarget } from "../action-tracking-issue.js";

interface Issue {
  number: number;
  state: "open" | "closed";
  body?: string | null;
  pull_request?: unknown;
  user?: { login?: string } | null;
}

function isIssue(value: unknown): value is Issue {
  return typeof value === "object" && value !== null && "number" in value && typeof value.number === "number";
}

const stopSchedule =
  "To stop the schedule, comment out `schedule:` in `.github/workflows/offing-autopilot.yml` or run " +
  "`gh workflow disable offing-autopilot.yml`.";

/** One bot-owned issue per wave: opened or updated while the wave is not green, closed once it is. */
export async function recordAutopilotOutcome(
  target: TrackingIssueTarget,
  wave: number | string,
  stopped: string | undefined,
): Promise<number | undefined> {
  const marker = `<!-- offing-autopilot-tracking:${wave} -->`;
  const issues = `/repos/${target.repository}/issues`;
  const { issue, exhausted } = await findMarkedIssue<Issue>(
    async (page) => {
      const list = await githubRequest(
        target,
        "GET",
        `${issues}?state=all&sort=updated&direction=desc&per_page=100&page=${page}`,
      );
      return Array.isArray(list) ? list.filter(isIssue) : [];
    },
    marker,
    (candidate) => candidate.user?.login === "github-actions[bot]",
  );
  if (stopped === undefined) {
    if (issue?.state !== "open") return undefined;
    await githubRequest(target, "PATCH", `${issues}/${issue.number}`, { state: "closed" });
    return issue.number;
  }
  if (!issue && exhausted) throw new Error("The tracking issue search limit was reached.");
  const body = `${marker}\n${stopped}\n\n${stopSchedule}\n`;
  const saved = await githubRequest(
    target,
    issue ? "PATCH" : "POST",
    issue ? `${issues}/${issue.number}` : issues,
    issue ? { body, state: "open" } : { title: `Offing Autopilot: wave ${wave} did not turn green`, body },
  );
  return isIssue(saved) ? saved.number : issue?.number;
}
