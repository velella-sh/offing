import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// Loaded at run time: a static import would make tsc treat dist declarations as inputs (TS5055).
const { readLaunchGuideCommands, unaccountedLaunchGuideCommands } = (await import(
  "../../dist/tools/launch-guide-commands.js" as string
)) as typeof import("../../tools/launch-guide-commands.ts");

const documented = readLaunchGuideCommands(fileURLToPath(new URL("../../docs/", import.meta.url)));
const exercised = new Set<string>();
const skip = new Map([
  ["npm install --global @velella/offing", "would modify the global npm installation"],
  ["npx skills add velella-sh/offing --yes", "downloads skills and modifies host configuration"],
  ["npx skills add velella-sh/offing --skill offing --yes", "downloads skills and modifies host configuration"],
  ["npx skills list", "reads the user's host configuration"],
  [
    "offing fleet example-org --json --campaign-input --as-of 2026-11-27 > fleet.json",
    "uses a remote example organization; the recorded Fleet proves the local replay",
  ],
  ["fleet=tests/fixtures/campaign-20/fleet.json", "fixture path assigned inside the test"],
  ["campaign=tests/fixtures/campaign-20/campaign.json", "fixture path assigned inside the test"],
  ["jq -r '.repositoryStatus[] | [.name, .commit, .status] | @tsv' \"$fleet\"", "the same fields are checked in the recorded JSON"],
  ['signer="$repo/.github/workflows/offing-attest.yml"', "the published signer is supplied by the release verification workflow"],
  [
    'gh attestation verify artifact.tgz --bundle lifecycle.sigstore.json --repo "$repo" ' +
      '--signer-workflow "$signer" --source-ref "$ref" --source-digest "$EXPECTED_SOURCE_SHA" ' +
      "--predicate-type https://velella.sh/offing/attestation/v1/ --deny-self-hosted-runners",
    "requires the signed release fixture and GitHub trust evidence",
  ],
  [
    "offing release-gate --attestation lifecycle.sigstore.json --subject artifact.tgz " +
      '--repo "$repo" --signer-workflow "$signer" --trusted-root trusted_root.jsonl --within-days 7',
    "exercised with signed inputs in the dedicated release-gate check",
  ],
  ["npm run build", "screenshot reproduction builds the source checkout"],
  ['demo="$(node dist/tools/examples.js demo)"', "screenshot reproduction uses the source checkout helper"],
  ['node dist/src/cli.js scan "$demo" --format html > report.html', "screenshot reproduction uses the unbundled source executable"],
  ["syft <image> -o cyclonedx-json > image.cdx.json", "inventory generation requires Syft and a user-selected image"],
  ['docker run --rm -v "$PWD:/workspace:ro" ghcr.io/velella-sh/offing:0.1.3 scan --sbom image.cdx.json --fail-on-eol --fail-within 30 --format json > lifecycle.json', "the package smoke workflow replays this gate with its candidate Docker image before the public tag exists"],
]);

const [installed] = process.argv.slice(2);
if (!installed) throw new Error("Usage: node acc-launch-docs.mjs <installed offing bin>");
const bin = resolve(installed);
interface GuideOptions {
  variables?: Record<string, string>;
  env?: NodeJS.ProcessEnv;
  input?: string;
}
const root = mkdtempSync(join(tmpdir(), "offing-launch-guides-"));
const home = join(root, "home");
mkdirSync(home);
const env = {
  ...process.env,
  HOME: home,
  XDG_CONFIG_HOME: join(home, ".config"),
  PATH: [dirname(process.execPath), "/usr/bin", "/bin"].join(delimiter),
  EBB_DATA_DIR: join(root, "ebb"),
  OFFING_CACHE_DIR: join(root, "cache"),
  OFFING_DATA_VERSION: "bundled",
};

