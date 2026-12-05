import { createHash } from "node:crypto";
import { readFile, readdir } from "node:fs/promises";

import type { rescoreRecordedOutputs } from "../benchmarks/agent-harness/score.js";

const schemaDir = new URL("../schemas/", import.meta.url);
const schemaSuffix = ".v1.schema.json";
const publishedPrefix = "https://velella.sh/offing/schemas/";

async function publicSchemas() {
  const files = (await readdir(schemaDir)).filter((file) => file.endsWith(schemaSuffix)).sort();
  const schemas = await Promise.all(
    files.map(async (file) => ({
      file,
      schema: JSON.parse(await readFile(new URL(file, schemaDir), "utf8")),
    })),
  );
  return Object.fromEntries(
    schemas
      .filter(({ file, schema }) => schema.$id === publishedPrefix + file)
      .map(({ file, schema }) => [file.slice(0, -schemaSuffix.length), schema]),
  );
}

type Leaderboard = Awaited<ReturnType<typeof rescoreRecordedOutputs>>;
type Cohort = Leaderboard["arms"][number];

const leaderboardName = "agent-leaderboard";
const leaderboardSource = `_data/${leaderboardName}.json`;
const recordedEvidence = "https://github.com/velella-sh/offing/tree/main/benchmarks/agent-staleness/outputs/recorded";
const percentage = new Intl.NumberFormat("en", { style: "percent", maximumFractionDigits: 2 });

async function measuredLeaderboard(): Promise<Leaderboard | undefined> {
  const bytes = await readFile(new URL(leaderboardSource, import.meta.url), "utf8").catch((error: NodeJS.ErrnoException) => {
    if (error.code !== "ENOENT") throw error;
    return undefined;
  });
  if (bytes === undefined) return undefined;
  const data: Leaderboard = JSON.parse(bytes);
  const pin = data.pin;
  if (
    data.schemaVersion !== "offing.agent-replay-results.v1" ||
    !/^\d{4}-\d{2}-\d{2}$/.test(pin?.asOf) ||
    !/^[0-9a-f]{40}$/.test(pin?.offingCommit) ||
    !/^\d+\.\d+\.\d+[0-9A-Za-z.+-]*$/.test(pin?.ebbVersion) ||
    !/^sha256:[0-9a-f]{64}$/.test(pin?.ebbDigest) ||
    !Array.isArray(data.attempts) ||
    !Array.isArray(data.arms) ||
    data.attempts.some(({ meta }) => meta.source !== "recorded") ||
    data.arms.some(({ source }) => source !== "recorded")
  ) {
    throw new Error("The agent leaderboard requires measured output from npm run leaderboard.");
  }
  return data.attempts.length > 0 && data.arms.length > 0 ? data : undefined;
}

function leaderboardRow({ identity, arm, fixture, attempts, completedOutputs, outputsWithFinding, interval95 }: Cohort) {
  const id = createHash("sha256").update(JSON.stringify([identity, arm, fixture])).digest("hex").slice(0, 16);
  const { agent, agentVersion, model, settings } = identity;
  const options = Object.entries(settings).map(([name, value]) => `${name}=${value}`);
  const agentLabel = `${agent} ${agentVersion} / ${model}`;
  const setup = [arm, fixture ?? "empty project", ...options].join(" / ");
  const { estimate, low, high } = interval95;
  return {
    id,
    fields: {
      agent: agentLabel,
      setup,
      attempts,
      completed: completedOutputs,
      stale: outputsWithFinding,
      rate: estimate,
      ratePercent: estimate === null ? null : Number((estimate * 100).toFixed(1)),
      interval: low === null || high === null ? "No estimate" : `${percentage.format(low)} to ${percentage.format(high)}`,
      label: `${agentLabel} (${setup}, ${outputsWithFinding}/${completedOutputs} scored)`,
      href: `#result-${id}`,
    },
    position: { file: leaderboardSource, startLine: 1, startColumn: 1, endLine: 1, endColumn: 1 },
    fieldPositions: {},
  };
}

let measured: ReturnType<typeof measuredLeaderboard> | undefined;
const leaderboard = {
  name: "offing-agent-leaderboard",
  inputs: [leaderboardSource],
  async markdown({ path, markdown }: { path: string; markdown: string }) {
    if (path !== "leaderboard/index.md") return markdown;
    const data = await (measured ??= measuredLeaderboard());
    if (data === undefined) return markdown.replace(/^::.*from="agent-leaderboard".*$/gm, "");
    const { asOf, offingCommit, ebbVersion, ebbDigest } = data.pin;
    return markdown.replace(
      /^\*\*No measured results yet\.\*\*.*$/m,
      `The scoring date is \`${asOf}\`. The run pins Offing \`${offingCommit}\` and Ebb \`${ebbVersion}\` (\`${ebbDigest}\`). [Recorded run inputs](${recordedEvidence})`,
    );
  },
  async model<T extends { readonly collections: Readonly<Record<string, unknown>> }>(site: T) {
    const data = await (measured ??= measuredLeaderboard());
    if (data === undefined) return site;
    const collection = { name: leaderboardName, source: leaderboardSource, records: data.arms.map(leaderboardRow) };
    return { ...site, collections: { ...site.collections, [leaderboardName]: collection } };
  },
};

export default {
  plugins: [
    leaderboard,
    {
      name: "offing-public-schemas",
      // The package schemas live outside docs/. Mizzen rebuilds so it always reads their current contents.
      async model(site: { readonly data: Record<string, unknown> }) {
        return { ...site, data: { ...site.data, publicSchemas: await publicSchemas() } };
      },
    },
  ],
};
