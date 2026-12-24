import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { access, copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { promisify } from "node:util";
import type { rescoreRecordedOutputs } from "../benchmarks/agent-harness/score.js";

const run = promisify(execFile);
type Results = Awaited<ReturnType<typeof rescoreRecordedOutputs>>;

async function previewSite(root: string) {
  const docs = join(root, "docs");
  await mkdir(join(docs, "leaderboard"), { recursive: true });
  await mkdir(join(docs, "_data"));
  await mkdir(join(root, "schemas"));
  await copyFile("docs/leaderboard/index.md", join(docs, "leaderboard/index.md"));
  await copyFile("docs/mizzen.config.ts", join(docs, "mizzen.config.ts"));
  await writeFile(
    join(docs, "mizzen.yml"),
    'title: Offing\nurl: https://velella.sh\nbase: /offing\nsocial: {}\ndefaults:\n  - path: ""\n    values:\n      image: /assets/og/default.svg\n  - path: leaderboard\n    values:\n      image: ""\n',
  );
  return docs;
}

const ciRun = "https://github.com/velella-sh/offing/actions/runs/123";

function sampleResults(fixture: Results): Results {
  const { attempts, arms } = fixture;
  return {
    ...fixture,
    attempts: attempts.map(({ meta, ...attempt }) => ({ ...attempt, meta: { ...meta, source: "recorded" } })),
    arms: arms.map((arm) => ({ ...arm, source: "recorded", ciRuns: [ciRun] })),
  };
}

test("acc-agent-leaderboard renders measured rows, row links, and a fixture-free empty state", async (t) => {
  const tools = resolve(process.env.OFFING_SITE_TOOLS ?? ".github/site-tools");
  const mizzen = join(tools, "node_modules/@velella/mizzen/bin/mizzen.js");
  try {
    await access(mizzen);
  } catch {
    if (process.env.OFFING_SITE_TOOLS) throw new Error(`Mizzen is missing under ${tools}`);
    t.skip("Install .github/site-tools to run the offline site integration check.");
    return;
  }
  const root = await mkdtemp(join(tmpdir(), "offing-leaderboard-site-"));
  t.after(() => rm(root, { force: true, recursive: true }));
  const docs = await previewSite(root);
  const theme = join(tools, "node_modules/@velella/lateen");
  const out = join(root, "out");
  const page = join(out, "leaderboard/index.html");
  const generated = join(docs, "_data/agent-leaderboard.json");
  const build = () => run(process.execPath, [mizzen, "build", docs, "--theme", theme, "--out", out, "--workers", "1"]);

  await build();
  const empty = await readFile(page, "utf8");
  assert.match(empty, /No measured results yet/u);
  assert.match(empty, /95% Wilson interval/u);
  assert.doesNotMatch(empty, /bar-chart-svg|offline-fixture|Recorded outcomes by agent/u);

  const fixture = await readFile("tests/fixtures/agent-leaderboard/expected.json", "utf8");
  await writeFile(generated, fixture);
  await assert.rejects(build(), (error: unknown) => {
    assert.ok(error instanceof Error && "stdout" in error);
    assert.match(String(error.stdout) + error.message, /requires measured output from npm run leaderboard/u);
    return true;
  });

  // Exercise the rendered format in a temporary site. These rows have never been measured or published.
  await writeFile(generated, JSON.stringify(sampleResults(JSON.parse(fixture))));
  await build();
  const html = await readFile(page, "utf8");
  assert.ok(!html.includes("<strong>No measured results yet.</strong>"));
  assert.ok(html.includes("Recorded run inputs"), "measured provenance link");
  assert.ok(html.includes("Recorded outcomes by agent"), "results table");
  assert.ok(html.includes("bar-chart-svg"), "results chart");
  assert.ok(html.includes("0/1 scored"), "chart includes the rate denominator");
  assert.ok(html.includes("0% to 79.35%"), "table includes the Wilson interval");
  assert.ok(html.includes("record-table-sortable"), "table is sortable");
  assert.ok(html.includes(`href="${ciRun}"`), "row links its CI run");
  assert.match(html, /href="https:\/\/github\.com\/velella-sh\/offing\/commit\/[0-9a-f]{40}"/u, "commit link");
  const anchor = /id="(result-[a-f0-9]{16})"/u.exec(html)?.[1];
  assert.ok(anchor);
  assert.ok(html.includes(`href="#${anchor}"`));
  const rowHtml = await readFile(join(out, "leaderboard", anchor, "index.html"), "utf8");
  assert.ok(rowHtml.includes(`assets/social/leaderboard/${anchor}.png`), "row page points to social card");
  assert.ok(rowHtml.includes(`#${anchor}`), "row page links back to leaderboard anchor");
  assert.ok(rowHtml.includes(`href="${ciRun}"`), "row page links its CI run");
  await access(join(out, "assets/social/leaderboard", `${anchor}.png`));
});
