import assert from "node:assert/strict";
import { cp, mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { Socket } from "node:net";
import { test, type TestContext } from "node:test";
import { collectReadiness, renderReadiness } from "../tools/launch-readiness.js";
import {
  countMilestoneIssues,
  githubApi,
  publishedRelease,
  readinessFetch,
} from "../tools/launch-readiness/evidence.js";
import { checkSitemap, sitemapUrl } from "../tools/launch-readiness/site.js";
import { readColdInstall } from "../tools/launch-readiness/timing.js";
import { assertReadinessParity } from "./launch-readiness-parity.js";

const home = "https://velella.sh/offing/";
const guide = `${home}guide/`;
const commit = "ab".repeat(20);

async function temporary(context: TestContext): Promise<string> {
  const directory = await mkdtemp(join(tmpdir(), "offing-readiness-"));
  context.after(() => rm(directory, { recursive: true, force: true }));
  return directory;
}

const sitemap = (...urls: string[]) => `<urlset>${urls.map((url) => `<url><loc>${url}</loc></url>`).join("")}</urlset>`;
const html = (title: string) => `<!doctype html><html><head><title>${title}</title></head></html>`;

test("uses the workflow token for the exact release API and keeps other requests anonymous", async () => {
  const auth = new Map<string, string | null>();
  const release = `${githubApi}/releases/tags/v0.1.1`;
  const fetcher: typeof fetch = async (input, init) => {
    const address = String(input);
    const token = new Headers(init?.headers).get("authorization");
    auth.set(address, token);
    if (address === release && token) {
      assert.equal(init?.redirect, "manual");
      return Response.json({ tag_name: "v0.1.1", published_at: "2026-11-12T08:50:33Z", draft: false });
    }
    return new Response(null, { status: 403 });
  };
  const authenticated = readinessFetch(fetcher, "test-token");
  assert.equal(await publishedRelease(readinessFetch(fetcher, undefined), "0.1.1"), undefined);
  assert.equal(auth.get(release), null);
  assert.equal((await publishedRelease(authenticated, "0.1.1"))?.version, "0.1.1");
  assert.equal(auth.get(release), "Bearer test-token");
  for (const address of [home, `${githubApi}-other/issues`, `${githubApi}/%2e%2e/other/issues`]) {
    await authenticated(address);
    assert.equal(auth.get(address), null);
  }
});

async function siteFixture(context: TestContext): Promise<string> {
  const directory = await temporary(context);
  await mkdir(join(directory, "guide"));
  await Promise.all([
    writeFile(join(directory, "sitemap.xml"), sitemap(home, guide)),
    writeFile(join(directory, "index.html"), html("Offing")),
    writeFile(join(directory, "guide", "index.html"), html("Guide · Offing")),
  ]);
  return directory;
}

test("counts across GitHub pages without double-counting repeated issues or counting pull requests", async () => {
  const pages: string[] = [];
  const result = await countMilestoneIssues(2, async (input, options) => {
    const url = new URL(String(input));
    assert.equal(url.origin, "https://api.github.com");
    if (url.pathname.endsWith("/milestones/2")) return Response.json({ number: 2, state: "open" });
    assert.equal(url.searchParams.get("milestone"), "2");
    assert.equal(url.searchParams.get("state"), "open");
    assert.equal(options?.credentials, "omit");
    assert.equal(options?.redirect, "manual");
    const page = url.searchParams.get("page") ?? "";
    pages.push(page);
    if (page === "1") {
      return Response.json(
        [
          { number: 1, state: "open" },
          { number: 3, state: "open", pull_request: {} },
        ],
        {
          headers: { link: '<https://untrusted.invalid/>; rel="next"' },
        },
      );
    }
    return Response.json([
      { number: 1, state: "open" },
      { number: 2, state: "open" },
    ]);
  });
  assert.equal(result, 2);
  assert.deepEqual(pages, ["1", "2"]);
});

test("compares every deployed sitemap title against the built site", async (context) => {
  const directory = await siteFixture(context);
  const result = await checkSitemap(directory, async (input, options) => {
    assert.equal(options?.credentials, "omit");
    assert.equal(options?.redirect, "manual");
    if (input === sitemapUrl) return new Response(sitemap(guide, home));
    if (input === guide) return new Response(html("Changed title"));
    assert.equal(input, home);
    return new Response(null, { status: 302, headers: { location: "https://untrusted.invalid/" } });
  });
  assert.deepEqual(result, {
    pages: 2,
    issues: [
      { address: home, kind: "mismatch", detail: "HTTP 302" },
      { address: guide, kind: "mismatch", detail: "Published title differs from build" },
    ],
  });
});

test("rejects an off-site location before doing any page request", async (context) => {
  const directory = await siteFixture(context);
  await assert.rejects(
    checkSitemap(directory, async (input) => {
      assert.equal(input, sitemapUrl);
      return new Response(sitemap(home, "https://untrusted.invalid/offing/guide/"));
    }),
    /Invalid sitemap origin/,
  );
});

test("retries a transient gateway failure once and checks the returned title", async (context) => {
  const directory = await siteFixture(context);
  let visits = 0;
  const result = await checkSitemap(directory, async (input) => {
    if (input === sitemapUrl) return new Response(sitemap(home, guide));
    if (input === guide) return new Response(html("Guide · Offing"));
    assert.equal(input, home);
    visits += 1;
    return visits === 1 ? new Response(null, { status: 503 }) : new Response(html("Offing"));
  });
  assert.equal(visits, 2);
  assert.deepEqual(result, { pages: 2, issues: [] });
});

test("reports measured zeros, unavailable evidence, and matching Markdown status from the same observations", async (context) => {
  const directory = await siteFixture(context);
  await writeFile(
    join(directory, "2026-W47.json"),
    JSON.stringify({ date: "2026-11-20", github: { stars: 0, forks: 1 }, npm: { downloads: 7, dependents: 0 } }),
  );
  await writeFile(
    join(directory, "2026-W48.json"),
    JSON.stringify({ date: "2026-11-27", github: { stars: 500 }, npm: { downloads: 300 } }),
  );
  // A count older than 35 days is not reported as current.
  await mkdir(join(directory, "ci-usage"), { recursive: true });
  await writeFile(join(directory, "ci-usage/2026-10.json"), JSON.stringify({ date: "2026-10-01", count: 3 }));
  const result = await collectReadiness(
    { date: "2026-11-26", milestone: 2, commit, site: { directory, run: "123" } },
    async (input) => {
      if (input === sitemapUrl) return new Response(sitemap(home, guide));
      if (input === home) return new Response(html("Offing"));
      if (input === guide) return new Response(html("Guide · Offing"));
      const url = new URL(String(input));
      if (url.pathname.endsWith("/releases/latest")) return new Response(null, { status: 404 });
      if (url.pathname.endsWith("/milestones/2")) return Response.json({ number: 2, state: "open" });
      if (url.searchParams.get("milestone") === "2") return new Response(null, { status: 403 });
      assert.equal(url.searchParams.get("labels"), "bug,priority: P0");
      return Response.json([]);
    },
    directory,
  );
  const checks = new Map(result.checks.map((item) => [item.name, item]));
  assert.equal(checks.get("Open P0 bugs")?.observed, "0");
  assert.equal(checks.get("Open P0 bugs")?.status, "green");
  assert.equal(checks.get("Open milestone issues")?.observed, "Unavailable");
  assert.equal(checks.get("Open milestone issues")?.status, "amber");
  assert.equal(checks.get("Public pages")?.status, "green");
  assert.equal(checks.get("npm provenance")?.status, "amber");
  assert.equal(checks.get("Adoption")?.status, "amber");
  assert.match(
    checks.get("Adoption")?.observed ?? "",
    /Stars 0 .* Forks 1 .* npm dependents 0 .* npm downloads 7 .* Outside repositories with Offing in CI unavailable/,
  );
  assert.deepEqual(checks.get("Adoption")?.evidence, [
    `https://github.com/velella-sh/offing/blob/${commit}/metrics/2026-W47.json`,
    `https://github.com/velella-sh/offing/blob/${commit}/docs/internal/ADOPTION.md#outside-repositories-in-ci`,
  ]);
  assertReadinessParity(renderReadiness(result), JSON.stringify(result));
});

async function ciUsageFixture(directory: string) {
  await mkdir(join(directory, "ci-usage"), { recursive: true });
  await writeFile(join(directory, "ci-usage/2026-11.json"), JSON.stringify({ date: "2026-11-02", count: 0 }));
}

const timingMatrix = [
  ["ubuntu", "linux"],
  ["macos", "darwin"],
  ["windows", "win32"],
] as const;

async function timingFixture(
  directory: string,
  run: string,
  options: { output: number | null; candidate?: boolean; partial?: boolean },
) {
  for (const [runner, platform] of options.partial ? timingMatrix.slice(0, 1) : timingMatrix) {
    for (const node of [22, 24]) {
      const location = join(directory, run, `first-minute-${runner}-latest-node-${node}`);
      await mkdir(location, { recursive: true });
      await writeFile(
        join(location, "first-minute.json"),
        JSON.stringify({
          package: options.candidate ? { candidate: "offing-0.1.1.tgz" } : { published: "@velella/offing@0.1.1" },
          platform,
          node: `v${node}.2.0`,
          budgetMs: 10_000,
          timings: ["koa", "sampleproject", "bubbletea"].map((repository) => ({
            repository,
            firstOutputMs: options.output,
            npmReifyMs: 2_000,
            afterReifyMs: 100,
            downloadSpanMs: 1_000,
            tarballsFetched: 12,
            exitCode: 0,
          })),
        }),
      );
    }
  }
}

test("reports the latest valid exact npm install timings and rejects candidate and stale results", async (context) => {
  const directory = await temporary(context);
  await timingFixture(directory, "2026-10-12--11", { output: 2_000 });
  await timingFixture(directory, "2026-11-27--13", { output: 2_000, candidate: true });
  assert.equal(await readColdInstall(directory, "2026-11-27", "0.1.1"), undefined);
  await timingFixture(directory, "2026-11-26--12", { output: 9_999 });
  const complete = await readColdInstall(directory, "2026-11-27", "0.1.1");
  assert.equal(complete?.status, "green");
  assert.match(complete?.observed ?? "", /6\/6 pairs .* \(koa npm install 2\.000 s, forecast 9\.999 s/);
  await timingFixture(directory, "2026-11-27--14", { output: 2_000, partial: true });
  assert.equal((await readColdInstall(directory, "2026-11-27", "0.1.1"))?.status, "amber");
  await timingFixture(directory, "2026-11-27--15", { output: 10_000, partial: true });
  assert.equal((await readColdInstall(directory, "2026-11-27", "0.1.1"))?.status, "red");
  await timingFixture(directory, "2026-11-27--100", { output: null });
  const failed = await readColdInstall(directory, "2026-11-27", "0.1.1");
  assert.equal(failed?.status, "red");
  assert.match(failed?.observed ?? "", /6\/6 pairs .* Node 22 failed .* no forecast/);
  assert.match(failed?.evidence ?? "", /runs\/100$/);
});

function releaseFixture(score: number, exact: boolean, lifecycle: string, provenance = "success"): typeof fetch {
  return async (input, options) => {
    assert.equal(options?.credentials, "omit");
    assert.equal(options.redirect, "manual");
    const url = new URL(String(input));
    if (url.hostname === "api.securityscorecards.dev")
      return Response.json({
        score,
        date: "2026-11-26T08:20:00Z",
        repo: { name: "github.com/velella-sh/offing", commit: exact ? commit : "cd".repeat(20) },
      });
    assert.equal(url.origin, "https://api.github.com");
    if (url.pathname.endsWith("/releases/tags/v0.1.1"))
      return Response.json({ tag_name: "v0.1.1", published_at: "2026-11-12T08:50:33Z", draft: false });
    if (url.pathname.endsWith("/commits/v0.1.1")) return Response.json({ sha: commit });
    if (url.pathname.endsWith("/release.yml/runs")) {
      return Response.json({
        workflow_runs: [
          { id: 77, head_branch: "v0.1.1", head_sha: commit, event: "workflow_dispatch", status: "completed" },
          {
            id: 88,
            head_branch: "v0.1.1",
            head_sha: commit,
            event: "push",
            status: "completed",
            conclusion: "failure",
            updated_at: "2026-11-12T09:00:00Z",
            head_repository: { full_name: "velella-sh/offing" },
            path: ".github/workflows/release.yml",
          },
        ],
      });
    }
    if (url.pathname.endsWith("/runs/88/jobs"))
      return Response.json({
        jobs: [
          {
            name: "publish-npm / verify-provenance",
            conclusion: provenance,
            steps: [{ name: "Verify the npm provenance", conclusion: provenance }],
          },
          {
            name: "sbom / verify-attestation / lifecycle",
            conclusion: lifecycle,
            steps: [
              { name: "Verify published bytes with the GitHub CLI and Cosign", conclusion: "success" },
              { name: "Check signed or candidate statement with the independent verifier", conclusion: lifecycle },
            ],
          },
        ],
      });
    if (url.pathname.endsWith("/milestones/2")) return Response.json({ number: 2, state: "open" });
    assert.ok(url.pathname.endsWith("/issues"));
    return Response.json([{ number: 123, state: "open" }]);
  };
}

test("reports exact release verification and a complete zero adoption snapshot", async (context) => {
  const directory = await temporary(context);
  await writeFile(
    join(directory, "2026-W48.json"),
    JSON.stringify({
      date: "2026-11-26",
      github: {
        stars: 0,
        forks: 0,
        dependents: 0,
      },
      npm: { downloads: 0, start: "2026-11-18", end: "2026-11-24" },
    }),
  );
  await ciUsageFixture(directory);
  const input = { commit, date: "2026-11-27", milestone: 2, version: "0.1.1" };
  const result = await collectReadiness(input, releaseFixture(7.8, false, "skipped"), directory);
  assert.equal(result.release?.version, "0.1.1");
  const checks = new Map(result.checks.map((item) => [item.name, item]));
  assert.equal(checks.get("Open P0 bugs")?.status, "red");
  assert.equal(checks.get("Adoption")?.status, "green");
  assert.match(
    checks.get("Adoption")?.observed ?? "",
    /Dependents 0 .* npm downloads \(2026-11-18 to 2026-11-24\) 0 .* Outside repositories with Offing in CI \(2026-11\) 0/,
  );
  assert.equal(checks.get("Cold install")?.status, "amber");
  assert.equal(checks.get("Scorecard")?.status, "amber");
  assert.match(checks.get("Scorecard")?.observed ?? "", /7\.8 .* different commit/);
  assert.equal(checks.get("npm provenance")?.status, "green");
  assert.match(checks.get("npm provenance")?.evidence[0] ?? "", /runs\/88$/);
  assert.equal(checks.get("Release attestation")?.status, "amber");
  for (const [score, lifecycle, status] of [
    [6, "success", "green"],
    [5.9, "failure", "red"],
  ] as const) {
    const exact = await collectReadiness(input, releaseFixture(score, true, lifecycle), directory);
    for (const name of ["Scorecard", "Release attestation"]) {
      assert.equal(exact.checks.find((item) => item.name === name)?.status, status);
    }
  }
});

// The recorded demos move to each new release; these fixtures pin release 0.1.1, so copy the demo files and record that version.
async function demoRootRecordedAt(context: TestContext, version: string): Promise<string> {
  const demoRoot = await temporary(context);
  const root = resolve(import.meta.dirname, "../..");
  for (const path of ["docs/demos", "docs/assets/demos", "demos"]) {
    await mkdir(join(demoRoot, path), { recursive: true });
    await cp(join(root, path), join(demoRoot, path), { recursive: true });
  }
  const manifest = join(demoRoot, "docs/demos/manifest.json");
  await writeFile(
    manifest,
    (await readFile(manifest, "utf8")).replace(/"offingVersion": "[^"]+"/u, `"offingVersion": "${version}"`),
  );
  return demoRoot;
}

test("acc-launch-readiness verifies the published demos and links stale or missing media", async (context) => {
  const demoRoot = await demoRootRecordedAt(context, "0.1.1");
  const input = { commit, date: "2026-11-27", milestone: 2, version: "0.1.1", demoRoot };
  const collect = () => collectReadiness(input, releaseFixture(7.8, true, "success"), demoRoot);
  const check = (report: Awaited<ReturnType<typeof collect>>) =>
    report.checks.find(({ name }) => name === "Release demos");
  const manifest = join(demoRoot, "docs/demos/manifest.json");
  const base = `https://github.com/velella-sh/offing/blob/${commit}/`;

  const recorded = await readFile(manifest, "utf8");
  const { recordings } = JSON.parse(recorded) as { recordings: { outputs: unknown[] }[] };
  const outputCount = recordings.reduce((count, { outputs }) => count + outputs.length, 0);
  const green = await collect();
  assert.equal(check(green)?.status, "green");
  assert.equal(
    check(green)?.observed,
    `v0.1.1 · ${recordings.length} released recordings and ${outputCount} output files verified`,
  );
  assert.ok(check(green)?.evidence.includes(base + "docs/demos/manifest.json"));
  assert.match(renderReadiness(green), /Release demos \| green \| v0\.1\.1/u);

  await writeFile(manifest, recorded.replace('"offingVersion": "0.1.1"', '"offingVersion": "0.1.0"'));
  const stale = await collect();
  assert.equal(check(stale)?.status, "red");
  assert.match(check(stale)?.observed ?? "", /recorded 0\.1\.0, expected 0\.1\.1/u);
  assert.ok(check(stale)?.evidence.includes(base + "demos/forecast.tape"));

  await writeFile(manifest, recorded);
  await rm(join(demoRoot, "docs/assets/demos/forecast.gif"));
  const missing = await collect();
  assert.equal(check(missing)?.status, "red");
  assert.match(check(missing)?.observed ?? "", /Missing demo media: docs\/assets\/demos\/forecast\.gif/u);
  assert.ok(check(missing)?.evidence.includes(`https://github.com/velella-sh/offing/tree/${commit}/docs/assets/demos`));
  assert.match(renderReadiness(missing), /Missing demo media/u);

  await rm(manifest);
  assert.equal(check(await collect())?.status, "amber");
});

type Report = Awaited<ReturnType<typeof collectReadiness>>;

function recordedReportFetch(passing: boolean): typeof fetch {
  const release = releaseFixture(
    passing ? 7.8 : 5.8,
    true,
    passing ? "success" : "failure",
    passing ? "success" : "failure",
  );
  return async (input, options) => {
    const address = new URL(String(input));
    if (input === sitemapUrl) return new Response(sitemap(home, guide));
    if (input === home) return new Response(html("Offing"));
    if (input === guide) return new Response(html(passing ? "Guide · Offing" : "Incorrect title"));
    if (address.pathname.endsWith("/issues")) {
      return Response.json(passing ? [] : [{ number: 47, state: "open" }]);
    }
    if (/\/actions\/workflows\/(docs-doctor|package-smoke)\.yml\/runs$/u.test(address.pathname)) {
      return Response.json({ workflow_runs: [] });
    }
    return release(input, options);
  };
}

function verifyScenario(report: Report, statuses: ReadonlyArray<Report["checks"][number]["status"]>): void {
  assert.deepEqual(
    report.checks.map(({ status }) => status),
    statuses,
  );
  assertReadinessParity(renderReadiness(report), JSON.stringify(report));
}

test("acc-launch-readiness reports complete, failing and unavailable recorded evidence offline", async (context) => {
  const denyNetwork = () => assert.fail("The recorded evidence checks attempted a network request");
  context.mock.method(globalThis, "fetch", denyNetwork);
  context.mock.method(Socket.prototype, "connect", denyNetwork);
  const directory = await siteFixture(context);
  const timing = await temporary(context);
  const demoRoot = await demoRootRecordedAt(context, "0.1.1");
  const input = {
    commit,
    date: "2026-11-28",
    milestone: 2,
    version: "0.1.1",
    site: { directory, run: "123" },
    timing,
    demoRoot,
  };
  await ciUsageFixture(directory);
  const snapshot = join(directory, "2026-W48.json");
  await writeFile(
    snapshot,
    JSON.stringify({
      date: "2026-11-27",
      github: { stars: 9, forks: 1, dependents: 0 },
      npm: { downloads: 15 },
    }),
  );
  await timingFixture(timing, "2026-11-27--12", { output: 9_999 });
  const complete = await collectReadiness(input, recordedReportFetch(true), directory);
  verifyScenario(complete, ["green", "green", "green", "amber", "green", "green", "green", "green", "green", "green"]);
  const changedEvidence = renderReadiness(complete).replace(
    "https://github.com/velella-sh/offing/actions/runs/123",
    "https://github.com/velella-sh/offing/actions/runs/999",
  );
  assert.throws(() => assertReadinessParity(changedEvidence, JSON.stringify(complete)));

  await writeFile(snapshot, JSON.stringify({ date: "2026-11-27", github: { stars: 9 } }));
  await timingFixture(timing, "2026-11-27--13", { output: 10_000 });
  const failed = await collectReadiness(input, recordedReportFetch(false), directory);
  verifyScenario(failed, ["red", "green", "red", "amber", "amber", "red", "red", "red", "red", "amber"]);
  assert.ok(failed.pageIssues.some(({ address, kind }) => address === guide && kind === "mismatch"));

  await rm(snapshot);
  const unknown = await collectReadiness(input, async () => new Response(null, { status: 404 }), directory);
  verifyScenario(
    unknown,
    Array.from({ length: 10 }, () => "amber" as const),
  );
});

test("acc-launch-readiness saved Markdown and JSON agree row by row", {
  skip: !process.env.OFFING_LAUNCH_READINESS_REPORT,
}, async () => {
  const directory = process.env.OFFING_LAUNCH_READINESS_REPORT;
  assert.ok(directory);
  const names = (await readdir(directory)).filter((name) => /^\d{4}-\d{2}-\d{2}\.(json|md)$/u.test(name));
  const [json, markdown] = names.sort();
  assert.ok(names.length === 2 && json && markdown && json.endsWith(".json") && markdown.endsWith(".md"));
  assert.equal(json.slice(0, -5), markdown.slice(0, -3));
  assertReadinessParity(
    await readFile(join(directory, markdown), "utf8"),
    await readFile(join(directory, json), "utf8"),
  );
});
