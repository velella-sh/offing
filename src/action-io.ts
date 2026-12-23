import { appendFile } from "node:fs/promises";
import process from "node:process";

/** Writes one step output of the running workflow; a no-op outside GitHub Actions. */
export async function setOutput(name: string, value: string): Promise<void> {
  const output = process.env.GITHUB_OUTPUT;
  if (output) await appendFile(output, `${name}=${value}\n`, "utf8");
}

export async function writeSummary(body: string): Promise<void> {
  const summary = process.env.GITHUB_STEP_SUMMARY;
  if (summary) await appendFile(summary, body, "utf8");
}
