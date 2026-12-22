// Runs the five pinned CI platform templates against a candidate or a published Offing release and
// records whether each run was real or simulated. Called by `.github/workflows/ci-platforms.yml`.
//
//   node .github/scripts/acc-ci-platforms.ts --check --version X.Y.Z
//   node .github/scripts/acc-ci-platforms.ts --platform all --version X.Y.Z --source candidate|published \
//     --cli <cli.js> --action-bundle <index.js> --image ghcr.io/velella-sh/offing:X.Y.Z \
//     [--release-tag vX.Y.Z --release-sha <commit>] [--evidence <file>]

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve, sep } from "node:path";
import { parse, parseAllDocuments } from "yaml";

const platforms = ["github", "gitlab", "bitbucket", "azure", "jenkins"] as const;
type Platform = (typeof platforms)[number];
type Source = "candidate" | "published";

interface Options {
  check: boolean;
  platform: Platform | "all";
  version: string;
  source: Source;
  cli: string;
  actionBundle: string;
  image: string;
  releaseTag: string;
  releaseSha: string;
  evidence?: string;
}

interface EvidenceRow {
  platform: Platform;
  mode: "real" | "simulated";
  runner: string;
  template: string;
  artifact: string;
  dataVersion: string;
  passed: boolean;
}

const TEMPLATE_FILES: Record<Platform, string> = {
  github: "templates/workflows/offing.yml",
  gitlab: "templates/offing.yml",
  bitbucket: "integrations/bitbucket/bitbucket-pipelines.yml",
  azure: "integrations/azure-pipelines/offing.yml",
  jenkins: "integrations/jenkins/Jenkinsfile",
};

const RUNNERS: Record<Platform, string> = {
  github: "ubuntu-latest (GitHub Actions)",
  gitlab: "node:24-trixie-slim container (GitLab job image)",
  bitbucket: "docker:27-cli container with Docker service (Bitbucket step image)",
  azure: "ubuntu-latest with Docker (Azure hosted Ubuntu)",
  jenkins: "ubuntu-latest with Docker (Jenkins agent)",
};

function parseOptions(argv: readonly string[]): Options {
  let check = false;
  let platform: Platform | "all" = "all";
  const values = new Map<string, string>();
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index]!;
    if (arg === "--check") {
      check = true;
      continue;
    }
    const value = argv[index + 1];
    assert.ok(arg.startsWith("--") && value !== undefined, `invalid argument ${arg}`);
    if (arg === "--platform") {
      const wanted = value!;
      assert.ok(wanted === "all" || (platforms as readonly string[]).includes(wanted), `unknown platform ${wanted}`);
      platform = wanted as Platform | "all";
    } else {
      values.set(arg, value!);
    }
    index += 1;
  }
  const known = new Set([
    "--version",
    "--source",
    "--evidence",
    "--release-tag",
    "--release-sha",
    "--cli",
    "--action-bundle",
    "--image",
  ]);
  for (const flag of values.keys()) assert.ok(known.has(flag), `unknown argument ${flag}`);
  const version = values.get("--version");
  assert.ok(version, "--version is required");
  const source = values.get("--source") ?? "candidate";
  assert.ok(source === "candidate" || source === "published", `unknown source ${source}`);
  const evidence = values.get("--evidence");
  const releaseTag = values.get("--release-tag") ?? "";
  const releaseSha = values.get("--release-sha") ?? "";
  if (releaseTag) assert.match(releaseTag, /^v\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/, `invalid release tag ${releaseTag}`);
  if (releaseSha) assert.match(releaseSha, /^[0-9a-f]{40}$/, "invalid --release-sha");
  return {
    check,
    platform,
    version,
    source,
    cli: values.get("--cli") ?? "",
    actionBundle: values.get("--action-bundle") ?? "",
    image: values.get("--image") ?? `ghcr.io/velella-sh/offing:${version}`,
    releaseTag,
    releaseSha,
    ...(evidence === undefined ? {} : { evidence }),
  };
}

function asRecord(value: unknown): Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value) ? (value as Record<string, unknown>) : {};
}

