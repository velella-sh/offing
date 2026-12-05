import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import { join, resolve, sep } from "node:path";
import { test } from "node:test";

import { SITE_URL } from "../tools/site-urls.js";
import { assertCurrentBrand } from "./public-brand.js";

const root = resolve(import.meta.dirname, "../..");

test("the README and documentation use the current project name", async () => {
  const docs = join(root, "docs");
  const files = (await readdir(docs, { recursive: true })).filter(
    (name) => name.endsWith(".md") && !name.startsWith("launch" + sep),
  );
  for (const file of [join(root, "README.md"), ...files.map((name) => join(docs, name))]) {
    assertCurrentBrand(await readFile(file, "utf8"), file);
  }
});

function isEvidenceLink(target: string): boolean {
  if (!target.startsWith(`${SITE_URL}/`)) return false;
  const page = target.slice(SITE_URL.length).split("#", 1)[0];
  return (
    /^\/(?:dashboard|compare)(?:\/[a-z0-9-]+)?\/$/u.test(page ?? "") ||
    /^\/leaderboard\/result-[a-f0-9]{16}\/$/u.test(page ?? "") ||
    ["/COMPARISON/", "/leaderboard/", "/fix-evals/", "/reports/state-of-eol-2027/"].includes(page ?? "")
  );
}

function unsourcedNumbers(markdown: string): string[] {
  const prose = markdown
    .replace(/^(```+|~~~+)[^\n]*\n[\s\S]*?^\1[ \t]*$/gmu, " ")
    .replace(/<!--[^]*?-->|<[^<>\n]*>|`[^`\n]*`/gu, " ")
    .replace(/!?\[([^\]]*)\]\(([^\s)]+)\)/gu, (link: string, label: string, target: string) =>
      link.startsWith("!") || isEvidenceLink(target) ? " " : label,
    )
    .replace(/^\s*\d+[.)]\s+/gmu, " ")
    .replace(/\b(?:Node\.js \d+(?:\s+to\s+\d+)?|(?:Apache License|CC BY) \d+\.\d+)\b/gu, " ");
  return prose.split("\n").filter((line) => /\b\d/u.test(line));
}

test("the README links its quantitative claims directly to published evidence", async () => {
  const readme = await readFile(join(root, "README.md"), "utf8");
  assert.deepEqual(unsourcedNumbers(readme), [], "link each measured figure to the page that reports it");
});

test("README claim checks distinguish evidence links from nearby links and literal examples", () => {
  const claim = "The blind set found 2,807 comparable pairs in agreement";
  const source = `${SITE_URL}/compare/#measured-results`;
  const leaderboardClaim = "The cohort found a stale choice in 1 of 5 scored outputs";
  const leaderboardRow = `${SITE_URL}/leaderboard/result-0123456789abcdef/`;
  const examples =
    "Run Node.js 22 with `offing check pkg:npm/request@2.88.2 --horizon 90`.\n```sh\nnode --version 22\n```";
  assert.deepEqual(unsourcedNumbers(`${examples}\n[${claim}](${source}).`), []);
  assert.deepEqual(unsourcedNumbers(`[${leaderboardClaim}](${leaderboardRow}).`), []);
  assert.equal(unsourcedNumbers(`[${leaderboardClaim}](${SITE_URL}/leaderboard/other/).`).length, 1);
  assert.equal(unsourcedNumbers(`${claim}. [Measured results](${source}).`).length, 1);
  assert.equal(unsourcedNumbers(`[${claim}](${SITE_URL}/QUICKSTART/).`).length, 1);
  assert.equal(unsourcedNumbers(`[${claim}](https://example.com/offing/compare/).`).length, 1);
});
