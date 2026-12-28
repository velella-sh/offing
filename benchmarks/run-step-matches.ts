/**
 * Lists every command that the `run` script patterns extract, for manual review. Two inputs:
 * the cached corpus checkouts (`OFFING_CORPUS_CACHE=~/.cache/offing-corpus node dist/benchmarks/run-step-matches.js`),
 * or, with `--sample`, the pinned public workflow files of `run-step-sample.json`, fetched from GitHub.
 */
import { mkdir, mkdtemp, readdir, readFile, stat, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { loadImageRules } from "../src/detectors/container/image-lifecycle.js";
import { shellCommands } from "../src/detectors/github-actions-run-commands.js";
import { commandVersions, dockerImage, judgeRunSteps } from "../src/detectors/github-actions-run-steps.js";
import { workflowRunScripts } from "../src/detectors/github-actions-workflow-commands.js";
import type { DetectorFinding } from "../src/sdk.js";
import { loadPublicCorpus } from "./public-corpus.js";

const imageRules = await loadImageRules();

/** Prints every extracted command and the findings of one repository's workflows. */
async function report(repository: string, root: string): Promise<{ workflows: number; scripts: number }> {
  const directory = join(root, ".github", "workflows");
  const files = (await readdir(directory).catch(() => [])).filter((name) => /\.ya?ml$/i.test(name)).sort();
  const totals = { workflows: files.length, scripts: 0 };
  for (const file of files) {
    const path = `.github/workflows/${file}`;
    const contents = await readFile(join(root, path), "utf8");
    const findings: DetectorFinding[] = [];
    await judgeRunSteps(contents, path, imageRules, findings, []);
    for (const run of workflowRunScripts(contents)) {
      totals.scripts += 1;
      for (const { words, line } of shellCommands(run.script)) {
        const image = dockerImage(words);
        const values = [...commandVersions(words).map(({ value }) => value), ...(image ? [image] : [])];
        for (const value of values) {
          console.log(JSON.stringify({ repository, path, runLine: run.line, scriptLine: line, value, words }));
        }
      }
    }
    for (const { ruleId, location } of findings) {
      console.log(JSON.stringify({ repository, finding: ruleId, path, line: location.line }));
    }
  }
  return totals;
}

async function corpusRoots(): Promise<Array<[string, string]>> {
  const cache = process.env.OFFING_CORPUS_CACHE;
  if (!cache) throw new Error("Set OFFING_CORPUS_CACHE, for example ~/.cache/offing-corpus.");
  const { repositories } = await loadPublicCorpus();
  return repositories.map(({ repository, commit }) => [
    repository,
    join(cache, `${repository.replace("/", "__")}@${commit}`),
  ]);
}

/** Downloads the pinned workflow files of `run-step-sample.json` into a temporary directory. */
async function sampleRoots(): Promise<Array<[string, string]>> {
  const urls = JSON.parse(await readFile("benchmarks/run-step-sample.json", "utf8")) as string[];
  const base = await mkdtemp(join(tmpdir(), "offing-run-steps-"));
  const roots = new Map<string, string>();
  for (const [index, url] of urls.entries()) {
    const [, repository = "", commit = "", path = ""] =
      /github\.com\/([\w.-]+\/[\w.-]+)\/blob\/([0-9a-f]{40})\/(\.github\/workflows\/[^/]+)$/.exec(url) ?? [];
    if (!path) continue;
    const response = await fetch(`https://raw.githubusercontent.com/${repository}/${commit}/${path}`);
    if (!response.ok) throw new Error(`${url}: HTTP ${response.status}`);
    const root = join(base, String(index));
    await mkdir(join(root, ".github", "workflows"), { recursive: true });
    await writeFile(join(root, decodeURIComponent(path)), await response.text());
    roots.set(root, repository);
  }
  return [...roots].map(([root, repository]) => [repository, root]);
}

const totals = { repositories: 0, missing: 0, workflows: 0, scripts: 0 };
for (const [repository, root] of await (process.argv.includes("--sample") ? sampleRoots() : corpusRoots())) {
  if (!(await stat(root).catch(() => undefined))) {
    totals.missing += 1;
    continue;
  }
  totals.repositories += 1;
  const { workflows, scripts } = await report(repository, root);
  totals.workflows += workflows;
  totals.scripts += scripts;
}
console.log(JSON.stringify(totals));
