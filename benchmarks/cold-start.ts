import { createHash } from "node:crypto";
import { spawn } from "node:child_process";
import { chmod, copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { pipeline } from "node:stream/promises";
import { createReadStream, createWriteStream } from "node:fs";

const fixture = fileURLToPath(new URL("../tests/fixtures/smoke/package.json.fixture", import.meta.url));
const windows = process.platform === "win32";
const npm = windows ? [process.execPath, join(process.execPath, "../node_modules/npm/bin/npm-cli.js")] : ["npm"];
const scan = ["scan", ".", "--json", "--no-cache"];

interface Measurement {
  elapsedMs: number;
  firstOutputMs: number | undefined;
  stdout: string;
}

function measure([program, ...args]: string[], cwd: string, env = process.env) {
  if (!program) throw new Error("Missing benchmark command");
  const start = performance.now();
  return new Promise<Measurement>((resolveRun, reject) => {
    const child = spawn(program, args, { cwd, env, timeout: 120_000 });
    let firstOutputMs: number | undefined;
    let stdout = "";
    let stderr = "";
    child.stdout.setEncoding("utf8").on("data", (chunk) => {
      firstOutputMs ??= performance.now() - start;
      stdout += chunk;
    });
    child.stderr.setEncoding("utf8").on("data", (chunk) => {
      stderr += chunk;
    });
    child.on("error", reject);
    child.on("close", (code) => {
      if (code !== 0) reject(new Error(`${program} ${args.join(" ")}: ${code}\n${stderr}`));
      else resolveRun({ elapsedMs: performance.now() - start, firstOutputMs, stdout });
    });
  });
}

function findingTime(result: Measurement) {
  const { findings, schemaVersion } = JSON.parse(result.stdout);
  if (
    result.firstOutputMs === undefined ||
    schemaVersion !== "offing.scan.v1" ||
    !findings.some(({ ruleId }: { ruleId: string }) => ruleId === "npm.package.request.deprecated")
  ) {
    throw new Error("Smoke scan did not report the expected npm finding");
  }
  return result.firstOutputMs;
}

async function npmSample(spec: string, cwd: string, workspace: string) {
  const env = {
    ...process.env,
    npm_config_cache: join(workspace, "cache"),
    npm_config_registry: "https://registry.npmjs.org/",
  };
  const staging = join(workspace, "staging");
  await mkdir(staging);
  await writeFile(join(staging, "package.json"), '{"private":true}\n');
  const download = await measure([...npm, "pack", "--json", spec], staging, env);
  const [{ filename, integrity }] = JSON.parse(download.stdout);
  const install = await measure(
    [...npm, "install", "--ignore-scripts", "--no-audit", "--no-fund", join(staging, filename)],
    staging,
    env,
  );
  const installed = join(staging, "node_modules/@velella/offing");
  const manifest = JSON.parse(await readFile(join(installed, "package.json"), "utf8"));
  const command = [process.execPath, join(installed, manifest.bin.offing)];
  const firstOutputMs = findingTime(await measure([...command, ...scan], cwd));
  const cold = await measure([...npm, "exec", "--yes", "--package", spec, "--", "offing", ...scan], cwd, {
    ...env,
    npm_config_cache: join(workspace, "exec-cache"),
    npm_config_ignore_scripts: "true",
  });
  const data = await measure([...command, "data", "status", "--json"], cwd);
  const { version: ebbVersion } = JSON.parse(data.stdout);
  if (typeof ebbVersion !== "string") throw new Error("Missing Ebb data version");
  const repository = process.env.OFFING_PERF_REPOSITORY;
  const repositoryScan = repository ? await measureRepository(command, repository, cwd) : undefined;
  return {
    repositoryScan,
    downloadMs: download.elapsedMs,
    installMs: install.elapsedMs,
    firstOutputMs,
    coldFirstOutputMs: findingTime(cold),
    integrity,
    ebbVersion,
  };
}

async function measureRepository(command: string[], repository: string, cwd: string) {
  const rss = join(cwd, "peak-rss-kib");
  const result = await measure(
    ["/usr/bin/time", "-f", "%M", "-o", rss, ...command, "scan", repository, "--json", "--no-cache"],
    cwd,
  );
  const { findings } = JSON.parse(result.stdout);
  const peakRssMiB = Number(await readFile(rss, "utf8")) / 1024;
  if (!Number.isFinite(peakRssMiB) || peakRssMiB <= 0 || !findings.length)
    throw new Error("Invalid repository benchmark result");
  return { wallMs: result.elapsedMs, peakRssMiB, findings: findings.length };
}

async function binarySample(source: string, cwd: string, workspace: string) {
  const executable = join(workspace, windows ? "offing.exe" : "offing");
  const start = performance.now();
  let downloadMs = null;
  const staging = join(workspace, "download");
  if (source.startsWith("https://")) {
    const response = await fetch(source, { signal: AbortSignal.timeout(120_000) });
    if (!response.ok || !response.body) throw new Error(`Binary download failed: ${response.status}`);
    await pipeline(response.body, createWriteStream(staging));
    downloadMs = performance.now() - start;
  }
  const installStart = performance.now();
  await copyFile(downloadMs === null ? source : staging, executable);
  await chmod(executable, 0o755);
  const installMs = performance.now() - installStart;
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(executable)) hash.update(chunk);
  return {
    sha256: hash.digest("hex"),
    downloadMs,
    installMs,
    firstOutputMs: findingTime(
      await measure([executable, ...scan], cwd, { ...process.env, OFFING_SEA_CACHE: join(workspace, "sea-cache") }),
    ),
  };
}