function run(cwd: string, args: string[], status = 0, options: Omit<GuideOptions, "variables"> = {}) {
  const result = spawnSync(bin, args, { cwd, env, encoding: "utf8", timeout: 15_000, ...options });
  if (result.error) throw result.error;
  assert.equal(result.status, status, `${args.join(" ")}: ${result.stderr}`);
  return result;
}

// Only reviewed literals below reach spawnSync. A new string in the guides requires an explicit case or skip reason.
function runGuide(cwd: string, command: string, status = 0, { variables = {}, ...options }: GuideOptions = {}) {
  assert.ok(documented.has(command), `Expected launch guide command: ${command}`);
  const [invocation = "", output] = command.split(" > ");
  const argv = invocation
    .replace(/^(?:npx(?: --yes)? @velella\/offing|offing) /u, "")
    .split(" ")
    .map((argument) => variables[argument] ?? argument);
  const result = run(cwd, argv, status, options);
  if (output) writeFileSync(join(cwd, output), result.stdout);
  exercised.add(command);
  return result;
}

function reportLaunchCommands() {
  const missing = unaccountedLaunchGuideCommands(documented, exercised, skip);
  assert.deepEqual(missing, [], "Every launch guide command needs an exercised case or an explicit reason");
  for (const [command, sources] of documented) {
    const outcome = exercised.has(command) ? "checked" : `skipped (${skip.get(command)})`;
    console.log(`acc-launch-docs: ${outcome}: ${[...sources].join(", ")}: ${command}`);
  }
}

function checkAutopilotPreview() {
  const project = join(root, "autopilot");
  mkdirSync(project);
  writeFileSync(join(project, "package.json"), JSON.stringify({ dependencies: { request: "2.88.2" } }));
  writeFileSync(join(project, ".offing.json"), JSON.stringify({ autopilot: { tests: [["node", "tests/check.cjs"]] } }));
  const result = runGuide(project, "offing autopilot . --dry-run --wave 0").stdout;
  assert.match(result, /Plan: wave 0[\s\S]*request is deprecated/);
  assert.match(result, /\["node","tests\/check\.cjs"\]/);
}

function checkUnsignedAttestation() {
  const sbom = {
    bomFormat: "CycloneDX",
    specVersion: "1.5",
    components: [{ type: "platform", name: "Alpine 3.18", purl: "pkg:docker/library/alpine@3.18" }],
  };
  writeFileSync(join(root, "artifact.tgz"), "launch guide sample artifact\n");
  writeFileSync(join(root, "bom.cdx.json"), JSON.stringify(sbom));
  runGuide(root, "offing attest --subject artifact.tgz --sbom bom.cdx.json --data-version bundled > lifecycle.intoto.json");
  const result = runGuide(root, "offing attest check lifecycle.intoto.json --subject artifact.tgz --today 2025-05-08");
  assert.match(result.stdout, /alpine@3\.18[^\n]*: 1 days? left/u);
}

function checkFixPreview() {
  const project = join(root, "fix-guide");
  mkdirSync(project);
  const dockerfile = join(project, "Dockerfile");
  const original = 'FROM node:24\nMAINTAINER Example Team\nENV MESSAGE hello "world"\n';
  writeFileSync(dockerfile, original);
  const preview = runGuide(project, "offing fix . --dry-run").stdout;
  assert.match(preview, /^\+LABEL org\.opencontainers\.image\.authors="Example Team"$/mu);
  const plan = JSON.parse(runGuide(project, "offing fix . --dry-run --json").stdout) as {
    schemaVersion: string;
    patches: unknown[];
    refusals: { path: string; line: number; reason: string }[];
  };
  assert.equal(plan.schemaVersion, "offing.fix.v1");
  assert.equal(plan.patches.length, 1);
  assert.equal(plan.refusals.length, 1);
  assert.equal(plan.refusals[0]?.path, "Dockerfile");
  assert.equal(plan.refusals[0]?.line, 3);
  assert.match(plan.refusals[0]?.reason ?? "", /value contains a quote/u);
  assert.equal(readFileSync(dockerfile, "utf8"), original);
  console.log("acc-launch-docs: packed fix preview showed a patch and a refusal without changing the source");
}

