import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

import { predictEol } from "@velella/ebb/forecast";
import type { ScanResult } from "../src/domain.js";
import type { RepositoryForecast } from "../src/forecast.js";
import { addMonths, buildForecast, renderForecastText } from "@velella/ebb/forecast";
import { isIsoDate, type RegistryV2Rule } from "@velella/ebb/registry";
import { forecastVersion } from "../src/forecast-version.js";
import { scanWithBuiltIns } from "../src/scan-builtins.js";
import { runCli } from "./cli-runner.js";
import { readFile } from "node:fs/promises";
import { Ajv2020 } from "ajv/dist/2020.js";
import ICAL from "ical.js";

const roots: string[] = [];

async function checkForecast(output: RepositoryForecast): Promise<void> {
  const schema = JSON.parse(await readFile("schemas/forecast.v1.schema.json", "utf8")) as object;
  const validate = new Ajv2020().addFormat("date", isIsoDate).compile(schema);
  assert.ok(validate(output), JSON.stringify(validate.errors));
}

after(async () => {
  await Promise.all(roots.map((root) => rm(root, { recursive: true, force: true })));
});

const rule = (id: string, deadline: string | undefined): RegistryV2Rule => ({
  id,
  ecosystem: "demo",
  purl: "pkg:generic/demo",
  vers: "vers:semver/<2.0.0",
  event: "scheduled-end-of-life",
  title: `Title ${id}`,
  summary: "s",
  severity: "low",
  ...(deadline ? { deadline } : {}),
  sources: [{ title: "t", url: "https://example.com/x" }],
  provenance: { observedAt: "2026-10-16", reviewedAt: "2026-10-16", reviewer: "r", method: "manual" },
});

const scan = (ruleId: string): ScanResult => ({
  schemaVersion: "offing.scan.v1",
  root: "/repo",
  scannedAt: "2026-10-16T00:00:00.000Z",
  diagnostics: [],
  findings: [
    {
      id: `${ruleId}:package.json:3`,
      ruleId,
      detector: "demo",
      title: "t",
      summary: "s",
      severity: "low",
      confidence: "exact",
      location: { path: "package.json", line: 3 },
      sources: [],
    },
  ],
});

const rules = [
  rule("a.nov", "2026-11-12"),
  rule("a.nov2", "2026-11-30"),
  rule("a.apr", "2027-04-30"),
  rule("a.far", "2028-01-01"),
  rule("a.past", "2026-10-01"),
  rule("a.none", undefined),
];

test("groups the dated events in the window by month, in date order", () => {
  const forecast = buildForecast(scan("a.apr"), rules, "2026-10-16", 12);
  assert.equal(forecast.until, "2027-10-16");
  assert.deepEqual(
    forecast.groups.map((group) => [group.month, group.events.map((event) => event.ruleId)]),
    [
      ["2026-11", ["a.nov", "a.nov2"]],
      ["2027-04", ["a.apr"]],
    ],
  );
  assert.equal(forecast.total, 3);
  assert.equal(forecast.affecting, 1);
  assert.deepEqual(forecast.groups[1]?.events[0]?.findings, [
    { id: "a.apr:package.json:3", path: "package.json", line: 3 },
  ]);
});

test("the window narrows with the months, and the edge day is included", () => {
  assert.deepEqual(
    buildForecast(scan("a.apr"), rules, "2026-10-16", 6).groups.map((group) => group.month),
    ["2026-11"],
  );
  assert.equal(buildForecast(scan("a.apr"), [rule("a.edge", "2027-04-16")], "2026-10-16", 6).total, 1);
  assert.equal(addMonths("2026-10-16", 6), "2027-04-16");
});

test("events without a date, and dates outside the window, are never listed", () => {
  const ids = buildForecast(scan("a.none"), rules, "2026-10-16", 36).groups.flatMap((group) =>
    group.events.map((event) => event.ruleId),
  );
  assert.deepEqual(ids, ["a.nov", "a.nov2", "a.apr", "a.far"]);
});

test("output depends only on the inputs", () => {
  assert.deepEqual(
    buildForecast(scan("a.apr"), rules, "2026-10-16"),
    buildForecast(scan("a.apr"), rules, "2026-10-16"),
  );
  assert.throws(() => buildForecast(scan("a.apr"), rules, "tomorrow"), /not a date/);
});

