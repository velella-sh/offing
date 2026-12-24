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

const repository = "https://github.com/velella-sh/offing";
const ciRunPattern = /^https:\/\/github\.com\/velella-sh\/offing\/actions\/runs\/(\d+)$/;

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
    data.arms.some(({ source, ciRuns }) => source !== "recorded" || !ciRuns?.every((url) => ciRunPattern.test(url)))
  ) {
    throw new Error("The agent leaderboard requires measured output from npm run leaderboard.");
  }
  return data.attempts.length > 0 && data.arms.length > 0 ? data : undefined;
}

function leaderboardRow(cohort: Cohort, offingCommit: string) {
  const { identity, arm, fixture, attempts, completedOutputs, outputsWithFinding, interval95 } = cohort;
  const ciRun = cohort.ciRuns?.[0] ?? "";
  const commit = `${repository}/commit/${offingCommit}`;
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
      ciRun,
      commit,
    },
    position: { file: leaderboardSource, startLine: 1, startColumn: 1, endLine: 1, endColumn: 1 },
    fieldPositions: {},
  };
}

function escapeHtml(text: string): string {
  return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

function leaderboardRowPage(
  row: ReturnType<typeof leaderboardRow>,
  indexPage: { readonly url: string; readonly source: unknown },
  pin: Leaderboard["pin"],
) {
  const { id, fields } = row;
  const baseUrl = indexPage.url;
  const title = `${fields.agent} (${fields.setup})`;
  const rate = fields.ratePercent === null ? "No scored outputs" : `${fields.ratePercent}% staleness`;
  const description = `${rate} (${fields.stale}/${fields.completed} scored outputs, 95% CI ${fields.interval}).`;
  const anchor = `#result-${id}`;
  const backUrl = `${baseUrl}${anchor}`;
  const markdown = [
    `# ${title}`,
    "",
    description,
    "",
    `- Attempts: ${fields.attempts}`,
    `- Scored outputs: ${fields.completed}`,
    `- With findings: ${fields.stale}`,
    `- 95% Wilson interval: ${fields.interval}`,
    `- [CI run](${fields.ciRun}) and [commit](${fields.commit})`,
    `- Scoring date: \`${pin.asOf}\` (Offing \`${pin.offingCommit}\`, Ebb \`${pin.ebbVersion}\`)`,
    "",
    `[View row on the leaderboard](${backUrl})`,
  ].join("\n");
  const html = [
    `<h1>${escapeHtml(title)}</h1>`,
    `<p>${escapeHtml(description)}</p>`,
    `<ul>`,
    `<li>Attempts: ${fields.attempts}</li>`,
    `<li>Scored outputs: ${fields.completed}</li>`,
    `<li>With findings: ${fields.stale}</li>`,
    `<li>95% Wilson interval: ${escapeHtml(fields.interval)}</li>`,
    `<li><a href="${escapeHtml(fields.ciRun)}">CI run</a> and <a href="${escapeHtml(fields.commit)}">commit</a></li>`,
    `<li>Scoring date: <code>${escapeHtml(pin.asOf)}</code> (Offing <code>${escapeHtml(pin.offingCommit)}</code>, Ebb <code>${escapeHtml(pin.ebbVersion)}</code>)</li>`,
    `</ul>`,
    `<p><a href="${escapeHtml(backUrl)}">View row on the leaderboard</a></p>`,
  ].join("\n");
  return {
    url: `${baseUrl}result-${id}/`,
    source: indexPage.source,
    frontMatter: { title, description, layout: "doc" },
    title,
    lang: "en",
    dir: "ltr",
    headings: [],
    html,
    markdown,
    kind: "doc",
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
  async model<
    T extends {
      readonly collections: Readonly<Record<string, unknown>>;
      readonly pages: readonly { readonly url: string; readonly source: unknown }[];
    },
  >(site: T) {
    const data = await (measured ??= measuredLeaderboard());
    if (data === undefined) return site;
    const records = data.arms.map((cohort) => leaderboardRow(cohort, data.pin.offingCommit));
    const collection = { name: leaderboardName, source: leaderboardSource, records };
    const indexPage = site.pages.find(({ url }) => url.endsWith("/leaderboard/"));
    const rowPages = indexPage ? records.map((row) => leaderboardRowPage(row, indexPage, data.pin)) : [];
    return {
      ...site,
      collections: { ...site.collections, [leaderboardName]: collection },
      pages: [...site.pages, ...rowPages],
    };
  },
};

export default {
  plugins: [
    leaderboard,
    {
      name: "offing-eol-index",
      inputs: ["_data/eol-index.html"],
      async content<T extends { readonly url: string; readonly html: string }>(page: T): Promise<T> {
        if (!page.url.endsWith("/eol-index/")) return page;
        const snapshot = await readFile(new URL("_data/eol-index.html", import.meta.url), "utf8").catch((error: NodeJS.ErrnoException) => {
          if (error.code !== "ENOENT") throw error;
          return "<p>No verified corpus snapshot has been published yet.</p>";
        });
        return { ...page, html: `${page.html}\n${snapshot}\n` };
      },
    },
    {
      name: "offing-public-schemas",
      // The package schemas live outside docs/. Mizzen rebuilds so it always reads their current contents.
      async model(site: { readonly data: Record<string, unknown> }) {
        return { ...site, data: { ...site.data, publicSchemas: await publicSchemas() } };
      },
    },
  ],
};