function checkTemplates(version: string): void {
  const files = Object.values(TEMPLATE_FILES);
  for (const file of files) assert.ok(existsSync(file), `missing template ${file}`);
  const github = readFileSync(TEMPLATE_FILES.github, "utf8");
  assert.ok(github.includes(`velella-sh/offing@v${version}`), "the GitHub template pins the release version");
  assert.match(github, /fail-on-eol/);
  assert.match(github, /fail-within/);
  assert.match(github, /image:/);
  const [spec, body] = parseAllDocuments(readFileSync(TEMPLATE_FILES.gitlab, "utf8"));
  const inputs = asRecord(asRecord(spec!.toJS()).spec).inputs as Record<string, { default?: unknown }>;
  assert.equal(String(asRecord(inputs.version).default), version);
  for (const name of ["fail_on_eol", "fail_within", "scan_image"]) assert.ok(name in inputs, name);
  const gitlabScript = (asRecord(asRecord(body!.toJS()).offing).script as string[]).join("\n");
  for (const flag of ["--fail-on", "--fail-on-eol", "--fail-within", "--image"]) assert.ok(gitlabScript.includes(flag), flag);

  const azureText = readFileSync(TEMPLATE_FILES.azure, "utf8");
  const azure = parse(azureText) as { parameters: Array<{ name: string; default?: unknown }> };
  assert.equal(String(azure.parameters.find((parameter) => parameter.name === "version")?.default), version);
  for (const flag of ["--fail-on", "--fail-on-eol", "--fail-within", "--image"]) assert.ok(azureText.includes(flag), flag);
  for (const platform of ["bitbucket", "jenkins"] as const) {
    const text = readFileSync(TEMPLATE_FILES[platform], "utf8");
    assert.ok(text.includes(`ghcr.io/velella-sh/offing:${version}`), `${platform} image pin`);
    for (const flag of ["--fail-on", "--fail-on-eol", "--fail-within", "--image"]) assert.ok(text.includes(flag), flag);
  }
  const patterns = JSON.parse(readFileSync("integrations/detection-patterns.json", "utf8")) as {
    patterns: Array<{ regex: string }>;
  };
  for (const file of files) {
    const text = readFileSync(file, "utf8");
    assert.ok(patterns.patterns.some(({ regex }) => new RegExp(regex).test(text)), `${file} matches a pattern`);
  }
  console.log(`ci-platforms check: all five templates are pinned to ${version}`);
}

function runDocker(args: readonly string[], cwd: string, env: NodeJS.ProcessEnv): string {
  const result = spawnSync("docker", args, { cwd, env, encoding: "utf8", maxBuffer: 16 * 1024 ** 3 });
  assert.ifError(result.error);
  assert.equal(result.status, 0, `docker ${args.join(" ")}\n${result.stdout}\n${result.stderr}`);
  return result.stdout;
}

function runBash(command: string, cwd: string, env: NodeJS.ProcessEnv): void {
  const result = spawnSync("bash", ["-c", command], { cwd, env, encoding: "utf8", maxBuffer: 16 * 1024 ** 3 });
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${command}\n${result.stdout}\n${result.stderr}`);
}

function readReportDataVersion(path: string): string {
  assert.ok(existsSync(path), `report ${path} was not written`);
  const report = JSON.parse(readFileSync(path, "utf8")) as { schemaVersion?: string; data?: { version?: string } };
  assert.equal(report.schemaVersion, "offing.scan.v1");
  assert.ok(report.data?.version, `report ${path} has no Ebb data version`);
  return report.data.version;
}

function probeDataVersion(cli: string, fixture: string, env: NodeJS.ProcessEnv): string {
  const result = spawnSync(process.execPath, [cli, "scan", fixture, "--json"], { env, encoding: "utf8" });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  const report = JSON.parse(result.stdout) as { data?: { version?: string } };
  assert.ok(report.data?.version, "CLI report has no Ebb data version");
  return report.data.version;
}

function cleanFixture(root: string): string {
  const fixture = join(root, "fixture");
  mkdirSync(fixture, { recursive: true });
  writeFileSync(join(fixture, "package.json"), '{"name":"offing-ci-fixture","private":true}\n');
  return fixture;
}

function npxShim(root: string, cli: string): string {
  const bin = join(root, "bin");
  mkdirSync(bin, { recursive: true });
  const script = join(bin, "npx");
  writeFileSync(
    script,
    `#!/bin/sh\nif [ "$1" = "--yes" ]; then shift; fi\ncase "$1" in @velella/offing@*) shift ;; esac\nexec node ${JSON.stringify(cli)} "$@"\n`,
  );
  chmodSync(script, 0o755);
  return bin;
}

function cliMount(cli: string, root: string): string | undefined {
  const absolute = resolve(cli);
  if (absolute.startsWith(`${resolve(".")}${sep}`) || absolute.startsWith(`${root}${sep}`)) return undefined;
  const marker = `${sep}node_modules${sep}`;
  const index = absolute.indexOf(marker);
  return index === -1 ? dirname(absolute) : absolute.slice(0, index);
}

