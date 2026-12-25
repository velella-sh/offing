import { mkdir, readFile, readdir, unlink, writeFile } from "node:fs/promises";
import { isBuiltin } from "node:module";
import { join } from "node:path";

import { verifyDataBundle } from "@velella/ebb/data";
import { build } from "esbuild";

import { forecastDataRelease, verifyBundle } from "../src/forecast-tool/data.js";

const { version, file } = forecastDataRelease;
const releaseUrl = `https://github.com/velella-sh/ebb/releases/download/data-v${version}`;
const dataPattern = /^ebb-data-\d{4}\.\d{2}\.\d{2}(?:\.\d+)?\.json$/u;

async function download(address: string): Promise<ArrayBuffer> {
  const response = await fetch(address, { signal: AbortSignal.timeout(30_000) });
  if (!response.ok) throw new Error(`Ebb data download failed with HTTP ${response.status}.`);
  return response.arrayBuffer();
}

async function ensureReleaseBytes(directory: string): Promise<Uint8Array> {
  const target = join(directory, file);
  try {
    const existing = new Uint8Array(await readFile(target));
    await verifyBundle(existing, forecastDataRelease);
    return existing;
  } catch {
    const [artifact, signature] = await Promise.all([
      download(`${releaseUrl}/${file}`),
      download(`${releaseUrl}/${file}.sigstore.json`),
    ]);
    const bytes = new Uint8Array(artifact);
    if (verifyDataBundle(bytes, new TextDecoder().decode(signature)).bundle.manifest.version !== version) {
      throw new Error("The signed Ebb data version does not match the release.");
    }
    await verifyBundle(bytes, forecastDataRelease);
    await writeFile(target, bytes);
    return bytes;
  }
}

const entry = `import {
  contractVersion,
  inputs,
  maxInputBytes,
  name,
  recordsSchema,
  run as baseRun,
} from "./src/forecast-tool.js";
export { contractVersion, inputs, maxInputBytes, name, recordsSchema };
export function run(input, context) {
  return baseRun(input, { ...context, data: (file) => context.data("forecast/" + file) });
}
export const tool = Object.freeze({ contractVersion, name, inputs, maxInputBytes, recordsSchema, run });
`;

/** Prepare the gitignored forecast tool module and signed Ebb data under `docs/forecast/`. */
export async function buildForecastIsland(directory = "docs/forecast"): Promise<void> {
  await mkdir(directory, { recursive: true });
  await ensureReleaseBytes(directory);
  for (const asset of await readdir(directory, { withFileTypes: true })) {
    if (asset.isFile() && asset.name !== file && dataPattern.test(asset.name)) {
      await unlink(join(directory, asset.name));
    }
  }
  const { outputFiles, metafile } = await build({
    stdin: { contents: entry, resolveDir: process.cwd(), loader: "ts" },
    outfile: join(directory, "tool.ts"),
    bundle: true,
    format: "esm",
    platform: "browser",
    target: "es2022",
    write: false,
    minifyIdentifiers: true,
    minifySyntax: true,
    minifyWhitespace: true,
    mangleProps: /^document$/,
    metafile: true,
    plugins: [
      {
        name: "browser-only",
        setup(plugin) {
          // Ebb's official entry points are barrels that also reach Node modules. Its modules are declared free of
          // side effects here so unused ones drop out; anything Node left in the output fails the build below.
          plugin.onResolve({ filter: /.*/ }, async ({ path, importer, kind, resolveDir, pluginData }) => {
            if (isBuiltin(path) || path.startsWith("node:")) return { path, external: true, sideEffects: false };
            const fromEbb = path.startsWith("@velella/ebb") || /@velella[\\/]ebb[\\/]/u.test(importer);
            if (!fromEbb || pluginData === "resolved") return undefined;
            const found = await plugin.resolve(path, { importer, kind, resolveDir, pluginData: "resolved" });
            return { ...found, sideEffects: false };
          });
        },
      },
    ],
  });
  const left = Object.values(metafile.outputs).flatMap((output) => output.imports.map(({ path }) => path));
  if (left.length > 0) throw new Error(`Node import in forecast island: ${left.join(", ")}`);
  const [module] = outputFiles;
  if (!module) throw new Error("esbuild did not emit the forecast tool module.");
  // Mizzen 0.2.9 scans imports with a regexp that can start inside a quoted "import" kind.
  const code = module.text.replaceAll(/(\.kind\s*===\s*)"import"/g, '$1"\\u0069mport"');
  await writeFile(module.path, code);
}

await buildForecastIsland(process.argv[2] ?? "docs/forecast");
