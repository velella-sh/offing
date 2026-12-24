import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { readdir, readFile, writeFile } from "node:fs/promises";
import http from "node:http";
import net from "node:net";
import type { AddressInfo } from "node:net";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { promisify } from "node:util";

import { resolveActiveData } from "@velella/ebb/data-source";
import { updateData } from "@velella/ebb/data-update";
import { renderDataUpdateText } from "../src/data-text.js";
import { servers, accepting, scratch, bundleAt, stamped, fixtureServer } from "./data-update-fixture.js";

const execute = promisify(execFile);

test("only the three newest bundles are kept", async () => {
  const fixture = await fixtureServer();
  const cache = await scratch("cache");
  for (const day of ["01", "02", "03", "04"]) {
    const bundle = await bundleAt(`2999-01-${day}T00:00:00Z`, stamped(day));
    fixture.publish({ version: bundle.manifest.version, bundle });
    await updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting });
  }
  assert.deepEqual((await readdir(join(cache, "data"))).sort(), [
    "2999.01.02",
    "2999.01.03",
    "2999.01.04",
    "active.json",
    "previous.json",
  ]);
});

test("network problems and bad responses give clear errors and change nothing", async () => {
  const fixture = await fixtureServer();
  const cache = await scratch("cache");
  const run = (extra: Record<string, unknown> = {}) =>
    updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting, ...extra } as never);

  fixture.publish();
  await assert.rejects(run(), /No signed data release was found/);
  fixture.respond("/releases", 500);
  await assert.rejects(run(), /Could not download the release list: HTTP 500/);
  fixture.respond("/releases", 200, "not json");
  await assert.rejects(run(), /release list is not valid JSON/);
  fixture.respond("/releases", 200, "{}");
  await assert.rejects(run(), /release list is not valid JSON/);

  const bundle = await bundleAt("2999-01-01T00:00:00Z");
  fixture.respond("/releases", 404);
  await assert.rejects(run({ releasesUrl: "http://127.0.0.1:1/releases" }), /Could not download the release list/);
  fixture.publish({ version: bundle.manifest.version, bundle, withoutSignature: true });
  fixture.respond(
    "/releases",
    200,
    JSON.stringify([
      {
        tag_name: "data-v2999.01.01",
        assets: [
          {
            name: "ebb-data-2999.01.01.json",
            browser_download_url: `${fixture.url.replace("/releases", "")}/download/2999.01.01/bundle`,
          },
        ],
      },
    ]),
  );
  await assert.rejects(run(), /No signed data release was found/);
  assert.equal((await resolveActiveData({ cacheDirectory: cache, ...accepting })).info.source, "bundled");
});

test("downloads are bounded and must use https (plain http only for localhost)", async () => {
  const cache = await scratch("cache");
  await assert.rejects(
    updateData({ cacheDirectory: cache, releasesUrl: "http://example.com/releases", ...accepting }),
    /must use https/,
  );
  await assert.rejects(
    updateData({ cacheDirectory: cache, releasesUrl: "ftp://example.com/releases", ...accepting }),
    /must use https/,
  );
  await assert.rejects(
    updateData({ cacheDirectory: cache, releasesUrl: "not a url", ...accepting }),
    /not a valid URL/,
  );

  const oversized = async () =>
    new Response("x".repeat(100), { headers: { "content-length": String(50 * 1024 * 1024) } });
  await assert.rejects(
    updateData({
      cacheDirectory: cache,
      releasesUrl: "https://example.com/releases",
      fetch: oversized as never,
      ...accepting,
    }),
    /larger than the/,
  );
  const hostile = async (input: string | URL | Request) =>
    String(input).endsWith("/releases")
      ? new Response(
          JSON.stringify([
            {
              tag_name: "data-v2999.01.01",
              assets: [
                { name: "ebb-data-2999.01.01.json", browser_download_url: "http://evil.example/b" },
                { name: "ebb-data-2999.01.01.json.sigstore.json", browser_download_url: "https://example.com/s" },
              ],
            },
          ]),
        )
      : new Response("{}");
  await assert.rejects(
    updateData({
      cacheDirectory: cache,
      releasesUrl: "https://example.com/releases",
      fetch: hostile as never,
      ...accepting,
    }),
    /must use https/,
  );
});

test("a bundle whose signed version differs from its release is refused", async () => {
  const fixture = await fixtureServer();
  const bundle = await bundleAt("2999-01-01T00:00:00Z");
  fixture.publish({ version: "2999.01.02", bundle });
  await assert.rejects(
    updateData({ cacheDirectory: await scratch("cache"), releasesUrl: fixture.url, ...accepting }),
    /signed bundle says it is version 2999\.01\.01/,
  );
});