function checkAgentsGuide() {
  const project = join(root, "agents-guide");
  mkdirSync(project);
  writeFileSync(join(project, "package.json"), JSON.stringify({ name: "agents-guide-demo", version: "1.0.0" }));
  assert.equal(spawnSync("git", ["init", "-q", project]).status, 0);
  runGuide(project, "offing scan .");
  assert.match(runGuide(project, "offing init --hooks --dry-run").stdout, /Would create \.git\/hooks\/pre-push/u);

  const snippetCases = [
    [
      `printf '%s\\n' 'import "io/ioutil"' | offing check-snippet --path main.go --json`,
      "main.go",
      'import "io/ioutil"\n',
      "go.api.io-ioutil.deprecated",
    ],
    [
      `printf '%s\\n' 'import org.apache.log4j.Logger;' | offing check-snippet --path Demo.java --json`,
      "Demo.java",
      "import org.apache.log4j.Logger;\n",
      "java.maven.org.slf4j.slf4j-log4j12.relocated",
    ],
    [
      `printf '%s\\n' 'class Demo { void Run() { new System.Runtime.Serialization.Formatters.Binary.BinaryFormatter().Serialize(stream, value); } }' | offing check-snippet --path Program.cs --json`,
      "Program.cs",
      "class Demo { void Run() { new System.Runtime.Serialization.Formatters.Binary.BinaryFormatter().Serialize(stream, value); } }\n",
      "dotnet.api.binaryformatter.removed",
    ],
  ];
  for (const [command = "", filePath = "", input = "", expectedRule = ""] of snippetCases) {
    assert.ok(documented.has(command), `Expected launch guide command: ${command}`);
    const parsed = JSON.parse(run(project, ["check-snippet", "--path", filePath, "--json"], 0, { input }).stdout) as { schemaVersion: string; findings: { ruleId: string }[] };
    assert.equal(parsed.schemaVersion, "offing.check-snippet.v1");
    assert.ok(parsed.findings.some(({ ruleId }) => ruleId === expectedRule), `${filePath}: ${expectedRule}`);
    exercised.add(command);
  }
  console.log("acc-launch-docs: agents guide scan, hook preview, and Go/Java/C# snippet checks passed");
}

function checkRecordedFleet() {
  const project = join(root, "fleet-guide");
  const fixture = "tests/fixtures/campaign-20";
  mkdirSync(join(project, fixture), { recursive: true });
  for (const name of ["fleet.json", "campaign.json", "plan.json"]) {
    cpSync(new URL(`../../${fixture}/${name}`, import.meta.url), join(project, fixture, name));
  }
  const fleet = `${fixture}/fleet.json`;
  const campaign = `${fixture}/campaign.json`;
  const recorded = JSON.parse(readFileSync(join(project, fleet), "utf8")) as { forecastAsOf: string; repositoryStatus: { commit: string; status: string }[] };
  assert.equal(recorded.forecastAsOf, "2026-11-27");
  assert.equal(recorded.repositoryStatus.length, 20);
  assert.equal(new Set(recorded.repositoryStatus.map(({ commit }) => commit)).size, 20);
  assert.ok(recorded.repositoryStatus.every(({ status }) => status === "scanned"));
  const options = { variables: { '"$fleet"': fleet, '"$campaign"': campaign } };
  const captured = runGuide(project, 'offing forecast --fleet "$fleet" --by owner', 0, options).stdout;
  assert.match(captured, /as of 2026-11-27 \(by owner\)/u);
  assert.deepEqual(captured.match(/0–3 months: \d+/gu), ["0–3 months: 0", "0–3 months: 0"]);
  const historical = runGuide(project, 'offing forecast --fleet "$fleet" --by owner --as-of 2025-03-01', 0, options).stdout;
  assert.match(historical, /as of 2025-03-01 \(by owner\)/u);
  assert.match(historical, /@fixture\/platform[\s\S]*?0–3 months: 6/u);
  assert.match(historical, /@fixture\/runtime[\s\S]*?0–3 months: 14/u);
  const plan = runGuide(project, 'offing campaign plan "$campaign" --fleet "$fleet" --json > campaign-state.json', 0, options).stdout;
  assert.deepEqual(JSON.parse(plan), JSON.parse(readFileSync(join(project, fixture, "plan.json"), "utf8")));
  const status = runGuide(project, "offing campaign status campaign-state.json").stdout;
  assert.match(status, /Target: nodejs@22/u);
  assert.equal(status.match(/· queued$/gmu)?.length, 20);
  console.log("acc-launch-docs: one pinned Fleet capture replayed both owner windows and the exact four-batch Campaign plan");
}

