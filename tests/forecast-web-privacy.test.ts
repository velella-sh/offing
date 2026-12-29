import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cp, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join } from "node:path";
import { test, type TestContext } from "node:test";

import { chromium } from "playwright";
import type { Request } from "playwright";

const app = "/offing/forecast/app/";
const mimeTypes: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".svg": "image/svg+xml",
};

function assertPrivacy(requests: readonly Request[], allowed: ReadonlySet<string>, lock: string): void {
  for (const request of requests) {
    assert.ok(allowed.has(request.url()), `Unexpected request: ${request.url()}`);
    assert.equal(request.method(), "GET");
    assert.equal(request.postData(), null);
    assert.ok(!request.url().includes("@velella/offing"));
    assert.ok(!request.url().includes(lock.trim().slice(0, 64)));
  }
}

async function serveForecastIsland(t: TestContext) {
  const root = await mkdtemp(join(tmpdir(), "offing-forecast-island-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const source = join(root, "docs");
  const out = join(root, "site");
  await cp("docs/forecast", join(source, "forecast"), { recursive: true });
  await writeFile(join(source, "mizzen.yml"), "title: Offing\nbase: /offing\n");
  const tools = process.env.OFFING_SITE_TOOLS ?? ".github/site-tools";
  execFileSync(
    join(tools, "node_modules/.bin/mizzen"),
    ["build", source, "--theme", join(tools, "node_modules/@velella/lateen"), "--out", out, "--workers", "1"],
    { stdio: "pipe" },
  );

  const server = createServer(async (request, response) => {
    const path = (request.url ?? "/").split("?")[0] ?? "/";
    if (!path.startsWith("/offing/")) {
      response.writeHead(404).end();
      return;
    }
    let rel = path.slice("/offing/".length);
    if (!rel || rel.endsWith("/")) rel += "index.html";
    try {
      const bytes = await readFile(join(out, rel));
      response.setHeader("Content-Type", mimeTypes[extname(rel)] ?? "application/octet-stream");
      response.end(bytes);
    } catch {
      response.writeHead(404).end();
    }
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  t.after(
    () =>
      new Promise<void>((resolve, reject) => {
        server.close((error) => (error ? reject(error) : resolve()));
        server.closeAllConnections();
      }),
  );
  const address = server.address();
  assert.ok(address && typeof address !== "string");
  const origin = `http://127.0.0.1:${address.port}`;
  return { origin };
}

test("forecast-island file and paste modes stay local and reject tampered signed data", {
  timeout: 60_000,
  skip: process.env.OFFING_FORECAST_BROWSER !== "1" && "Run the forecast-island browser check with Chromium installed.",
}, async (t) => {
  const { origin } = await serveForecastIsland(t);
  const browser = await chromium.launch();
  t.after(() => browser.close());
  const page = await browser.newPage({ serviceWorkers: "block" });
  const requests: Request[] = [];
  const allowed = new Set<string>();
  page.on("request", (request) => requests.push(request));
  await page.route("**/*", (route) => {
    const url = route.request().url();
    if (url.startsWith(origin)) {
      allowed.add(url);
      return route.continue();
    }
    return route.abort();
  });

  await page.clock.setFixedTime(new Date("2026-09-01T12:00:00Z"));
  await page.goto(origin + app);
  await page.locator("[data-tool-frame]").waitFor({ state: "visible" });

  const lock = await readFile("tests/fixtures/forecast-web/package-lock-v2.json", "utf8");
  const beforeRun = requests.length;
  await page.locator("[data-tool-file-input]").setInputFiles({
    name: "package-lock.json",
    mimeType: "application/json",
    buffer: Buffer.from(lock),
  });
  await page.getByRole("button", { name: "Run", exact: true }).click();
  await page.locator(".tool-island-result-heading").waitFor({ state: "visible" });
  assert.equal(await page.locator("[data-tool-status]").textContent(), "Forecast ready.");
  assert.ok(requests.slice(beforeRun).some((request) => request.url().includes("ebb-data-")));
  assertPrivacy(requests, allowed, lock);

  await page.locator("[data-tool-paste-input]").fill('{"dependencies":{"next":"15.0.0"}}');
  await page.getByRole("button", { name: "Run", exact: true }).click();
  await page.locator(".tool-island-result-heading").waitFor({ state: "visible" });
  assert.equal(await page.locator("[data-tool-status]").textContent(), "Forecast ready.");
  assertPrivacy(requests, allowed, lock);

  const corruptPage = await browser.newPage({ serviceWorkers: "block" });
  await corruptPage.route("**/assets/tools/*/data/ebb-data-*.json", async (route) => {
    const response = await route.fetch();
    const body = await response.body();
    await route.fulfill({ response, body: Buffer.concat([body, Buffer.from(" ")]) });
  });
  await corruptPage.goto(origin + app);
  await corruptPage.locator("[data-tool-frame]").waitFor({ state: "visible" });
  await corruptPage.locator("[data-tool-paste-input]").fill('{"dependencies":{"next":"15.0.0"}}');
  await corruptPage.getByRole("button", { name: "Run", exact: true }).click();
  await corruptPage
    .locator(".tool-island-message-error")
    .getByText("The Ebb data signature could not be verified.", { exact: true })
    .waitFor();
});
