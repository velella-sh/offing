import { copyFile, mkdir, readdir, unlink, writeFile } from "node:fs/promises";
import { isBuiltin } from "node:module";
import { join } from "node:path";

import { verifyDataBundle } from "@velella/ebb/verify";
import { build } from "esbuild";

import { forecastDataRelease, verifyBundle } from "../../src/forecast-tool/data.js";
import { checkWebSize } from "../../tools/web-size.js";
import { buildPredictions } from "./predictions.js";

const { version, file } = forecastDataRelease;
const releaseBase = "https://github.com/velella-sh/ebb/releases/download";
const releaseUrl = `${releaseBase}/data-v${version}`;
const source = "web/forecast";

async function download(address: string): Promise<ArrayBuffer> {
  const response = await fetch(address, { signal: AbortSignal.timeout(30_000) });
  if (!response.ok) throw new Error(`Ebb data download failed with HTTP ${response.status}.`);
  return response.arrayBuffer();
}

async function getRelease() {
  const [artifact, signature, sums, sumsSignature] = await Promise.all([
    download(`${releaseUrl}/${file}`),
    download(`${releaseUrl}/${file}.sigstore.json`),
    download(`${releaseUrl}/DATASET-SHA256SUMS`),
    download(`${releaseUrl}/DATASET-SHA256SUMS.sigstore.json`),
  ]);
  const bytes = new Uint8Array(artifact);
  const signatureJson = new TextDecoder().decode(signature);
  if (verifyDataBundle(bytes, signatureJson).bundle.manifest.version !== version) {
    throw new Error("The signed Ebb data version does not match the release.");
  }
  await verifyBundle(bytes, forecastDataRelease);
  const predictions = await buildPredictions(
    { version, bytes, signature: signatureJson },
    new Uint8Array(sums),
    new Uint8Array(sumsSignature),
  );
  return { bytes, predictions };
}

async function buildPage(directory: string): Promise<void> {
  const { bytes, predictions } = await getRelease();
  await build({
    entryPoints: [join(source, "app.ts")],
    outfile: join(directory, "app.js"),
    bundle: true,
    format: "esm",
    platform: "browser",
    target: "es2022",
    minify: true,
    define: { EBB_WEB_PREDICTIONS: JSON.stringify(predictions) },
    plugins: [
      {
        name: "no-node-builtins",
        setup(plugin) {
          plugin.onResolve({ filter: /.*/ }, ({ path }) =>
            isBuiltin(path) || path.startsWith("node:")
              ? { errors: [{ text: `Node import in forecast web: ${path}` }] }
              : undefined,
          );
        },
      },
    ],
  });
  await mkdir(directory, { recursive: true });
  await Promise.all([
    writeFile(join(directory, file), bytes),
    ...["index.html", "style.css"].map((asset) => copyFile(join(source, asset), join(directory, asset))),
  ]);
  const assets = await readdir(directory, { withFileTypes: true });
  for (const asset of assets) {
    if (asset.isFile() && asset.name !== file && /^ebb-data-\d{4}\.\d{2}\.\d{2}(?:\.\d+)?\.json$/u.test(asset.name)) {
      await unlink(join(directory, asset.name));
    }
  }
  await checkWebSize(directory);
}

await buildPage(process.argv[2] ?? "dist/forecast-web");