test("the text lists affected events with locations and counts the rest", () => {
  const text = renderForecastText(buildForecast(scan("a.apr"), rules, "2026-10-16"));
  assert.match(text, /2027-04\n {2}2027-04-30 {2}Title a\.apr \[low\] \(a\.apr\)\n {4}package\.json:3/);
  assert.match(text, /2 other dated events in the window do not affect this repository/);
  assert.doesNotMatch(text, /a\.nov/);
});

test("keeps matched release lines for forecasts across cold and warm scans without changing scan JSON", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-forecast-versions-"));
  roots.push(root);
  await Promise.all([
    writeFile(
      join(root, "Dockerfile"),
      "FROM node:12-alpine\nFROM mysql:5.6.36\nFROM alpine:3.19\nFROM golang:1.21.6\n",
    ),
    writeFile(join(root, "runtime.txt"), "python-3.8.7\n"),
    writeFile(join(root, "pyproject.toml"), '[project]\nname = "demo"\nrequires-python = ">=3.8,<4"\n'),
  ]);
  const expected = new Map([
    ["container.node.eol-21-and-older:Dockerfile:1", "12"],
    ["container.mysql.eol-8.0-and-older:Dockerfile:2", "5.6.36"],
    ["container.alpine.eol-3.20-and-older:Dockerfile:3", "3.19"],
    ["container.golang.eol-1.25-and-older:Dockerfile:4", "1.21.6"],
    ["python.runtime.eol-3.9-and-older:runtime.txt:1", "3.8.7"],
    ["python.runtime.eol-3.9-and-older:pyproject.toml:3", "3.8"],
  ]);
  const options = { cacheDirectory: join(root, "cache"), scannedAt: "2025-03-01T00:00:00.000Z" };
  for (const result of [await scanWithBuiltIns(root, options), await scanWithBuiltIns(root, options)]) {
    const pins = result.findings.flatMap((finding) => {
      assert.equal("offingForecastVersion" in finding, false);
      const version = forecastVersion(finding);
      return version === undefined ? [] : [[finding.id, version] as const];
    });
    assert.deepEqual(new Map(pins), expected);
    assert.ok(result.findings.some(({ location }) => location.path === "pyproject.toml"));
  }
});

test("offing forecast reports Node.js 22 reaching end of life, for a fixed date", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-forecast-"));
  roots.push(root);
  await writeFile(join(root, "package.json"), JSON.stringify({ engines: { node: "22" } }));
  const run = async (...flags: string[]) => {
    const result = await runCli(["forecast", root, "--as-of", "2026-10-25", ...flags]);
    assert.equal(result.code, 0);
    return result.stdout;
  };

  const json = JSON.parse(await run("--json")) as {
    today: string;
    months: number;
    affecting: number;
    groups: Array<{ month: string; events: Array<{ ruleId: string; findings: unknown[] }> }>;
  };
  assert.equal(json.today, "2026-10-25");
  assert.equal(json.months, 12);
  const april = json.groups.find((group) => group.month === "2027-04");
  assert.ok(april?.events.some((event) => event.findings.length > 0));
  assert.ok(json.affecting >= 1);
  assert.equal(await run("--json"), await run("--json"));

  const sixMonths = JSON.parse(await run("--months", "6", "--json")) as Pick<RepositoryForecast, "groups">;
  assert.ok(!sixMonths.groups.flatMap(({ events }) => events).some(({ ruleId }) => ruleId === "nodejs.runtime.eol-22"));
  assert.match(await run(), /^Weather: clear\n[\s\S]*3-6 months[\s\S]*2027-04-30[^\n]*\n {4}package\.json:1/m);
});

test("rejects a months value that is not a whole number from 1 to 36", async () => {
  for (const value of [[], ["0"], ["-1"], ["x"], ["1.5"], ["37"]]) {
    const result = await runCli(["forecast", ".", "--months", ...value]);
    assert.equal(result.code, 2);
    assert.equal(result.stdout, "");
    assert.equal(result.stderr.trim().split("\n").length, 1);
    assert.match(result.stderr, /--months must be a whole number from 1 to 36\./);
  }
});

test("rejects invalid or omitted replay dates with one usage error", async () => {
  for (const value of [[], ["tomorrow"], ["2025-02-29"], ["2026-1-01"]]) {
    const result = await runCli(["forecast", ".", "--as-of", ...value]);
    assert.equal(result.code, 2);
    assert.equal(result.stdout, "");
    assert.equal(result.stderr.trim().split("\n").length, 1);
    assert.match(result.stderr, /--as-of .* must be a date/);
  }
});