function checkReadmeQuickstart() {
  const readme = readFileSync(resolve(dirname(realpathSync(bin)), "../../README.md"), "utf8");
  const section = readme.match(/^## Try it now\n([\s\S]*?)(?=^## )/m)?.[1];
  assert.ok(section, "The packed README has a 'Try it now' section");
  assert.ok(/```bash\n[^`]+```/u.test(section), "The packed README has a quickstart shell block");
  const commands: string[][] = [["scan", "."], ["fix", ".", "--dry-run"], ["forecast", "."]];
  const found = [...section.matchAll(/npx --yes @velella\/offing ([^`\n]+)/gu)].map((match) => match[1]?.trim());
  assert.deepEqual(
    found,
    commands.map((args) => args.join(" ")),
    "Unexpected commands in the packed README quickstart",
  );
  const project = join(root, "readme");
  cpSync(new URL("../../examples/demo/", import.meta.url), project, { recursive: true });
  const manifest = join(project, "package.json");
  cpSync(join(project, "package.json.fixture"), manifest);
  assert.equal(spawnSync("git", ["init", "-q", project]).status, 0);
  assert.match(run(project, commands[0] ?? []).stdout, /actions\/checkout/);
  const preview = run(project, commands[1] ?? []).stdout;
  assert.match(preview, /^\+\+\+ b\/\.github\/workflows\/ci\.yml$/mu);
  assert.equal(spawnSync("git", ["-C", project, "status", "--porcelain"]).stdout.toString().includes("workflows"), false);
  assert.match(run(project, commands[2] ?? []).stdout, /Forecast from \d{4}-\d{2}-\d{2}/);
  console.log("acc-readme: packed quickstart scanned the fixture, previewed the fix without writing, and forecast deadlines");
}