function runGithub(options: Options, root: string, fixture: string): EvidenceRow {
  assert.ok(options.actionBundle, "--action-bundle is required for GitHub");
  const output = join(root, "github-output");
  const runner = join(root, "runner");
  mkdirSync(runner, { recursive: true });
  writeFileSync(output, "");
  const env = {
    ...process.env,
    GITHUB_WORKSPACE: fixture,
    RUNNER_TEMP: runner,
    GITHUB_OUTPUT: output,
    GITHUB_STEP_SUMMARY: "",
    HOME: root,
    OFFING_DATA_VERSION: "bundled",
    INPUT_PATH: fixture,
    "INPUT_FAIL-ON-SEVERITY": "high",
    "INPUT_FAIL-ON-EOL": "true",
    "INPUT_FAIL-WITHIN": "30",
    "INPUT_UPLOAD-REPORT": "false",
  };
  const result = spawnSync(process.execPath, [resolve(options.actionBundle)], { cwd: fixture, env, encoding: "utf8" });
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
  const report = readFileSync(output, "utf8").match(/^report-path=(.+)$/m)?.[1];
  assert.ok(report, "GitHub Action wrote no report-path output");
  return {
    platform: "github",
    mode: process.env.GITHUB_ACTIONS === "true" ? "real" : "simulated",
    runner: RUNNERS.github,
    template: TEMPLATE_FILES.github,
    artifact: options.actionBundle,
    dataVersion: readReportDataVersion(report),
    passed: true,
  };
}

function runGitlab(options: Options, root: string, fixture: string): EvidenceRow {
  const [spec, body] = parseAllDocuments(readFileSync(TEMPLATE_FILES.gitlab, "utf8"));
  const inputs = asRecord(asRecord(spec!.toJS()).spec).inputs as Record<string, { default?: unknown }>;
  const render = (value: string) =>
    value.replace(/\$\[\[\s*inputs\.(\w+)\s*\]\]/g, (_, name: string) => String(asRecord(inputs[name]).default ?? ""));
  const job = asRecord(asRecord(body!.toJS()).offing);
  const variables = Object.fromEntries(
    Object.entries(asRecord(job.variables)).map(([name, value]) => [name, render(String(value))]),
  );
  const script = render((job.script as string[]).join("\n"));
  const bin = npxShim(root, options.cli);
  const env = {
    ...variables,
    PATH: `${bin}:${process.env.PATH ?? "/usr/bin:/bin"}`,
    HOME: "/tmp",
    OFFING_FAIL_ON_SEVERITY: "high",
    OFFING_FAIL_ON_EOL: "true",
    OFFING_FAIL_WITHIN: "30",
    OFFING_SCAN_IMAGE: "",
  };
  const repo = resolve(".");
  const extra = cliMount(options.cli, root);
  const args = [
    "run", "--rm", "--network", "none",
    "-v", `${repo}:${repo}:ro`,
    "-v", `${root}:${root}`,
    ...(extra === undefined ? [] : ["-v", `${extra}:${extra}:ro`]),
    "-w", fixture,
    ...Object.entries(env).flatMap(([name, value]) => ["-e", `${name}=${value}`]),
    "node:24-trixie-slim",
    "sh", "-c", script,
  ];
  runDocker(args, fixture, process.env);
  const version = readReportDataVersion(join(fixture, "offing-report.json"));
  return {
    platform: "gitlab",
    mode: "simulated",
    runner: RUNNERS.gitlab,
    template: TEMPLATE_FILES.gitlab,
    artifact: `npm @velella/offing@${options.version}`,
    dataVersion: version,
    passed: true,
  };
}

function runBitbucket(options: Options, root: string, fixture: string): EvidenceRow {
  const config = parse(readFileSync(TEMPLATE_FILES.bitbucket, "utf8")) as {
    pipelines: { default: Array<{ step: { script: string[] } }> };
  };
  const script = config.pipelines.default[0]!.step.script[0]!;
  const output = join(root, "bitbucket-output");
  mkdirSync(output, { recursive: true });
  const repo = resolve(".");
  const args = [
    "run", "--rm",
    "-v", "/var/run/docker.sock:/var/run/docker.sock",
    "-v", `${repo}:${repo}:ro`,
    "-v", `${root}:${root}`,
    "-w", output,
    "-e", "HOME=/tmp",
    "-e", `BITBUCKET_CLONE_DIR=${fixture}`,
    "-e", "OFFING_FAIL_ON_EOL=true",
    "-e", "OFFING_FAIL_WITHIN=30",
    "-e", "OFFING_SCAN_IMAGE=",
    "docker:27-cli",
    "sh", "-c", script,
  ];
  runDocker(args, output, process.env);
  const version = readReportDataVersion(join(output, "offing-report.json"));
  return {
    platform: "bitbucket",
    mode: "simulated",
    runner: RUNNERS.bitbucket,
    template: TEMPLATE_FILES.bitbucket,
    artifact: options.image,
    dataVersion: version,
    passed: true,
  };
}

