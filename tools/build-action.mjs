import { chmod, mkdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

import ncc from "@vercel/ncc";

const directory = process.argv[2] ?? "dist/action";
// Preserve Ebb's asynchronous ESM imports. Limit asset relocation to dependencies so paths into scanned repositories
// still resolve at runtime. Offing's own runtime assets are copied by copy-ebb-data.mjs.
const { code, assets } = await ncc(resolve("dist/src/action.js"), {
  minify: true,
  filterAssetBase: resolve("node_modules"),
});
await mkdir(directory, { recursive: true });
const entry = join(directory, "index.js");
await writeFile(entry, code);
await chmod(entry, 0o755);
await Promise.all(
  Object.entries(assets).map(async ([name, { source, permissions }]) => {
    const path = join(directory, name);
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, source, { mode: permissions });
  }),
);