test("acc-predicted-eol preserves released Ebb estimates and groups them without changing announced events", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-ebb-predictions-"));
  roots.push(root);
  await Promise.all([
    writeFile(join(root, "go.mod"), "module example.com/forecast\n\ngo 1.26.0\n"),
    writeFile(join(root, "go.work"), "go 1.26.0\n"),
    writeFile(join(root, ".ruby-version"), "3.4.0\n"),
    writeFile(join(root, "rust-toolchain.toml"), '[toolchain]\nchannel = "1.100.1"\n'),
  ]);

  const args = ["forecast", root, "--as-of", "2026-12-01", "--data-version", "bundled"];
  const forecast = await runCli([...args, "--json", "--months", "24"]);
  assert.equal(forecast.code, 0, forecast.stderr);
  const output = JSON.parse(forecast.stdout) as RepositoryForecast;
  await checkForecast(output);
  const predictions = output.predictions ?? [];
  assert.deepEqual(
    predictions.map(({ purl }) => purl),
    ["pkg:github/rust-lang/rust@1.100", "pkg:generic/golang@1.26", "pkg:github/ruby/ruby@3.4"],
  );
  assert.deepEqual(
    output.buckets.flatMap((bucket) => bucket.predictions ?? []),
    predictions,
  );
  assert.deepEqual(
    output.buckets.map((bucket) => bucket.predictions?.length ?? 0),
    [2, 0, 0, 1],
  );
  assert.equal(output.total, output.groups.flatMap(({ events }) => events).length);
  assert.equal(
    output.affecting,
    output.buckets.reduce((sum, bucket) => sum + bucket.events.length, 0),
  );
  const upstream = predictEol("pkg:generic/golang", "1.26.0");
  assert.ok(upstream);
  assert.deepEqual(predictions[1], {
    purl: "pkg:generic/golang@1.26",
    date: upstream.predictedEnd.date,
    interval: { earliest: upstream.predictedEnd.low, latest: upstream.predictedEnd.high },
    confidence: upstream.confidence,
    method: upstream.method,
    sources: [...new Set(upstream.evidence.map(({ url }) => url))].sort(),
    modelVersion: upstream.modelVersion,
  });
  const label = /pkg:generic\/golang@1\.26 \[predicted, medium confidence, 2027-01-25 to 2027-03-07\]/;
  assert.match((await runCli(args)).stdout, label);
  assert.match((await runCli([...args, "--timeline"])).stdout, label);
  const calendar = await runCli([...args, "--ics"]);
  assert.equal(calendar.code, 0, calendar.stderr);
  const parsed = new ICAL.Component(ICAL.parse(calendar.stdout));
  const tentative = parsed
    .getAllSubcomponents("vevent")
    .filter((event) => event.getFirstPropertyValue("status") === "TENTATIVE");
  const go = tentative.find(
    (event) => event.getFirstPropertyValue("summary") === "Predicted end of life: pkg:generic/golang@1.26",
  );
  assert.ok(go);
  assert.equal(new ICAL.Event(go).startDate.toString(), "2027-02-15");
  assert.equal(
    go.getFirstPropertyValue("description"),
    "Confidence: medium\nEstimated range: 2027-01-25 to 2027-03-07",
  );
  assert.deepEqual(go.getAllSubcomponents("valarm"), []);

  const chart = await runCli([...args, "--svg"]);
  assert.equal(chart.code, 0, chart.stderr);
  assert.match(chart.stdout, />Predicted<\/text>/);
  assert.match(chart.stdout, /class="forecast-prediction"[^>]*><title>[^<]*pkg:generic\/golang@1\.26/);
  assert.match(chart.stdout, /stroke-dasharray="3 2"/);
  assert.match(chart.stdout, /rotate\(45\)/);
  assert.match(chart.stdout, /<desc[^>]*>[^<]*pkg:generic\/golang@1\.26 \[predicted, medium confidence/);
});

test("acc-predicted-eol keeps the previous shape before the model snapshot and without matching dates", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-no-ebb-predictions-"));
  roots.push(root);
  await writeFile(join(root, "go.mod"), "module example.com/forecast\n\ngo 1.26.0\n");
  const args = ["forecast", root, "--data-version", "bundled", "--json"];
  const replay = await runCli([...args, "--as-of", "2026-11-27"]);
  const short = await runCli([...args, "--as-of", "2026-12-01", "--months", "1"]);
  for (const result of [replay, short]) {
    assert.equal(result.code, 0, result.stderr);
    const output = JSON.parse(result.stdout) as RepositoryForecast;
    assert.equal(Object.hasOwn(output, "predictions"), false);
    assert.ok(output.buckets.every((bucket) => !Object.hasOwn(bucket, "predictions")));
    await checkForecast(output);
  }
});