try {
  checkReadmeQuickstart();
  checkFixPreview();
  const forecast = join(root, "forecast");
  cpSync(new URL("../../examples/forecast/actions-before/", import.meta.url), forecast, { recursive: true });
  const output = run(forecast, ["forecast", ".", "--as-of", "2026-08-01", "--months", "3"]).stdout;
  assert.match(output, /Forecast from 2026-08-01 to 2026-11-01/);
  assert.match(output, /github-actions\.checkout\.node20\)[^\n]*\n\s+\.github\/workflows\/build\.yml:7/);
  assert.match(runGuide(forecast, "npx --yes @velella/offing forecast .").stdout, /Forecast from \d{4}-\d{2}-\d{2}/u);
  assert.match(
    runGuide(root, "offing check pkg:npm/@example/offing-no-data@1.0.0 --data-version bundled").stdout,
    /Status: no-data/u,
  );
  assert.match(runGuide(root, "offing check pkg:npm/request@2.88.2 --data-version bundled", 1).stdout, /request is deprecated/u);
  assert.match(runGuide(root, "npx @velella/offing check pkg:npm/request@2.88.2", 1).stdout, /request is deprecated/u);
  assert.match(runGuide(root, "npx @velella/offing check pkg:pypi/nose", 1).stdout, /Status: affected/u);
  assert.match(runGuide(root, "npx @velella/offing check pkg:github/actions/checkout@v4", 1).stdout, /Status: affected/u);
  assert.match(run(root, ["data", "status", "--data-version", "bundled"]).stdout, /Source: bundled/);
  run(root, ["--version"]);
  run(root, ["init", "--hooks", "--list"]);

  const guardBin = join(root, "bin");
  mkdirSync(guardBin);
  writeFileSync(join(guardBin, "npm"), "#!/bin/sh\ntouch npm-ran\n", { mode: 0o755 });
  const guard = runGuide(root, "offing guard --data-version bundled npm install --dry-run --offline request@2.88.2", 1, {
    env: { ...env, PATH: `${guardBin}${delimiter}${env.PATH}` },
  });
  assert.match(guard.stderr, /refused to run npm[\s\S]*https:\/\/www\.npmjs\.com\/package\/request/);
  assert.equal(existsSync(join(root, "npm-ran")), false);

  for (const [host = "", file = ""] of [
    ["claude-code", ".claude/settings.json"],
    ["codex", ".codex/hooks.json"],
    ["cursor", ".cursor/hooks.json"],
  ]) {
    const project = join(root, host);
    const config = join(project, file);
    mkdirSync(dirname(config), { recursive: true });
    runGuide(project, `offing init --hooks-for ${host}`);
    const cursor = host === "cursor";
    const event = cursor ? "preToolUse" : "PreToolUse";
    const { hooks } = JSON.parse(readFileSync(config, "utf8")) as {
      hooks: Record<string, ({ command: string; hooks?: { command: string }[] } & { hooks?: { command: string }[] })[] | undefined>;
    };
    for (const hookEvent of [event, cursor ? "afterFileEdit" : "PostToolUse"]) {
      const entries = cursor ? hooks[hookEvent] : hooks[hookEvent]?.flatMap((entry) => entry.hooks ?? []);
      assert.ok(entries?.some(({ command }) => command === `offing hook ${host}`), `${host}: ${hookEvent}`);
    }
    const codex = host === "codex";
    const input = JSON.stringify({
      cwd: project,
      hook_event_name: event,
      tool_name: codex ? "apply_patch" : "Write",
      tool_input: codex
        ? { command: "*** Begin Patch\n*** Add File: test.js\n+const value = new Buffer(9);\n*** End Patch" }
        : { file_path: "test.js", content: "const value = new Buffer(9);" },
    });
    const result = run(project, ["hook", host], cursor ? 0 : 2, { input });
    if (cursor) assert.equal((JSON.parse(result.stdout) as { permission: string }).permission, "deny");
    assert.match(cursor ? result.stdout : result.stderr, /test\.js:1[\s\S]*Buffer\.alloc/, host);
    assert.equal(existsSync(join(project, "test.js")), false);
    runGuide(project, `offing init --hooks --remove --hooks-for ${host}`);
    assert.ok(!readFileSync(config, "utf8").includes(`offing hook ${host}`), host);
  }
  checkAutopilotPreview();
  checkUnsignedAttestation();
  checkRecordedFleet();
  checkAgentsGuide();
  writeFileSync(join(root, "image.cdx.json"), JSON.stringify({
    bomFormat: "CycloneDX",
    specVersion: "1.5",
    components: [{ name: "checkout", purl: "pkg:github/actions/checkout@v4" }],
  }));
  const xeol = runGuide(root, "offing scan --sbom image.cdx.json --fail-on-eol --fail-within 30 --format json > lifecycle.json", 1);
  assert.match(xeol.stderr, /Policy rule --fail-on-eol failed/);
  reportLaunchCommands();
  console.log("acc-launch-docs: packed Autopilot preview and unsigned lifecycle attestation examples passed");
  console.log("acc-launch-docs: installed forecast, dependency refusal, data status, and three host setup/replay/removal flows passed");
} finally {
  rmSync(root, { recursive: true, force: true });
}