async function dockerSample(source: string, cwd: string) {
  const local = source.endsWith(".tar");
  const prep = await measure(local ? ["docker", "load", "-i", source] : ["docker", "pull", source], cwd);
  const image = local ? "offing-performance:candidate" : source;
  const metadata = await measure(["docker", "image", "inspect", "--format", "{{json .}}", image], cwd);
  const { Id: imageId, RepoDigests: imageDigests } = JSON.parse(metadata.stdout);
  const bind = `type=bind,source=${cwd},target=/workspace,readonly`;
  const container = await measure(["docker", "create", "--network", "none", "--mount", bind, image, ...scan], cwd);
  const id = container.stdout.trim();
  try {
    const firstOutputMs = findingTime(await measure(["docker", "start", "-a", id], cwd));
    return {
      imageId,
      imageDigests,
      pullAndUnpackMs: local ? null : prep.elapsedMs,
      loadMs: local ? prep.elapsedMs : null,
      installMs: container.elapsedMs,
      firstOutputMs,
    };
  } finally {
    await measure(["docker", "rm", id], cwd);
    await measure(["docker", "image", "rm", image], cwd);
  }
}

const methods = { npm: npmSample, binary: binarySample, docker: dockerSample };
const [kind, input, output, limit = "3000"] = process.argv.slice(2);
if (
  (kind !== "npm" && kind !== "binary" && kind !== "docker") ||
  !input ||
  !output ||
  !(Number(limit) > 0) ||
  !Number.isFinite(Number(limit))
) {
  throw new Error(
    "Usage: node benchmarks/cold-start.ts <npm|binary|docker> <source> <report.json> [first-output budget ms]",
  );
}
const source = /^\.{0,2}[/\\]|^[a-z]:[/\\]/i.test(input) ? resolve(input) : input;
const samples: Awaited<ReturnType<(typeof methods)[keyof typeof methods]>>[] = [];
for (let index = 0; index < 3; index++) {
  const workspace = await mkdtemp(join(tmpdir(), "offing-cold-"));
  const cwd = join(workspace, "fixture");
  try {
    await mkdir(cwd, { mode: 0o755 });
    await copyFile(fixture, join(cwd, "package.json"));
    samples.push(await methods[kind](source, cwd, workspace));
  } finally {
    await rm(workspace, { recursive: true, force: true });
  }
}
const timings = new Map<string, number[]>();
for (const sample of samples) {
  for (const [key, value] of Object.entries(sample)) {
    if (typeof value !== "number") continue;
    const values = timings.get(key) ?? [];
    values.push(value);
    timings.set(key, values);
  }
}
const medianMs: Record<string, number> = {};
for (const [key, values] of timings) {
  const median = values.sort((a, b) => a - b)[1];
  if (median === undefined) throw new Error(`Missing samples for ${key}`);
  medianMs[key] = median;
}
if (medianMs.firstOutputMs === undefined) throw new Error("Missing first output timing");
const repoSamples = samples.flatMap((sample) =>
  "repositoryScan" in sample && sample.repositoryScan ? [sample.repositoryScan] : [],
);
const repositoryBudget = { wallMs: 5000, peakRssMiB: 768 };
const report = {
  kind,
  input,
  repositoryBudget: repoSamples.length ? repositoryBudget : undefined,
  platform: process.platform,
  arch: process.arch,
  node: process.version,
  ref: process.env.GITHUB_SHA,
  runId: process.env.GITHUB_RUN_ID,
  samples,
  medianMs,
  firstOutputBudgetMs: Number(limit),
  npmColdFirstOutputBudgetMs: kind === "npm" ? (windows ? 90_000 : 30_000) : undefined,
};
const json = `${JSON.stringify(report, null, 2)}\n`;
await writeFile(output, json);
console.log(json);
if (medianMs.firstOutputMs > Number(limit)) {
  console.error(`Median first output ${medianMs.firstOutputMs.toFixed(1)} ms exceeded ${limit} ms`);
  process.exitCode = 1;
}
if (
  repoSamples.some(
    ({ wallMs, peakRssMiB }) => wallMs > repositoryBudget.wallMs || peakRssMiB > repositoryBudget.peakRssMiB,
  )
) {
  console.error("Pinned repository exceeded the wall time or peak RSS budget");
  process.exitCode = 1;
}
if (
  report.npmColdFirstOutputBudgetMs !== undefined &&
  medianMs.coldFirstOutputMs !== undefined &&
  medianMs.coldFirstOutputMs > report.npmColdFirstOutputBudgetMs
) {
  console.error(
    `Median cold npm first output ${medianMs.coldFirstOutputMs.toFixed(1)} ms exceeded ${report.npmColdFirstOutputBudgetMs} ms`,
  );
  process.exitCode = 1;
}