function renderAzure(fixture: string, version: string): { script: string; env: NodeJS.ProcessEnv } {
  const config = parse(readFileSync(TEMPLATE_FILES.azure, "utf8")) as {
    parameters: Array<{ name: string; default?: unknown }>;
    steps: Array<{ bash?: string; env?: Record<string, string> }>;
  };
  const defaults = Object.fromEntries(config.parameters.map((parameter) => [parameter.name, String(parameter.default ?? "")]));
  const step = config.steps.find((entry) => entry.bash)!;
  const value = (name: string) =>
    step.env![name]!
      .replace(/\$\{\{\s*parameters\.(\w+)\s*\}\}/g, (_, parameter: string) => defaults[parameter] ?? "")
      .replaceAll("$(Build.SourcesDirectory)", fixture);
  const env: NodeJS.ProcessEnv = { ...process.env, HOME: fixture };
  for (const name of Object.keys(step.env!)) env[name] = value(name);
  env.OFFING_FAIL_ON_EOL = "True";
  env.OFFING_FAIL_WITHIN = "30";
  env.OFFING_SCAN_IMAGE = "";
  env.OFFING_VERSION = version;
  return { script: step.bash!, env };
}

function runAzure(options: Options, root: string, fixture: string): EvidenceRow {
  const output = join(root, "azure-output");
  mkdirSync(output, { recursive: true });
  const { script, env } = renderAzure(fixture, options.version);
  runBash(script, output, env);
  assert.ok(existsSync(join(output, "offing-junit.xml")), "Azure template wrote no JUnit report");
  return {
    platform: "azure",
    mode: "simulated",
    runner: RUNNERS.azure,
    template: TEMPLATE_FILES.azure,
    artifact: options.image,
    dataVersion: probeDataVersion(options.cli, fixture, env),
    passed: true,
  };
}

function runJenkins(options: Options, root: string, fixture: string): EvidenceRow {
  const text = readFileSync(TEMPLATE_FILES.jenkins, "utf8");
  const script = text.match(/sh '''([\s\S]*?)'''/)?.[1];
  assert.ok(script, "Jenkinsfile has no sh script");
  const output = join(root, "jenkins-output");
  mkdirSync(output, { recursive: true });
  const env: NodeJS.ProcessEnv = {
    ...process.env,
    HOME: root,
    WORKSPACE: fixture,
    OFFING_PATH: ".",
    OFFING_FAIL_ON: "high",
    OFFING_FAIL_ON_EOL: "true",
    OFFING_FAIL_WITHIN: "30",
    OFFING_SCAN_IMAGE: "",
  };
  runBash(script!, output, env);
  assert.ok(existsSync(join(output, "offing-report.xml")), "Jenkins template wrote no JUnit report");
  return {
    platform: "jenkins",
    mode: "simulated",
    runner: RUNNERS.jenkins,
    template: TEMPLATE_FILES.jenkins,
    artifact: options.image,
    dataVersion: probeDataVersion(options.cli, fixture, env),
    passed: true,
  };
}

const RUNNERS_BY_PLATFORM: Record<Platform, (options: Options, root: string, fixture: string) => EvidenceRow> = {
  github: runGithub,
  gitlab: runGitlab,
  bitbucket: runBitbucket,
  azure: runAzure,
  jenkins: runJenkins,
};

function main(): void {
  const options = parseOptions(process.argv.slice(2));
  if (options.check) {
    checkTemplates(options.version);
    return;
  }
  assert.ok(existsSync(options.cli), `missing CLI ${options.cli}`);
  const root = mkdtempSync(join(realpathSync(tmpdir()), "offing-ci-platforms-"));
  try {
    const fixture = cleanFixture(root);
    const selected = options.platform === "all" ? [...platforms] : [options.platform];
    const rows = selected.map((platform) => RUNNERS_BY_PLATFORM[platform](options, root, fixture));
    for (const row of rows) {
      console.log(
        `| ${row.platform} | ${row.mode} | ${row.runner} | ${row.template} | ${row.artifact} | ${row.dataVersion} | passed |`,
      );
    }
    if (options.evidence) {
      writeFileSync(
        options.evidence,
        `${JSON.stringify(
          {
            schemaVersion: "offing.ci-platforms-evidence.v1",
            version: options.version,
            source: options.source,
            releaseTag: options.releaseTag || null,
            releaseSha: options.releaseSha || null,
            commit: process.env.GITHUB_SHA ?? null,
            ref: process.env.GITHUB_REF ?? null,
            platforms: rows,
          },
          null,
          2,
        )}\n`,
      );
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

main();
