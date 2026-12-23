// Joins the edit hook into one file: a host starts a new process per edit, and resolving and linking hundreds of
// separate modules cost more than the scan itself. Ebb stays external because it finds its data next to its own files.
import { readFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";

import { build, type Plugin } from "esbuild";

const outfile = resolve("dist/src/agent-hooks/bundle.js");

// Loads its vendored runtime and queries relative to its own URL, so it must stay where `tsc` put it.
const keepInPlace: Plugin = {
  name: "keep-in-place",
  setup(context) {
    context.onResolve({ filter: /\/tree-sitter\.js$/ }, (args) => {
      const target = relative(resolve(outfile, ".."), resolve(args.resolveDir, args.path)).replaceAll("\\", "/");
      return { path: target, external: true };
    });
  },
};

// The scan cache is keyed by each detector's source text, which bundling rewrites. The hook must share that cache.
const load = async <T>(file: string): Promise<T> => (await import(pathToFileURL(resolve("dist/src", file)).href)) as T;
const { builtInDetectors } = await load<typeof import("../src/detectors/index.js")>("detectors/index.js");
const { detectorCode } = await load<typeof import("../src/engine/detect.js")>("engine/detect.js");
const hashes = Object.fromEntries(builtInDetectors.map((detector) => [detector.id, detectorCode(detector)]));

// The bundle copies these two packages, so it carries their license notices.
const notices = await Promise.all(
  ["yaml", "smol-toml"].map(async (name) => `${name}\n${await readFile(join("node_modules", name, "LICENSE"), "utf8")}`),
);

await build({
  entryPoints: ["dist/src/agent-hooks/command.js"],
  outfile,
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["@velella/ebb", "@velella/ebb/*"],
  plugins: [keepInPlace],
  define: { OFFING_DETECTOR_CODE: JSON.stringify(hashes) },
  // Keeps the published package within its size budget; identifiers stay readable in stack traces.
  minifyWhitespace: true,
  minifySyntax: true,
  // `yaml` is CommonJS and requires Node built-ins.
  banner: {
    js: `/*\n${notices.join("\n")}*/\nimport { createRequire } from "node:module";\nconst require = createRequire(import.meta.url);`,
  },
  logLevel: "warning",
});