for (const [name, withoutHelper] of [
  ["where Node can set the proxy itself", false],
  ["on a Node without setGlobalProxyFromEnv, by running again with NODE_USE_ENV_PROXY", true],
] as const) {
  test(`the CLI update goes through an HTTP proxy when one is configured, ${name}`, async () => {
    const fixture = await fixtureServer();
    const proxied: string[] = [];
    // A real proxy answers both forms: absolute-URI requests (newer Node) and CONNECT tunnels (Node 22 tunnels even http).
    const proxy = http.createServer((request, response) => {
      proxied.push(`request ${request.url ?? ""}`);
      const target = new URL(request.url ?? "");
      const forward = http.request(
        { host: target.hostname, port: target.port, path: target.pathname + target.search, method: request.method },
        (upstream) => {
          response.writeHead(upstream.statusCode ?? 502, upstream.headers);
          upstream.pipe(response);
        },
      );
      request.pipe(forward);
    });
    proxy.on("connect", (request, clientSocket, head) => {
      proxied.push(`connect ${request.url ?? ""}`);
      const [host, port] = (request.url ?? "").split(":");
      const upstream = net.connect(Number(port), host, () => {
        clientSocket.write("HTTP/1.1 200 Connection Established\r\n\r\n");
        upstream.write(head);
        upstream.pipe(clientSocket);
        clientSocket.pipe(upstream);
      });
      upstream.on("error", () => clientSocket.destroy());
      clientSocket.on("error", () => upstream.destroy());
    });
    await new Promise<void>((done) => proxy.listen(0, "127.0.0.1", done));
    servers.push(proxy);
    const bundle = await bundleAt("2999-01-01T00:00:00Z");
    fixture.publish({ version: bundle.manifest.version, bundle, signature: "{}" });
    const cache = await scratch("cache");
    const preload = join(await scratch("preload"), "no-helper.cjs");
    await writeFile(preload, "delete require('node:http').setGlobalProxyFromEnv;\n");
    // Drop every inherited proxy variable (both cases, since Node prefers lowercase): a developer's no_proxy
    // would otherwise bypass the test proxy on 127.0.0.1.
    const inherited = Object.fromEntries(
      Object.entries(process.env).filter(([name]) => !/^(https?|all|no)_proxy$/i.test(name)),
    );
    const env = {
      ...inherited,
      OFFING_DATA_DIR: cache,
      EBB_DATA_DIR: cache,
      EBB_DATA_URL: fixture.url,
      HTTP_PROXY: `http://127.0.0.1:${(proxy.address() as AddressInfo).port}`,
      NO_PROXY: "",
      ...(withoutHelper ? { NODE_OPTIONS: `--require ${preload}` } : {}),
    };
    delete (env as Record<string, unknown>).NODE_USE_ENV_PROXY;
    const failure = await execute(process.execPath, [resolve("dist/src/cli.js"), "data", "update"], { env }).catch(
      (error: { stderr: string; code: number }) => error,
    );
    assert.equal((failure as { code: number }).code, 3);
    assert.match(
      (failure as { stderr: string }).stderr,
      /Refusing data bundle 2999\.01\.01: The signature/,
      "the bundle was fetched, then refused for lack of a signature",
    );
    assert.ok(proxied.length > 0, "the traffic went through the proxy");
    const fixturePort = new URL(fixture.url).port;
    assert.ok(
      proxied.every((entry) => entry.includes(`:${fixturePort}`)),
      `the proxy only carried traffic for the release server: ${proxied.join(", ")}`,
    );
    assert.ok(
      proxied.some((entry) => entry.startsWith("connect ") || entry.includes("/releases")),
      "the release list was fetched through the proxy",
    );
  });
}

test("downloading a specific version stores it for pinning without changing the active data", async () => {
  const fixture = await fixtureServer();
  const cache = await scratch("cache");
  const newest = await bundleAt("2999-06-01T00:00:00Z", stamped("june"));
  const older = await bundleAt("2999-01-01T00:00:00Z", stamped("january"));
  fixture.publish(
    { version: newest.manifest.version, bundle: newest },
    { version: older.manifest.version, bundle: older },
  );

  await updateData({ cacheDirectory: cache, releasesUrl: fixture.url, ...accepting });
  assert.equal(JSON.parse(await readFile(join(cache, "data", "active.json"), "utf8")).version, "2999.06.01");

  const pinned = await updateData({
    cacheDirectory: cache,
    releasesUrl: fixture.url,
    version: "2999.01.01",
    ...accepting,
  });
  assert.equal(pinned.status, "downloaded");
  assert.equal(pinned.to.version, "2999.01.01");
  assert.match(
    renderDataUpdateText(pinned),
    /Downloaded lifecycle data 2999\.01\.01\. It is not active until you pin it: offing scan --data-version 2999\.01\.01/,
  );
  assert.equal(
    JSON.parse(await readFile(join(cache, "data", "active.json"), "utf8")).version,
    "2999.06.01",
    "the pointer did not move",
  );
  assert.deepEqual((await readdir(join(cache, "data"))).sort(), ["2999.01.01", "2999.06.01", "active.json"]);

  await assert.rejects(
    updateData({ cacheDirectory: cache, releasesUrl: fixture.url, version: "2999.03.03", ...accepting }),
    /No signed data release 2999\.03\.03 was found/,
  );
  await assert.rejects(
    updateData({ cacheDirectory: cache, releasesUrl: fixture.url, version: "latest", ...accepting }),
    /not a data version/,
  );
  fixture.publish({ version: older.manifest.version, bundle: older, signature: "{}" });
  await assert.rejects(
    updateData({ cacheDirectory: await scratch("cache"), releasesUrl: fixture.url, version: "2999.01.01" }),
    /Refusing data bundle 2999\.01\.01: The signature/,
  );
});
