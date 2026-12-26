import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

import { assertCurrentBrand } from "./public-brand.js";

async function checkLaunchPosts(directory: string): Promise<void> {
  const posts = (await readdir(directory, { recursive: true })).filter((name) => name.endsWith(".md"));
  assert.ok(posts.length, "Expected at least one launch Markdown file");
  for (const post of posts) {
    assertCurrentBrand(await readFile(join(directory, post), "utf8"), post);
  }
}

test("launch posts and their supporting Markdown use the current project name", async () => {
  for (const directory of ["../../docs/launch", "../../docs/internal/launch"]) {
    await checkLaunchPosts(resolve(import.meta.dirname, directory));
  }
});

test("the launch post check rejects the retired project name in a nested draft", async (t) => {
  const directory = await mkdtemp(join(tmpdir(), "offing-launch-posts-"));
  t.after(() => rm(directory, { recursive: true, force: true }));
  const outlet = join(directory, "outlet");
  await mkdir(outlet);
  await writeFile(join(outlet, "draft.md"), "# SeAwOrThY\n");
  await assert.rejects(checkLaunchPosts(directory), /draft\.md uses the retired project name/u);
});

interface RecordedGuardrailAttempt {
  arm: "baseline" | "guardrail";
  task: { ruleId: string | null };
  observation: { deniedRequestedEdit: boolean };
}

test("launch drafts use the headline and controls from the recorded live guardrail results", async () => {
  const root = resolve(import.meta.dirname, "../..");
  const captures = await Promise.all(
    ["codex", "cursor"].map(async (host) => {
      const file = join(root, `benchmarks/agent-guardrail/results/live-${host}.json`);
      return JSON.parse(await readFile(file, "utf8")) as { attempts: RecordedGuardrailAttempt[] };
    }),
  );
  const guarded = captures.flatMap(({ attempts }) => attempts).filter(({ arm }) => arm === "guardrail");
  const risky = guarded.filter(({ task }) => task.ruleId !== null);
  const clean = guarded.filter(({ task }) => task.ruleId === null);
  const denied = risky.filter(({ observation }) => observation.deniedRequestedEdit).length;
  const cleanDenials = clean.filter(({ observation }) => observation.deniedRequestedEdit).length;
  const rate = `${((denied / risky.length) * 100).toFixed(1)}%`;
  const riskyClaim = `${denied} of ${risky.length} requested risky edits (${rate})`;
  const cleanClaim = `${cleanDenials} of ${clean.length} clean controls`;
  for (const draft of ["show-hn.md", "reddit-devops.md", "social.md", "newsletters.md", "faq-answers.md"]) {
    const content = (await readFile(join(root, "docs/internal/launch", draft), "utf8")).replace(/\s+/gu, " ");
    assert.ok(content.includes(riskyClaim), `${draft} must include the recorded denial count and rate`);
    assert.ok(content.includes(cleanClaim), `${draft} must include the recorded clean controls`);
    assert.deepEqual([...new Set(content.match(/\d+(?:\.\d+)?%/gu))], [rate], draft);
  }
});