async function predictionFilterForecast(root: string, ...flags: string[]): Promise<RepositoryForecast> {
  const args = [
    "forecast",
    ...flags,
    root,
    "--as-of",
    "2026-12-01",
    "--months",
    "24",
    "--data-version",
    "bundled",
    "--json",
  ];
  const packedCli = process.env.OFFING_FORECAST_TEST_CLI;
  if (packedCli !== undefined) {
    return JSON.parse(execFileSync(process.execPath, [packedCli, ...args], { encoding: "utf8" }));
  }
  const result = await runCli(args);
  assert.equal(result.code, 0, result.stderr);
  return JSON.parse(result.stdout);
}

test("acc-predicted-eol filters estimates while preserving announced deadlines", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-forecast-filter-"));
  roots.push(root);
  await Promise.all([
    writeFile(join(root, "go.mod"), "module example.com/forecast\n\ngo 1.26.0\n"),
    writeFile(join(root, ".ruby-version"), "3.4.0\n"),
    writeFile(join(root, "package.json"), JSON.stringify({ engines: { node: "22" } })),
  ]);
  const all = await predictionFilterForecast(root);
  const low = await predictionFilterForecast(root, "--min-confidence", "low");
  const medium = await predictionFilterForecast(root, "--min-confidence=medium");
  const high = await predictionFilterForecast(root, "--min-confidence", "high");
  const hidden = await predictionFilterForecast(root, "--no-predicted");
  assert.deepEqual(await predictionFilterForecast(root, "--no-predicted", "--min-confidence=medium"), hidden);
  assert.deepEqual(low, all);
  assert.deepEqual(
    all.predictions?.map(({ confidence }) => confidence),
    ["medium", "low"],
  );
  assert.deepEqual(
    medium.predictions,
    all.predictions?.filter(({ confidence }) => confidence === "medium"),
  );
  assert.ok(all.buckets.some(({ events }) => events.some(({ ruleId }) => ruleId === "nodejs.runtime.eol-22")));
  for (const forecast of [medium, high, hidden]) {
    await checkForecast(forecast);
    assert.deepEqual(forecast.groups, all.groups);
    assert.deepEqual(
      forecast.buckets.map(({ events }) => events),
      all.buckets.map(({ events }) => events),
    );
    assert.equal(forecast.total, all.total);
    assert.equal(forecast.affecting, all.affecting);
    assert.deepEqual(
      forecast.buckets.flatMap((bucket) => bucket.predictions ?? []),
      forecast.predictions ?? [],
    );
  }
  for (const forecast of [high, hidden]) {
    assert.equal(Object.hasOwn(forecast, "predictions"), false);
    assert.ok(forecast.buckets.every((bucket) => !Object.hasOwn(bucket, "predictions")));
  }
  if (process.env.OFFING_FORECAST_TEST_CLI === undefined) {
    const text = await runCli([
      "forecast",
      root,
      "--as-of",
      "2026-12-01",
      "--data-version",
      "bundled",
      "--no-predicted",
    ]);
    assert.equal(text.code, 0, text.stderr);
    assert.match(text.stdout, /nodejs\.runtime\.eol-22/);
    assert.doesNotMatch(text.stdout, /\[predicted,/);
  }
});

test("forecast refuses malformed or unsupported prediction filter arguments", async () => {
  for (const flags of [
    ["--min-confidence"],
    ["--min-confidence", "LOW"],
    ["--min-confidence=0.5"],
    ["--min-confidence=high", "--min-confidence", "low"],
    ["--no-predicted=false"],
  ]) {
    const result = await runCli(["forecast", ".", ...flags]);
    assert.equal(result.code, 2);
    assert.match(result.stderr, /--min-confidence|--no-predicted/);
  }
  const fleet = await runCli(["forecast", "--fleet", "fleet.json", "--no-predicted"]);
  assert.equal(fleet.code, 2);
  assert.match(fleet.stderr, /Unknown fleet forecast option/);
  const whatIf = await runCli(["forecast", "--target", "nodejs@22", "--min-confidence=high"]);
  assert.equal(whatIf.code, 2);
  assert.match(whatIf.stderr, /Unknown what-if option/);
});
