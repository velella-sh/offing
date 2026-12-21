// Builds docs/sitemap.xml from the documentation pages and build-time machine files.
//
//   node dist/tools/build-sitemap.js           # writes docs/sitemap.xml
//   node dist/tools/build-sitemap.js --check   # exits 1 when docs/sitemap.xml exists and differs

import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

import { docsPageUrls, renderSitemap } from "./site-urls.js";

export const SITEMAP_PATH = "docs/sitemap.xml";

export async function buildSitemap(root = "."): Promise<string> {
  return renderSitemap(await docsPageUrls(root));
}

export const USAGE = "usage: node dist/tools/build-sitemap.js [--check]";

export async function main(argv: readonly string[] = process.argv.slice(2)): Promise<number> {
  const check = argv.includes("--check");
  if (argv.some((arg) => arg !== "--check")) {
    console.error(USAGE);
    return 2;
  }
  const expected = await buildSitemap();
  if (!expected.includes("<loc>")) {
    console.error("No docs pages found for docs/sitemap.xml.");
    return 1;
  }
  const target = resolve(SITEMAP_PATH);
  if (check) {
    let actual: string | undefined;
    try {
      actual = await readFile(target, "utf8");
    } catch {
      actual = undefined;
    }
    if (actual === undefined) {
      console.log("docs/sitemap.xml is generated at build time and absent; it builds cleanly.");
      return 0;
    }
    if (actual === expected) {
      console.log("docs/sitemap.xml matches the docs pages.");
      return 0;
    }
    console.error("docs/sitemap.xml is out of date. Run `npm run build:sitemap` and commit the result.");
    return 1;
  }
  await writeFile(target, expected);
  console.log(`Wrote ${target}.`);
  return 0;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = await main();
