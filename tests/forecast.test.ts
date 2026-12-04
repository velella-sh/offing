import assert from "node:assert/strict";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

import type { ScanResult } from "../src/domain.js";
import { addMonths, buildForecast, renderForecastText } from "@velella/ebb/forecast";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import { forecastVersion } from "../src/forecast-version.js";
import { scanWithBuiltIns } from "../src/scan-builtins.js";
import { runCli } from "./cli-runner.js";

const roots: string[] = [];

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

  const sixMonths = JSON.parse(await run("--months", "6", "--json")) as { groups: Array<{ month: string }> };
  assert.ok(!sixMonths.groups.some((group) => group.month === "2027-04"));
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
