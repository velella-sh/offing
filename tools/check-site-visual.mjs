// Checks the built documentation site against Lateen's rules: presets and theme options only (checkSitePolicy),
// then the home and a comparison page at three widths in both themes, with no unstyled element.
// Usage: node tools/check-site-visual.mjs <docs dir> <built site dir> <shots dir> <site-tools dir>
import { execFileSync } from "node:child_process";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [docs, site, shots, tools] = process.argv.slice(2).map((p) => resolve(p));
// Lateen ships its checks as TypeScript, which Node cannot load from node_modules: bundle them once.
const bundle = join(tools, "lateen-visual.mjs");
execFileSync(
  "node_modules/.bin/esbuild",
  [
    join(tools, "node_modules/@velella/lateen/visual/index.ts"),
    "--bundle",
    "--platform=node",
    "--format=esm",
    "--external:playwright",
    `--outfile=${bundle}`,
    "--log-level=error",
  ],
  { stdio: "inherit" },
);
const { capture, checkSitePolicy, findUnstyled, launchChromium, newVisualContext, startServer } = await import(
  pathToFileURL(bundle).href
);

const policy = checkSitePolicy(docs);
console.log(policy.lines.join("\n"));

const pages = { home: "/offing/", comparison: "/offing/compare/renovate/" };
const widths = { desktop: 1280, tablet: 768, mobile: 390 };
const findings = [];
const server = await startServer(site, "/offing");
const browser = await launchChromium();
try {
  for (const [width, w] of Object.entries(widths)) {
    for (const theme of ["light", "dark"]) {
      const context = await newVisualContext(browser, server.url, { width: w, height: 900 });
      for (const [name, path] of Object.entries(pages)) {
        const page = await context.newPage();
        await capture(page, server.url + path, join(shots, `${name}-${width}-${theme}.png`), { theme });
        if (theme === "light")
          for (const f of await findUnstyled(page)) findings.push(`${path} at ${w}px: ${f.rule} ${f.selector}`);
      }
      await context.close();
    }
  }
} finally {
  await browser.close();
  await server.close();
}
if (findings.length > 0) console.log(findings.join("\n"));
process.exit(policy.ok && findings.length === 0 ? 0 : 1);
