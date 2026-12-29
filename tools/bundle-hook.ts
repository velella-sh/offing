// Joins the edit hook into one file: a host starts a new process per edit, and resolving and linking hundreds of
// separate modules cost more than the scan itself. Ebb stays external because it finds its data next to its own files.
import { readFile } from "node:fs/promises";
import { relative, resolve } from "node:path";

import { build, type Plugin } from "esbuild";

import { builtInDetectors } from "../src/detectors/index.js";
import { detectorCode } from "../src/engine/detect.js";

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

// The bundle copies these packages, so it carries their license notices.
const notices = await Promise.all(
  [
    ["smol-toml", "smol-toml", "../LICENSE"],
    ["jsonc-parser", "jsonc-parser/package.json", "LICENSE.md"],
  ].map(async ([name = "", entry = "", file = ""]) => {
    // Resolved from this module, not the working directory: Stryker builds its sandbox before linking node_modules.
    const license = await readFile(new URL(file, import.meta.resolve(entry)), "utf8");
    return name + "\n" + license;
  }),
);

await build({
  entryPoints: ["dist/src/agent-hooks/command.js"],
  outfile,
  bundle: true,
  platform: "node",
  format: "esm",
  // Load the installed YAML parser to avoid shipping the same parser in both the bundle and its dependency.
  external: ["@velella/ebb", "@velella/ebb/*", "yaml"],
  plugins: [keepInPlace],
  // `jsonc-parser` ships a UMD `main` whose relative requires do not survive bundling.
  mainFields: ["module", "main"],
  define: { OFFING_DETECTOR_CODE: JSON.stringify(hashes) },
  // Keeps the release tarball, which adds release-manifest.json, within its size budget.
  minify: true,
  // Bundled CommonJS modules can require Node built-ins.
  banner: {
    js: `/*\n${notices.join("\n")}*/\nimport { createRequire } from "node:module";\nconst require = createRequire(import.meta.url);`,
  },
  logLevel: "warning",
});
