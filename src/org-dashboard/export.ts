import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { writeNewDirectory } from "../campaign-board/export.js";
import type { FleetForecast } from "../fleet-forecast/model.js";
import { findPackageFile } from "../package-files.js";
import { orgDashboard } from "./model.js";

type Dashboard = ReturnType<typeof orgDashboard>["data"];

async function template(name: string): Promise<string> {
  return readFile(await findPackageFile(`templates/org-dashboard/${name}`, import.meta.url), "utf8");
}

function describeProgress({ summary }: Dashboard): string {
  if (summary.fixed === null) return "No previous forecast was given, so changes since the last run are not shown.";
  return `Since the previous run: **${summary.fixed}** fixed, **${summary.new}** new and **${summary.closer}** closer deadlines.`;
}

function page(source: string, data: Dashboard): string {
  const { summary } = data;
  const stats = [
    { value: summary.repositories, label: "Repositories" },
    { value: summary.scanned, label: "Scanned" },
    { value: summary.unavailable, label: "Not scanned" },
    { value: summary.findings, label: "Findings" },
    { value: summary.withoutDeadlines, label: "Repositories without deadlines" },
  ];
  // Forecast windows do not overlap, so each label names both ends.
  const chart = data.forecast.map(({ months, findings }, index) => {
    const from = data.forecast[index - 1]?.months;
    return { label: from ? `${from} to ${months} months` : `Within ${months} months`, value: findings };
  });
  return source
    .replace("stats: []", `stats: ${JSON.stringify(stats)}`)
    .replace("<!-- org-dashboard-evidence -->", `Recorded ${data.today} with Ebb data ${data.dataVersion}.`)
    .replace("<!-- org-dashboard-progress -->", describeProgress(data))
    .replace(
      "<!-- org-dashboard-chart -->",
      `::charts{title="Findings reaching a deadline" rows='${JSON.stringify(chart)}'}`,
    );
}

/** Writes the Mizzen source of an organization dashboard, with the data it shows beside it. */
export async function writeOrgDashboard(recording: unknown, directory: string, previous?: FleetForecast) {
  const { data, forecast } = orgDashboard(recording, previous);
  const [config, index] = await Promise.all([template("mizzen.yml"), template("index.md")]);
  await writeNewDirectory(directory, async (staging) => {
    const write = (path: string, contents: string) => writeFile(join(staging, path), contents, { flag: "wx" });
    const json = (value: unknown) => `${JSON.stringify(value, null, 2)}\n`;
    await mkdir(join(staging, "_data"));
    for (const name of ["repositories", "deadlines", "forecast"] as const) {
      await write(`_data/${name}.json`, json(data[name]));
    }
    await write("dashboard.json", json(data));
    await write("forecast.json", json(forecast));
    await write("index.md", page(index, data));
    await write("mizzen.yml", config);
  });
}
