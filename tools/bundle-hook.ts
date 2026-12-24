// Joins the edit hook into one file: a host starts a new process per edit, and resolving and linking hundreds of
// separate modules cost more than the scan itself. Ebb stays external because it finds its data next to its own files.
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, relative, resolve } from "node:path";

import { build, type Plugin } from "esbuild";

import { builtInDetectors } from "../src/detectors/index.js";
import { detectorCode } from "../src/engine/detect.js";
import { required } from "../src/required.js";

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
const hashes = Object.fromEntries(builtInDetectors.map((detector) => [detector.id, detectorCode(detector)]));

// Looked up as an import would be: Stryker's sandbox builds with `node_modules` only in a parent directory.
const { resolve: resolver } = createRequire(import.meta.url);
function licenseText(name: string, file: string): Promise<string> {
  const paths = resolver.paths(name)?.map((directory) => join(directory, name, file));
  return readFile(required(paths?.find(existsSync), `${name} license`), "utf8");
}

// The bundle copies these packages, so it carries their license notices.
const notices = await Promise.all(
  [
    ["yaml", "LICENSE"],
    ["smol-toml", "LICENSE"],
    ["jsonc-parser", "LICENSE.md"],
  ].map(async ([name = "", file = ""]) => name + "\n" + (await licenseText(name, file))),
);

await build({
  entryPoints: ["dist/src/agent-hooks/command.js"],
  outfile,
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["@velella/ebb", "@velella/ebb/*"],
  plugins: [keepInPlace],
  // `jsonc-parser` ships a UMD `main` whose relative requires do not survive bundling.
  mainFields: ["module", "main"],
  define: { OFFING_DETECTOR_CODE: JSON.stringify(hashes) },
  // Keeps the release tarball, which adds release-manifest.json, within its size budget.
  minify: true,
  // `yaml` is CommonJS and requires Node built-ins.
  banner: {
    js: `/*\n${notices.join("\n")}*/\nimport { createRequire } from "node:module";\nconst require = createRequire(import.meta.url);`,
  },
  logLevel: "warning",
});
