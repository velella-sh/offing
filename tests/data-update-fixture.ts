import { copyRegistry } from "./copy-registry.js";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import http from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { after, afterEach } from "node:test";

import { buildDataBundle, serializeDataBundle } from "@velella/ebb/data";
import type { DataBundle } from "@velella/ebb/data";
import { configureActiveData } from "@velella/ebb/data";
import ebbPackage from "@velella/ebb/package.json" with { type: "json" };

const VERSION = ebbPackage.version;

const roots: string[] = [];
export const servers: http.Server[] = [];
export const signer = {
  identity: "https://github.com/velella-sh/ebb/.github/workflows/data-release.yml@refs/tags/data-v2999.01.01",
  issuer: "https://token.actions.githubusercontent.com",
};
export const accepting = { verifySignature: () => signer };

after(async () => {
  await Promise.all(
    servers.map(
      (server) =>
        new Promise((done) => {
          server.close(done);
          server.closeAllConnections();
        }),
    ),
  );
  await Promise.all(roots.map((root) => rm(root, { recursive: true, force: true })));
});
afterEach(() => configureActiveData());

export const scratch = async (name: string) => {
  const directory = await mkdtemp(join(tmpdir(), `offing-${name}-`));
  roots.push(directory);
  return directory;
};

export async function bundleAt(
  createdAt: string,
  mutate: (npm: { rules: Array<Record<string, unknown>> }) => void = () => undefined,
): Promise<DataBundle> {
  const root = await scratch("registry");
  await copyRegistry(root);
  await writeFile(join(root, "package.json"), await readFile(resolve("package.json"), "utf8"));
  const npm = JSON.parse(await readFile(join(root, "registry/npm.json"), "utf8")) as {
    rules: Array<Record<string, unknown>>;
  };
  mutate(npm);
  await writeFile(join(root, "registry/npm.json"), JSON.stringify(npm));
  return buildDataBundle({ root, createdAt, minimumEbbVersion: VERSION });
}

/** Gives each bundle its own content, since bundles with identical data share a content address and are not "newer". */
export const stamped = (stamp: string) => (npm: { rules: Array<Record<string, unknown>> }) => {
  npm.rules[0]!.summary = `${String(npm.rules[0]!.summary)} [${stamp}]`;
};

export const extraRule = (npm: { rules: Array<Record<string, unknown>> }) =>
  npm.rules.push({
    ...structuredClone(npm.rules[0]!),
    id: "npm.package.extra.test-only",
    purl: "pkg:npm/extra",
    "x-npm": { package: "extra" },
  });

interface Published {
  version: string;
  bundle: DataBundle;
  bytes?: string;
  signature?: string;
  withoutSignature?: boolean;
  delta?: string;
  draft?: boolean;
  tag?: string;
}

interface Fixture {
  url: string;
  requests: string[];
  publish(...releases: Published[]): void;
  respond(path: string, status: number, body?: string): void;
}

/** A local stand-in for the GitHub release list and asset downloads. */

export async function fixtureServer(): Promise<Fixture> {
  let releases: Published[] = [];
  const overrides = new Map<string, { status: number; body: string }>();
  const requests: string[] = [];
  const server = http.createServer((request, response) => {
    const path = request.url ?? "";
    requests.push(path);
    const override = overrides.get(path.split("?")[0]!);
    if (override) {
      response.writeHead(override.status).end(override.body);
      return;
    }
    const origin = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
    if (path.startsWith("/releases")) {
      const list = releases.map((release) => ({
        tag_name: release.tag ?? `data-v${release.version}`,
        draft: release.draft ?? false,
        assets: [
          {
            name: `ebb-data-${release.version}.json`,
            browser_download_url: `${origin}/download/${release.version}/bundle`,
          },
          ...(release.delta === undefined
            ? []
            : [
                {
                  name: `ebb-data-${release.version}.delta.json`,
                  browser_download_url: `${origin}/download/${release.version}/delta`,
                },
              ]),
          ...(release.withoutSignature
            ? []
            : [
                {
                  name: `ebb-data-${release.version}.json.sigstore.json`,
                  browser_download_url: `${origin}/download/${release.version}/signature`,
                },
              ]),
        ],
      }));
      response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(list));
      return;
    }
    const match = /^\/download\/([^/]+)\/(bundle|signature|delta)$/.exec(path);
    const release = releases.find((item) => item.version === match?.[1]);
    if (!match || !release) {
      response.writeHead(404).end();
      return;
    }
    response
      .writeHead(200)
      .end(
        match[2] === "bundle"
          ? (release.bytes ?? serializeDataBundle(release.bundle))
          : match[2] === "delta"
            ? release.delta
            : (release.signature ?? "{}"),
      );
  });
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
  servers.push(server);
  const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}/releases`;
  return {
    url,
    requests,
    publish(...next) {
      releases = next;
    },
    respond(path, status, body = "") {
      overrides.set(path, { status, body });
    },
  };
}

export const publishNewest = async (
  fixture: Fixture,
  createdAt = "2999-01-01T00:00:00Z",
  mutate?: Parameters<typeof bundleAt>[1],
) => {
  const bundle = await bundleAt(createdAt, mutate);
  fixture.publish({ version: bundle.manifest.version, bundle });
  return bundle;
};
