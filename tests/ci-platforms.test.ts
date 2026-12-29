import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

import { parse, parseAllDocuments } from "yaml";

import { CI_PLATFORMS, ciTemplate } from "../src/ci-templates.js";
import { VERSION } from "../src/version.js";

const read = (path: string) => readFile(resolve(path), "utf8");

test("the five pinned CI platform templates match their rendered init output", async () => {
  const byteForByte: Array<[Parameters<typeof ciTemplate>[0], string, string?]> = [
    ["github", "templates/workflows/offing.yml", "$default-branch"],
    ["bitbucket", "integrations/bitbucket/bitbucket-pipelines.yml"],
    ["azure", "integrations/azure-pipelines/offing.yml"],
    ["jenkins", "integrations/jenkins/Jenkinsfile"],
  ];
  for (const [platform, file, branch] of byteForByte) {
    assert.equal(ciTemplate(platform, "high", branch), await read(file), file);
  }
  assert.deepEqual(
    CI_PLATFORMS.map((platform) => platform.id),
    ["github", "gitlab", "bitbucket", "azure", "jenkins"],
  );
  assert.equal(ciTemplate("github", "low", "main").includes("fail-on-severity: low"), true);
  assert.match(ciTemplate("gitlab", "low"), /fail_on_severity: low/);
  assert.match(ciTemplate("bitbucket", "low"), /:-low\}/);
  assert.match(ciTemplate("azure", "low"), /name: failOn[\s\S]*?default: low/);
  assert.match(ciTemplate("jenkins", "low"), /defaultValue: 'low'/);
});

test("the GitHub template pins the Action and includes lifecycle and image gates", async () => {
  const text = await read("templates/workflows/offing.yml");
  const action = parse(await read("action.yml")) as { inputs: Record<string, unknown> };
  const workflow = parse(text) as {
    on: { workflow_dispatch: { inputs: Record<string, unknown> } };
    jobs: { lifecycle: { steps: Array<{ uses?: string; with?: Record<string, unknown> }> } };
  };
  const step = workflow.jobs.lifecycle.steps.find((entry) => entry.uses?.startsWith("velella-sh/offing@"));
  assert.ok(step, "the workflow uses the pinned Offing Action");
  assert.equal(step!.uses, `velella-sh/offing@v${VERSION}`);
  for (const name of ["fail-on-severity", "fail-on-eol", "image"]) {
    assert.ok(name in action.inputs, `action.yml documents ${name}`);
    assert.ok(name in step!.with!, `the template sets ${name}`);
  }
  assert.ok(workflow.on.workflow_dispatch.inputs.image, "workflow_dispatch accepts an image target");
  assert.equal(step!.with!.image, "${{ github.event.inputs.image }}");
});

test("the GitLab component pins the package and includes lifecycle gates, image scans, and reports", async () => {
  const [spec, body] = parseAllDocuments(await read("templates/offing.yml"));
  const inputs = (spec!.toJS() as { spec: { inputs: Record<string, { default?: unknown }> } }).spec.inputs;
  assert.equal(inputs.version?.default, VERSION);
  for (const name of ["fail_on_eol", "fail_within", "scan_image", "image_report_name"]) {
    assert.ok(name in inputs, `${name} input is declared`);
  }
  const job = body!.toJS() as {
    offing: {
      script: string[];
      variables: Record<string, string>;
      artifacts: { when: string; paths: string[]; reports: { codequality: string } };
    };
  };
  const script = job.offing.script.join("\n");
  assert.match(script, /--fail-on-eol/);
  assert.match(script, /--fail-within/);
  assert.match(script, /--image/);
  assert.equal(job.offing.variables.OFFING_VERSION, "$[[ inputs.version ]]");
  assert.match(script, /npx --yes "@velella\/offing@\$OFFING_VERSION"/);
  assert.ok(!script.includes('npx --yes "offing@'), "the component runs the published scoped package");
  assert.match(script, /offing scan "\$@" --json > "\$OFFING_REPORT"/);
  assert.ok(job.offing.artifacts.paths.includes("$[[ inputs.report_name ]]"));
  assert.ok(job.offing.artifacts.paths.includes("$[[ inputs.image_report_name ]]"));
  assert.equal(job.offing.artifacts.when, "always");
});

test("the Docker-based Bitbucket, Azure, and Jenkins templates pin the image, gates, and image scan", async () => {
  const files = [
    "integrations/bitbucket/bitbucket-pipelines.yml",
    "integrations/azure-pipelines/offing.yml",
    "integrations/jenkins/Jenkinsfile",
  ];
  const texts = await Promise.all(files.map(read));
  for (const [index, text] of texts.entries()) {
    if (index === 1) {
      assert.match(text, /name: version[\s\S]*?default: /, `${files[index]} declares the image version parameter`);
      assert.match(text, new RegExp(`default: ${VERSION.replaceAll(".", "\\.")}`), `${files[index]} pins the version`);
      assert.ok(
        text.includes("ghcr.io/velella-sh/offing:${OFFING_VERSION}"),
        `${files[index]} uses the version parameter`,
      );
    } else {
      assert.ok(text.includes(`ghcr.io/velella-sh/offing:${VERSION}`), `${files[index]} pins the image version`);
    }
    assert.match(text, /--fail-on\b/, `${files[index]} passes the severity gate`);
    assert.match(text, /--fail-on-eol/, `${files[index]} passes the end-of-life gate`);
    assert.match(text, /--fail-within/, `${files[index]} passes the upcoming deadline window`);
    assert.match(text, /--image/, `${files[index]} scans an optional container image`);
  }

  const bitbucket = parse(texts[0]!) as {
    pipelines: { default: Array<{ step: { image: string; services: string[]; artifacts: string[] } }> };
  };
  assert.equal(bitbucket.pipelines.default[0]!.step.image, "docker:27-cli");
  assert.deepEqual(bitbucket.pipelines.default[0]!.step.services, ["docker"]);
  assert.ok(bitbucket.pipelines.default[0]!.step.artifacts.includes("offing-report.json"));
  assert.ok(texts[0]!.includes('fail_within="${OFFING_FAIL_WITHIN-30}"'));

  const azure = parse(texts[1]!) as { parameters: Array<{ name: string }>; steps: Array<Record<string, unknown>> };
  const azureNames = new Set(azure.parameters.map((parameter) => parameter.name));
  for (const name of ["failOn", "failOnEol", "failWithin", "scanImage", "version", "reportName"]) {
    assert.ok(azureNames.has(name), `Azure parameter ${name}`);
  }
  assert.ok(azure.steps.some((step) => JSON.stringify(step).includes("PublishTestResults@2")));

  const jenkins = texts[2]!;
  for (const name of ["OFFING_FAIL_ON_EOL", "OFFING_FAIL_WITHIN", "OFFING_SCAN_IMAGE"]) {
    assert.ok(jenkins.includes(name), `Jenkins parameter ${name}`);
  }
  assert.match(jenkins, /post \{\s*always \{\s*junit/);
});

test("the Docker-run templates reject image:<ref> scans with a usage error", async () => {
  const bitbucket = parse(await read("integrations/bitbucket/bitbucket-pipelines.yml")) as {
    pipelines: { default: Array<{ step: { script: string[] } }> };
  };
  const jenkins = await read("integrations/jenkins/Jenkinsfile");
  const jenkinsScript = jenkins.match(/sh '''([\s\S]*?)'''/)?.[1];
  assert.ok(jenkinsScript, "the Jenkinsfile has an sh script");
  const azure = await read("integrations/azure-pipelines/offing.yml");
  const azureSteps = (parse(azure) as { steps: Array<{ bash?: string }> }).steps;
  const scripts = [
    ["bitbucket", bitbucket.pipelines.default[0]!.step.script[0]!],
    ["jenkins", jenkinsScript],
    ["azure", azureSteps.find((step) => step.bash)!.bash!],
  ] as const;

  const root = await mkdtemp(join(tmpdir(), "offing-ci-image-"));
  try {
    const bin = join(root, "bin");
    const log = join(root, "docker.log");
    await mkdir(bin, { recursive: true });
    await writeFile(join(bin, "docker"), `#!/bin/sh\necho "$@" >> ${JSON.stringify(log)}\n`, { mode: 0o755 });
    for (const [name, script] of scripts) {
      const result = spawnSync("bash", ["-c", script], {
        encoding: "utf8",
        env: {
          ...process.env,
          PATH: `${bin}:${process.env.PATH ?? "/usr/bin:/bin"}`,
          OFFING_SCAN_IMAGE: "image:node:24-trixie-slim",
        },
      });
      assert.equal(result.status, 2, `${name}: ${result.stderr}`);
      assert.match(result.stderr, /image archive under/, name);
      assert.match(result.stderr, /image:<ref>/, name);
    }
    assert.equal(existsSync(log), false, "no Docker command runs for a rejected image reference");
  } finally {
    await rm(root, { recursive: true, force: true });
  }
  for (const [file, text] of [
    ["integrations/azure-pipelines/offing.yml", azure],
    ["integrations/jenkins/Jenkinsfile", jenkins],
    ["docs/AZURE_PIPELINES.md", await read("docs/AZURE_PIPELINES.md")],
    ["docs/JENKINS.md", await read("docs/JENKINS.md")],
  ] as const) {
    assert.ok(!text.includes("or image:<ref>") && !text.includes("or `image:<ref>`"), `${file} promises image:<ref>`);
  }
});

test("the monthly acceptance workflow covers all five platforms and records real versus simulated runs", async () => {
  const check = spawnSync(process.execPath, [".github/scripts/acc-ci-platforms.ts", "--check", "--version", VERSION], {
    encoding: "utf8",
  });
  assert.equal(check.status, 0, check.stderr);
  assert.match(check.stdout, /all five templates are pinned/);
  const stale = spawnSync(process.execPath, [".github/scripts/acc-ci-platforms.ts", "--check", "--version", "9.9.9"], {
    encoding: "utf8",
  });
  assert.notEqual(stale.status, 0);
  const unknown = spawnSync(
    process.execPath,
    [".github/scripts/acc-ci-platforms.ts", "--check", "--version", VERSION, "--sorce", "published"],
    { encoding: "utf8" },
  );
  assert.notEqual(unknown.status, 0);
  assert.match(unknown.stderr, /unknown argument --sorce/);
  const prerelease = spawnSync(
    process.execPath,
    [
      ".github/scripts/acc-ci-platforms.ts",
      "--check",
      "--version",
      VERSION,
      "--release-tag",
      `v${VERSION}-rc.1`,
      "--release-sha",
      "a".repeat(40),
    ],
    { encoding: "utf8" },
  );
  assert.equal(prerelease.status, 0, prerelease.stderr);

  const workflow = parse(await read(".github/workflows/ci-platforms.yml")) as {
    on: { schedule?: Array<{ cron?: string }>; workflow_dispatch?: unknown; workflow_call?: unknown };
    jobs: Record<
      string,
      {
        permissions?: Record<string, string>;
        outputs?: Record<string, string>;
        if?: string;
        steps?: Array<{
          run?: string;
          shell?: string;
          uses?: string;
          env?: Record<string, string>;
          with?: Record<string, string>;
          if?: string;
        }>;
      }
    >;
  };
  const cron = workflow.on.schedule?.[0]?.cron ?? "";
  assert.match(cron, /^\d+ \d+ \d+ \* \*$/, "the template check runs monthly");
  assert.ok(workflow.on.workflow_dispatch);
  assert.ok(workflow.on.workflow_call);
  const checkout = workflow.jobs.verify?.steps?.find((step) => step.uses?.startsWith("actions/checkout@"));
  assert.equal(checkout?.with?.ref, "${{ needs.select.outputs.tag || github.ref }}");
  const scripts = workflow.jobs.verify?.steps?.map((step) => step.run ?? "").join("\n") ?? "";
  assert.match(scripts, /acc-ci-platforms\.ts[\s\S]*?--platform all/);
  assert.match(scripts, /--evidence "\$evidence"/);
  assert.match(scripts, /--release-tag "\$RELEASE_TAG" --release-sha "\$RELEASE_SHA"/);
  assert.match(scripts, /acc-ci-platforms\.ts --check/);
  const checkStep = workflow.jobs.verify?.steps?.find((step) => step.run?.includes("acc-ci-platforms.ts --check"));
  assert.equal(checkStep?.shell, "bash", "the piped template check must fail when --check fails");
  assert.match(scripts, /Real runs: GitHub Actions/);
  assert.match(scripts, /Simulated runs: GitLab, Bitbucket, Azure, and Jenkins/);
  assert.match(scripts, /Ebb data version/);
  assert.match(scripts, /Release commit:/);
  const selectScript = workflow.jobs.select?.steps?.map((step) => step.run ?? "").join("\n") ?? "";
  assert.match(selectScript, /git cat-file -e "refs\/tags\/\$tag:\.github\/scripts\/acc-ci-platforms\.ts"/);
  assert.match(selectScript, /git cat-file -e "refs\/tags\/\$tag:\.github\/scripts\/install-published\.ts"/);
  assert.match(selectScript, /supported=false/);
  assert.match(selectScript, /GITHUB_STEP_SUMMARY/);
  assert.equal(workflow.jobs.select?.outputs?.supported, "${{ steps.release.outputs.supported }}");
  assert.equal(workflow.jobs.verify?.if, "${{ needs.select.outputs.supported == 'true' }}");
  const tagPattern = selectScript.match(/\[\[ "\$tag" =~ (.+) \]\]/)?.[1];
  assert.ok(tagPattern, "the select job validates the release tag format");
  assert.match("v1.4.2", new RegExp(tagPattern));
  assert.match("v1.4.2-rc.1", new RegExp(tagPattern));
  assert.doesNotMatch("1.4.2", new RegExp(tagPattern));
  assert.ok(
    workflow.jobs.verify?.steps?.some((step) => step.env?.RELEASE_SHA === "${{ needs.select.outputs.release_sha }}"),
  );
  assert.ok(workflow.jobs.verify?.steps?.some((step) => step.uses?.startsWith("actions/upload-artifact@")));
  assert.equal(workflow.jobs.verify?.permissions?.packages, "read");
  const loginIndex =
    workflow.jobs.verify?.steps?.findIndex((step) => step.uses?.startsWith("docker/login-action@")) ?? -1;
  const login = loginIndex >= 0 ? workflow.jobs.verify?.steps?.[loginIndex] : undefined;
  assert.ok(login, "the verify job logs in to GHCR");
  assert.equal(login.with?.registry, "ghcr.io");
  const pullIndex = workflow.jobs.verify?.steps?.findIndex((step) => step.run?.includes('docker pull "$IMAGE"')) ?? -1;
  assert.ok(pullIndex > loginIndex, "the GHCR pull runs after login");

  const release = parse(await read(".github/workflows/release.yml")) as {
    jobs: Record<string, { uses?: string; with?: Record<string, string>; permissions?: Record<string, string> }>;
  };
  assert.equal(release.jobs["ci-platforms"]?.uses, "./.github/workflows/ci-platforms.yml");
  assert.match(release.jobs["ci-platforms"]?.with?.release_tag ?? "", /ref_name/);
  assert.equal(release.jobs["ci-platforms"]?.permissions?.packages, "read");
});

test("the monthly acceptance skips published tags that predate the workflow scripts", async () => {
  const workflow = parse(await read(".github/workflows/ci-platforms.yml")) as {
    jobs: { select: { steps: Array<{ run?: string }> } };
  };
  const script = workflow.jobs.select.steps.map((step) => step.run ?? "").join("\n");
  const root = await mkdtemp(join(tmpdir(), "offing-ci-select-"));
  try {
    const git = (args: string[]) => {
      const result = spawnSync("git", args, { cwd: root, encoding: "utf8" });
      assert.equal(result.status, 0, result.stderr);
    };
    const run = async (tag: string) => {
      const output = join(root, "output.txt");
      const summary = join(root, "summary.txt");
      await writeFile(output, "");
      await writeFile(summary, "");
      const result = spawnSync("bash", ["-euo", "pipefail", "-c", script], {
        cwd: root,
        encoding: "utf8",
        env: {
          ...process.env,
          INPUT_TAG: tag,
          GITHUB_EVENT_NAME: "workflow_dispatch",
          GITHUB_OUTPUT: output,
          GITHUB_STEP_SUMMARY: summary,
          // Git Bash on Windows rewrites `<ref>:.github/...` arguments as path lists.
          MSYS_NO_PATHCONV: "1",
          MSYS2_ARG_CONV_EXCL: "*",
        },
      });
      assert.equal(result.status, 0, result.stderr);
      return { output: await readFile(output, "utf8"), summary: await readFile(summary, "utf8") };
    };
    git(["init", "-q"]);
    await writeFile(join(root, "package.json"), '{"version":"0.1.2"}\n');
    git(["add", "."]);
    git(["-c", "user.name=Test", "-c", "user.email=test@example.com", "commit", "-qm", "old release"]);
    git(["tag", "v0.1.2"]);
    const old = await run("v0.1.2");
    assert.match(old.output, /supported=false/);
    assert.match(old.summary, /verification skipped/);
    assert.match(old.summary, /v0\.1\.2/);
    await mkdir(join(root, ".github/scripts"), { recursive: true });
    await writeFile(join(root, ".github/scripts/acc-ci-platforms.ts"), "");
    await writeFile(join(root, ".github/scripts/install-published.ts"), "");
    git(["add", "."]);
    git(["-c", "user.name=Test", "-c", "user.email=test@example.com", "commit", "-qm", "supported release"]);
    git(["tag", "v0.1.3"]);
    const current = await run("v0.1.3");
    assert.match(current.output, /supported=true/);
    assert.equal(current.summary, "");
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
