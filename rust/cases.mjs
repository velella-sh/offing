// The recorded cases: which fixtures a case folder holds, and every command line. See rust/README.md.
import { readdirSync, readFileSync } from "node:fs";

const day = "2026-12-30";
const fixtures = "tests/fixtures";

const ecosystems = [
  ...["android", "angular", "browser-extensions", "ci-images", "container", "cpp", "dart", "database", "deno"],
  ...["dotnet", "drupal", "elixir", "game-engines", "github-actions", "go", "gradle", "java", "kubernetes"],
  ...["more-languages", "nextjs", "nix-bazel", "nodejs", "npm", "php", "react-native", "ruby", "rust", "scala"],
  ...["serverless", "shell", "swift", "terraform", "toolchain", "usage-parity", "version-files", "vue", "wordpress"],
];
/** Folders of the repository that every case folder gets a copy of. */
export const folders = [
  ...["codemods", "demo", "drift", "forecast", "inventory", "receipts", "sbom", "upgrade"].map((n) => `examples/${n}`),
  ...ecosystems.map((name) => `${fixtures}/${name}`),
  ...["actions-lockfile", "agent-instruction-audit-02d", "attestation", "campaign-20", "campaign-board"],
  ...["config-validate", "container-rootfs", "hook-payloads", "lineage", "lsp", "mcp", "monorepo", "plan"],
  ...["prod-drift", "release-gate", "spdx"],
  "docs/spec/codemod/example",
].map((name) => (name.includes("/") ? name : `${fixtures}/${name}`));

const env = {
  HOME: "home",
  XDG_CONFIG_HOME: "home/.config",
  OFFING_DATA_DIR: "cache",
  OFFING_NO_CACHE: "1",
  OFFING_DATA_VERSION: "bundled",
  EBB_DATA_DIR: "ebb-cache",
  EBB_OFFLINE: "1",
  // The warning about old data follows the real clock.
  EBB_DATA_MAX_AGE_DAYS: "100000",
  NO_COLOR: "1",
  // `doctor` names the CI it runs in.
  GITHUB_ACTIONS: "false",
  GITLAB_CI: "false",
  LANG: "C",
  TZ: "UTC",
  // Without Docker, so container tests never run.
  DOCKER_HOST: "unix:///absent.sock",
  GIT_CONFIG_NOSYSTEM: "1",
  GIT_AUTHOR_NAME: "Test",
  GIT_AUTHOR_EMAIL: "test@example.com",
  GIT_AUTHOR_DATE: `${day}T00:00:00Z`,
  GIT_COMMITTER_NAME: "Test",
  GIT_COMMITTER_EMAIL: "test@example.com",
  GIT_COMMITTER_DATE: `${day}T00:00:00Z`,
};
export const cases = [];
const add = (name, args, extra = {}) => cases.push({ name, ...extra, args, env: { ...env, ...extra.env } });
const asOf = ["--as-of", day];
const today = ["--today", day];
/** One case per set of flags. */
const each = (name, args, variants, extra) => {
  for (const [variant, flags] of Object.entries(variants)) add(`${name}-${variant}`, [...args, ...flags], extra);
};
const textAndJson = { text: [], json: ["--json"] };

const app = "examples/forecast/node-before";
const fixed = "examples/forecast/node-after";
const demo = "examples/demo";
const repo = "repo";
// The commits reset.mjs makes. Their dates and authors are fixed, so their names are too.
const clean = "2ba7f483aca230c9fb338e94eedcf4653ecdd13a";
const head = "a9d24072bbc3190130caf84867afe3ea4bafb07e";
const finding = "npm.package.request.deprecated:package.json:8";

// Help, version, languages and usage errors
add("help", ["--help"]);
add("help-all", ["--help", "--all"]);
add("help-command", ["scan", "--help"]);
add("version", ["--version"]);
add("unknown-command", ["scna"]);
add("unknown-option", ["scan", app, "--nope"]);
add("unknown-language", ["--lang", "xx", "scan", app]);
for (const language of ["es", "fa", "ja", "pt", "zh"]) {
  add(`lang-${language}-help`, ["--lang", language, "--help"]);
  add(`lang-${language}-scan`, ["--lang", language, "scan", app, ...asOf]);
  add(`lang-${language}-doctor`, ["--lang", language, "doctor", app]);
}
add("lang-from-environment", ["--help"], { env: { LANG: "ja_JP.UTF-8" } });
add("onboarding-as-of", asOf);
add("onboarding-json", ["--json", ...asOf]);

// scan
const formats = ["text", "json", "markdown", "junit", "sarif", "rdjson", "codequality", "compact", "html"];
for (const format of [...formats, "slack", "teams", "webhook", "mermaid", "vex"]) {
  add(`scan-format-${format}`, ["scan", demo, "--format", format, ...asOf]);
  add(`scan-demo-${format}`, ["scan", "--demo", "--format", format, ...asOf]);
}
for (const name of ecosystems) add(`scan-ecosystem-${name}`, ["scan", `${fixtures}/${name}`, "--json", ...asOf]);
for (const name of ["npm", "container", "kubernetes", "terraform", "java"]) {
  add(`scan-text-${name}`, ["scan", `${fixtures}/${name}`, "--show-all", ...asOf]);
}
each("scan", ["scan", app, ...asOf], {
  text: [],
  "fail-on-high": ["--fail-on", "high"],
  "fail-on-none": ["--fail-on", "none"],
  "fail-on-bad": ["--fail-on", "sometimes"],
  "min-support-days": ["--min-support-days", "900"],
  "min-support-days-bad": ["--min-support-days", "soon"],
  lookahead: ["--lookahead", "3y"],
  "lookahead-bad": ["--lookahead", "later"],
  "fail-on-eol": ["--fail-on-eol"],
  "fail-within": ["--fail-within", "900"],
  "only-npm": ["--only", "npm"],
  "exclude-nodejs": ["--exclude", "nodejs"],
  "only-unknown": ["--only", "nothing"],
  ignore: ["--ignore", "package.json"],
  "bad-format": ["--format", "pdf"],
  "write-status": ["--write-status"],
  "by-owner": ["--by-owner"],
  "by-owner-json": ["--by-owner", "--json"],
  interactive: ["--interactive"],
});
add("scan-past", ["scan", app, "--as-of", "2020-01-01", "--json"]);
add("scan-bad-date", ["scan", app, "--as-of", "2026-13-40"]);
add("scan-missing-path", ["scan", "absent", ...asOf]);
add("scan-empty", ["scan", "home", ...asOf]);
add("scan-several-text", ["scan", app, fixed, ...asOf]);
add("scan-several-json", ["scan", app, fixed, "--json", ...asOf]);
add("scan-all", ["scan", "--all", ".", "--json", ...asOf]);
add("scan-kube-version", ["scan", `${fixtures}/kubernetes`, "--kube-version", "1.25", "--json", ...asOf]);
add("scan-kube-version-bad", ["scan", `${fixtures}/kubernetes`, "--kube-version", "new"]);
for (const kind of ["npm", "nx", "turbo", "cargo", "go"]) {
  add(`scan-workspace-${kind}`, ["scan", `${fixtures}/monorepo/${kind}`, "--json", ...asOf]);
}
add("scan-package", ["scan", `${fixtures}/monorepo/npm`, "--package", "@s/app", "--json", ...asOf]);
add("scan-package-unknown", ["scan", `${fixtures}/monorepo/npm`, "--package", "absent", ...asOf]);
for (const [name, file] of Object.entries({
  cyclonedx: "examples/sbom/image.cdx.json",
  spdx: "examples/sbom/repository.spdx.json",
  "spdx-fixture": `${fixtures}/spdx/input.json`,
  missing: "absent.json",
})) {
  each(`scan-sbom-${name}`, ["scan", "--sbom", file, ...asOf], textAndJson);
}
add("scan-sbom-stdin", ["scan", "--sbom", "-", "--json", ...asOf], {
  stdin: '{"bomFormat":"CycloneDX","specVersion":"1.6","components":[{"type":"library","purl":"pkg:npm/request@2.88.2"}]}',
});
add("scan-sbom-stdin-bad", ["scan", "--sbom", "-"], { stdin: "{" });
each("scan-image", ["scan", "--image", "image.tar", ...asOf], textAndJson);
add("scan-image-missing", ["scan", "--image", "absent.tar"]);
each("scan-instructions", ["scan", `${fixtures}/agent-instruction-audit-02d`, "--instructions"], {
  ...textAndJson,
  markdown: ["--format", "markdown"],
});
const lockfile = {
  files: {
    "lock/.github/workflows/ci.yml": readFileSync(`${fixtures}/actions-lockfile/official/ci.yml`, "utf8"),
    "lock/.github/workflows/actions.lock": readFileSync(
      `${fixtures}/actions-lockfile/official/actions.lock.fixture`,
      "utf8",
    ),
  },
};
each("scan-actions-lock", ["scan", "lock", "--actions-lock"], textAndJson, lockfile);
const log = "##[error]Node.js 16 actions are deprecated.\nnpm warn deprecated request@2.88.2: request has been deprecated\n";
add("scan-why-red", ["scan", app, "--why-red", "run.log", ...asOf], { files: { "run.log": log } });
add("scan-why-red-missing", ["scan", app, "--why-red", "absent.log", ...asOf]);
each("scan-ci", ["scan", repo, "--ci", "--base", clean, "--head", head, ...asOf], {
  observe: ["--ci-mode", "observe"],
  protect: ["--ci-mode", "protect"],
  enforce: ["--ci-mode", "enforce", "--json"],
  full: ["--ci-full", "--json"],
  incremental: ["--ci-incremental", "--json"],
  gitlab: ["--ci-provider", "gitlab", "--code-quality-report", "quality.json"],
});
add("scan-policy-missing", ["scan", app, "--policy", "absent.json", ...asOf]);
add("scan-ci-ref-name", ["scan", repo, "--ci", "--base", "clean", "--head", "HEAD", ...asOf]);

// baseline
const baseline = { files: { "base.json": '{"schemaVersion":"offing.baseline.v1","createdAt":"2026-12-01T00:00:00.000Z","findings":[]}' } };
add("baseline", ["baseline", app, "--output", "written.json"]);
add("baseline-default", ["baseline", app]);
add("baseline-update", ["baseline", app, "--output", "base.json"], baseline);
add("scan-baseline", ["scan", app, "--baseline", "base.json", "--json", ...asOf], baseline);
add("scan-baseline-missing", ["scan", app, "--baseline", "absent.json", ...asOf]);
add("scan-baseline-bad", ["scan", app, "--baseline", "base.json", ...asOf], { files: { "base.json": "{}" } });

// forecast
each("forecast", ["forecast", app, ...asOf], {
  text: [],
  json: ["--json"],
  mermaid: ["--format", "mermaid"],
  timeline: ["--timeline"],
  svg: ["--svg"],
  "svg-animate": ["--svg", "--animate"],
  "months-6": ["--months", "6"],
  "no-predicted": ["--no-predicted"],
  "min-confidence": ["--min-confidence", "high"],
  ics: ["--ics", "out.ics"],
  "ics-stdout": ["--ics"],
  target: ["--target", "nodejs@24"],
  "target-effort": ["--target", "nodejs@24", "--effort", "--format", "json"],
  "target-markdown": ["--target", "nodejs@24", "--format", "markdown"],
  "bad-months": ["--months", "many"],
});
each("forecast-fleet", ["forecast", "--fleet", "examples/forecast/fleet.json", ...asOf], {
  text: [],
  json: ["--json"],
  "by-owner": ["--by", "owner"],
  "by-repository": ["--by", "repository"],
  card: ["--card"],
  "card-dark": ["--card", "--theme", "dark"],
  ics: ["--ics", "out"],
  digest: ["--digest", "out"],
});

// plan, drift, upgrade-check, lineage
const monorepo = `${fixtures}/plan/monorepo`;
each("plan", ["plan", monorepo], { ...textAndJson, "wave-0": ["--wave", "0"], "wave-bad": ["--wave", "900"] });
for (const name of readdirSync("examples/drift")) each(`drift-${name}`, ["drift", `examples/drift/${name}`], textAndJson);
each("drift", ["drift", "examples/drift/nodejs"], {
  check: ["--check"],
  runtime: ["--runtime", "nodejs"],
  "runtime-unknown": ["--runtime", "cobol"],
  align: ["--runtime", "nodejs", "--align", "24"],
  "align-alone": ["--align", "24"],
});
for (const kind of ["eks", "k8s", "lambda"]) {
  const root = `${fixtures}/prod-drift/${kind}`;
  each(`drift-inventory-${kind}`, ["drift", `${root}/repo`, "--inventory", `${root}/inventory.json`], {
    ...textAndJson,
    redact: ["--json", "--redact"],
    check: ["--check"],
  });
}
const upgrades = {
  "composer-lock": "php@8.4",
  "dart-sdk": "dart@3.9",
  "go-modules": "go@1.26",
  "node-apis": "nodejs@24",
  "npm-lock": "nodejs@24",
  "pnpm-lock": "nodejs@24",
  "poetry-lock": "python@3.14",
  "python-stdlib": "python@3.14",
  "uv-pdm-lock": "python@3.14",
};
for (const [name, target] of Object.entries(upgrades)) {
  each(`upgrade-check-${name}`, ["upgrade-check", "--to", target, `examples/upgrade/${name}`], {
    ...textAndJson,
    graph: ["--graph"],
    mermaid: ["--graph", "--format", "mermaid"],
    svg: ["--graph", "--format", "svg"],
  });
}
add("upgrade-check-bad-target", ["upgrade-check", "--to", "nodejs", app]);
add("upgrade-check-no-target", ["upgrade-check", app]);
each("lineage", ["lineage", `${fixtures}/lineage`], { ...textAndJson, mermaid: ["--format", "mermaid"] });

// inventory
for (const file of readdirSync("examples/inventory").filter((name) => name.endsWith(".json") || name.endsWith(".txt"))) {
  each(`inventory-${file.replace(/\..*/, "")}`, ["inventory", `examples/inventory/${file}`], textAndJson);
}
add("inventory-redact", ["inventory", "examples/inventory/aws-lambda.json", "--json", "--redact"]);
add("inventory-fail-on", ["inventory", "examples/inventory/aws-lambda.json", "--fail-on", "high"]);
add("inventory-format", ["inventory", "examples/inventory/aws-lambda.json", "--format", "aws-lambda", "--json"]);
add("inventory-bad-format", ["inventory", "examples/inventory/aws-lambda.json", "--format", "mainframe"]);
add("inventory-missing", ["inventory", "absent.json"]);

// diff, receipt, rollup
each("diff", ["diff", "clean..HEAD", repo], { ...textAndJson, upgrades: ["--upgrades"], "upgrades-json": ["--upgrades", "--json"] });
each("diff-fixed", ["diff", "HEAD..clean", repo], textAndJson);
add("diff-bad-ref", ["diff", "absent..HEAD", repo]);
add("diff-no-range", ["diff", repo]);
each("diff-patch", ["diff", "--patch", "patch.diff", "--base", "clean", repo], textAndJson);
// Its cache names files after the current day, so it gets a cache folder that cannot be written.
each("diff-replay", ["diff", "--replay", repo], { ...textAndJson, protect: ["--protect", "high,medium", "--json"] }, {
  env: { OFFING_DATA_DIR: "/dev/null" },
});
const before = "examples/receipts/before.json";
each("receipt", ["receipt", fixed, "--before", before], {
  markdown: ["--format", "markdown"],
  json: ["--format", "json"],
  "verify-result": ["--format", "verify-result"],
  "fail-on-introduced": ["--fail-on-introduced"],
});
add("receipt-no-before", ["receipt", fixed]);
each("rollup", ["rollup", before, "examples/receipts/after.json"], { text: [], json: ["--json"], html: ["--html"] });
add("rollup-owners", ["rollup", before, "--owners", "owners.json", "--json"], {
  files: { "owners.json": '{"before":"platform"}' },
});
add("rollup-missing", ["rollup", "absent.json"]);

// fix, upgrade
// Without --actions, and with --runtime, the new Node.js version follows the clock.
each("fix", ["fix", repo, "--actions"], {
  "dry-run": ["--dry-run"],
  json: ["--json"],
  branch: ["--branch"],
  "branch-json": ["--branch", "--json"],
  verify: ["--verify"],
  "verify-branch": ["--verify", "--branch"],
  show: ["--show", "--no-animation"],
  "with-runtime": ["--runtime", "node"],
});
for (const name of readdirSync("examples/codemods")) {
  each(`fix-codemod-${name}`, ["fix", `examples/codemods/${name}`], { patch: ["--dry-run"], json: ["--json"] });
}
add("fix-kube-version", ["fix", `${fixtures}/kubernetes/positive`, "--kube-version", "1.25"]);
for (const name of ["container", "github-actions", "kubernetes", "terraform", "shell"]) {
  add(`fix-ecosystem-${name}`, ["fix", `${fixtures}/${name}/${name === "github-actions" ? "matrix-node/" : ""}positive`, "--json"]);
}
add("fix-runtime-bad", ["fix", repo, "--runtime", "cobol"]);
add("fix-branch-no-git", ["fix", app, "--branch"]);
each("upgrade", ["upgrade", "nodejs", "24", repo], { "dry-run": ["--dry-run"], write: [] });
add("upgrade-usage", ["upgrade", "nodejs"]);

// Project setup files
each("badge", ["badge", repo], {
  shields: ["--shields"],
  markdown: ["--snippet", "markdown"],
  html: ["--snippet", "html"],
  rst: ["--snippet", "rst"],
  repo: ["--snippet", "markdown", "--repo", "acme/other", "--branch", "dev"],
  bad: ["--snippet", "pdf"],
});
add("renovate-preset", ["renovate-preset", demo]);
add("dependabot-config", ["dependabot-config", demo]);
each("init", ["init", repo], {
  "dry-run": ["--dry-run"],
  yes: ["--yes"],
  agents: ["--agents"],
  "agents-dry-run": ["--agents", "--dry-run"],
  "agents-file": ["--agents", "--file", "CLAUDE.md"],
  hooks: ["--hooks"],
  "hooks-dry-run": ["--hooks", "--dry-run"],
  "hooks-list": ["--hooks", "--list"],
  "hooks-remove": ["--hooks", "--remove"],
  "ci-observe": ["--ci", "observe", "--dry-run"],
  "ci-protect": ["--ci", "protect", "--yes"],
  "ci-enforce": ["--ci", "enforce", "--dry-run"],
  "ci-remove": ["--ci", "remove", "--dry-run"],
  "clear-agent-memory": ["--clear-agent-memory"],
});
add("init-agent", ["init", "agent", repo, "--dry-run"]);
add("init-personal", ["init", "--personal", "--yes"]);
add("init-personal-dry-run", ["init", "--personal", "--dry-run"]);
const hosts = ["claude-code", "codex", "cursor", "gemini", "copilot", "cline", "devin"];
for (const host of hosts) add(`init-hooks-for-${host}`, ["init", "--hooks-for", host, repo]);
add("init-hooks-for-unknown", ["init", "--hooks-for", "emacs", repo]);
add("setup-dry-run", ["setup", repo, "--dry-run"]);
add("setup-proposal", ["setup", repo, "--proposal", "--output", "proposal"]);
const rule = "npm.package.request.deprecated";
const manifest = (dependencies) => JSON.stringify({ name: "fixture", dependencies });
const checkout = {
  files: {
    "package.json": '{"name":"@velella/offing"}',
    "src/detectors/index.ts": "",
    [`tests/fixtures/${rule}/match/package.json`]: manifest({ request: "2.88.2" }),
    [`tests/fixtures/${rule}/clean/package.json`]: manifest({ undici: "7.0.0" }),
  },
};
add("new-detector", ["new-detector", "my-lang", "--ecosystem", "my-lang"], checkout);
add("new-detector-bad", ["new-detector", "My Lang"]);
add("new-detector-outside", ["new-detector", "my-lang"]);
add("new-fixtures", ["new-fixtures", "npm.package.node-sass.deprecated"], checkout);
add("new-fixtures-unknown", ["new-fixtures", "npm.package.nothing.deprecated"], checkout);
add("new-fixtures-outside", ["new-fixtures", rule]);
add("rules-test", ["rules", "test", rule], checkout);
add("rules-test-missing", ["rules", "test", rule]);
add("rules-usage", ["rules"]);

// Findings, issues, snippets, guard
for (const command of ["explain", "context"]) {
  each(command, [command, finding, demo], textAndJson);
  add(`${command}-unknown`, [command, "npm.nothing:package.json:1", demo]);
  add(`${command}-usage`, [command]);
}
add("report-issue", ["report-issue", finding, demo]);
add("report-issue-output", ["report-issue", finding, demo, "--output", "issue.md"]);
const dockerfile = { stdin: "FROM node:16\nRUN npm ci\n" };
// The JSON for an image suggests a version that follows the clock.
add("check-snippet-image", ["check-snippet", "--path", "Dockerfile"], dockerfile);
const packages = '{"dependencies":{"request":"2.88.2"}}';
each("check-snippet", ["check-snippet", "--path", "package.json"], textAndJson, { stdin: packages });
add("check-snippet-clean", ["check-snippet", "--path", "Dockerfile"], { stdin: "FROM node:24\n" });
add("check-snippet-usage", ["check-snippet"], dockerfile);
const answer = { stdin: `Use this:\n\n\`\`\`json package.json\n${packages}\n\`\`\`\n\nThen:\n\n\`\`\`sh\nnpm ci\n\`\`\`\n` };
each("check-snippet-markdown", ["check-snippet", "--markdown", "-"], textAndJson, answer);
add("guard-blocked", ["guard", "npm", "install", "request"]);
add("guard-usage", ["guard"]);
add("guard-unknown-manager", ["guard", "brew", "install", "node"]);
const guard = (name, request) =>
  add(`guard-protocol-${name}`, ["guard", "--protocol"], {
    stdin: JSON.stringify({ schemaVersion: "offing.agent-guard.request.v1", ...request }),
  });
guard("purl", { purl: "pkg:npm/request@2.88.2" });
guard("purl-clean", { purl: "pkg:npm/undici@7.0.0" });
guard("snippet", { snippet: { path: "package.json", content: packages }, context: { failOn: "medium" } });
guard("both", { purl: "pkg:npm/request@2.88.2", snippet: { path: "Dockerfile", content: "" } });
add("guard-protocol-bad", ["guard", "--protocol"], { stdin: "{" });

// Agent hooks. Each payload names a path that the port must resolve; the edit is in the payload itself.
for (const host of ["claude-code", "codex", "cursor"]) {
  const payload = readFileSync(`${fixtures}/hook-payloads/${host}.json`, "utf8")
    .replaceAll("/Users/dev/app/", "")
    .replaceAll("/Users/dev/app", ".");
  add(`hook-${host}`, ["hook", host], { stdin: payload, files: { Dockerfile: "FROM node:16\nWORKDIR /app\n" } });
}
for (const host of hosts) {
  add(`hook-${host}-malformed`, ["hook", host], { stdin: "{" });
  add(`hook-session-start-${host}`, ["hook", "session-start", host], { stdin: "{}" });
}
add("hook-session-end", ["hook", "session-end", "claude-code"], { stdin: '{"session_id":"s1"}' });
add("hook-unknown", ["hook", "emacs"], { stdin: "{}" });

// Usage log, watch, prompt, data, capabilities, completions, doctor, verify, config
const usage = '{"at":"2026-12-30T00:00:00.000Z","purl":"pkg:npm/request","version":"2.88.2","status":"affected","severity":"medium","ruleIds":["npm.package.request.deprecated"]}\nnot json\n';
add("usage-off", ["usage"]);
each("usage", ["usage", "--file", "usage.jsonl"], textAndJson, { files: { "usage.jsonl": usage } });
add("usage-session-off", ["usage", "--session", "s1"]);
const watched = { files: { "home/.config/offing/watch.json": '{"projects":["examples/demo"],"seen":[],"summaries":{}}' } };
add("watch-add", ["watch", "add", demo]);
add("watch-list-empty", ["watch", "list"]);
each("watch-list", ["watch", "list"], textAndJson, watched);
each("watch-run", ["watch", "run"], { ...textAndJson, weekly: ["--weekly"] }, watched);
each("watch-board", ["watch", "--board"], textAndJson, watched);
add("watch-remove", ["watch", "remove", demo], watched);
each("prompt", ["prompt", demo], { text: [], json: ["--format", "json"], symbol: ["--symbol", "EOL:"] });
each("data-status", ["data", "status"], textAndJson);
each("data-update-offline", ["data", "update"], textAndJson);
each("capabilities", ["capabilities"], textAndJson);
for (const shell of ["bash", "zsh", "fish", "tcsh"]) add(`completions-${shell}`, ["completions", shell]);
each("doctor", ["doctor", repo], { ...textAndJson, ci: ["--ci"], tests: ["--tests"], "tests-json": ["--tests", "--json"] });
add("verify-install", ["verify"]);
for (const file of ["valid", "invalid"]) {
  const files = { "project/.offing.json": readFileSync(`${fixtures}/config-validate/${file}.json`, "utf8") };
  each(`config-validate-${file}`, ["config", "validate", "project"], textAndJson, { files });
}
add("config-validate-none", ["config", "validate", demo]);
add("drivers-list", ["drivers", "list"]);
add("drivers-test-replay", ["drivers", "test", "replay"]);
add("drivers-test-unknown", ["drivers", "test", "absent"]);

// Policy
const organization = readFileSync("templates/fleet-policy/organization.json", "utf8");
const policy = {
  files: {
    "governed/org.json": organization,
    "governed/.offing.json": '{"extends":"org.json","policy":{"rules":[{"id":"runtime","days-left":60}]}}',
    "governed/package.json": '{"name":"governed","engines":{"node":"16"}}',
    "loosened/org.json": organization,
    "loosened/.offing.json": '{"extends":"org.json","policy":{"rules":[{"id":"runtime","days-left":3}]}}',
  },
};
add("policy-validate", ["policy", "validate", "governed", ...today], policy);
add("policy-validate-loosened", ["policy", "validate", "loosened", ...today], policy);
add("policy-explain", ["policy", "explain", "runtime", "governed", ...today], policy);
add("policy-explain-unknown", ["policy", "explain", "absent", "governed", ...today], policy);
add("policy-pull", ["policy", "pull", "governed"], policy);
add("scan-policy", ["scan", "governed", "--json", ...asOf], policy);
add("policy-validate-none", ["policy", "validate", demo, ...today]);

// SBOM, attestations, release gates, exports
add("sbom-enrich-cyclonedx", ["sbom", "enrich", "examples/sbom/image.cdx.json"]);
add("sbom-enrich-spdx", ["sbom", "enrich", "examples/sbom/repository.spdx.json"]);
add("sbom-enrich-missing", ["sbom", "enrich", "absent.json"]);
const subject = `sha256:${"a".repeat(64)}`;
add("attest", ["attest", demo, "--subject", subject]);
add("attest-sbom", ["attest", "--subject", subject, "--sbom", `${fixtures}/attestation/bom.cdx.json`]);
add("attest-no-subject", ["attest", demo]);
const attestation = JSON.parse(readFileSync("docs/spec/lifecycle-attestation/conformance/fixtures.json", "utf8"));
add("attest-check", ["attest", "check", "statement.json", "--today", attestation.today], {
  files: { "statement.json": JSON.stringify(attestation.statement) },
});
add("attest-check-bad", ["attest", "check", "examples/receipts/receipt.json", ...today]);
const blocked = `${fixtures}/release-gate/blocked.cdx.json`;
for (const [name, target] of Object.entries({ path: [app], sbom: ["--sbom", blocked] })) {
  each(`release-gate-${name}`, ["release-gate", ...target, "--within-days", "30", ...today], {
    ...textAndJson,
    sarif: ["--format", "sarif"],
    "no-data-fail": ["--no-data", "fail"],
  });
}
add("release-gate-until", ["release-gate", app, "--support-until", "2027-12-31", ...today]);
add("release-gate-usage", ["release-gate"]);
add("rollback-readiness-usage", ["rollback-readiness"]);
// These two read the repository in the working directory, so reset.mjs makes it one.
const inRepo = { files: { "git-here": "" } };
add("release-gate-ref", ["release-gate", "HEAD", ...today], inRepo);
each("rollback-readiness", ["rollback-readiness", "HEAD", "--candidate", "clean", ...today], textAndJson, inRepo);
add("export-cle", ["export", "--format", "cle"]);
add("export-portal", ["export", "--format", "portal", demo, app]);
add("export-bad", ["export", "--format", "pdf"]);

// Campaigns and dashboards
const campaign = `${fixtures}/campaign-20`;
each("campaign-plan", ["campaign", "plan", `${campaign}/campaign.json`, "--fleet", `${campaign}/fleet.json`], textAndJson);
each("campaign-status", ["campaign", "status", `${campaign}/state.json`], textAndJson);
for (const action of ["pause", "resume", "cancel"]) {
  add(`campaign-${action}`, ["campaign", action, `${campaign}/state.json`]);
  add(`campaign-${action}-plan`, ["campaign", action, `${campaign}/plan.json`, "--json"]);
}
add("campaign-retry-failed", ["campaign", "retry", `${campaign}/state.json`, "--failed", "--json"]);
add("campaign-run-missing-inputs", ["campaign", "run", `${campaign}/plan.json`, "--inputs", "absent.json"]);
add("campaign-status-bad", ["campaign", "status", `${campaign}/campaign.json`]);
add("campaign-board", ["campaign-board", `${fixtures}/campaign-board/synthetic-state.json`, "--out", "out"]);
add("org-dashboard", ["org-dashboard", "examples/forecast/fleet.json", "--out", "out"]);
add("fleet-usage", ["fleet"]);
add("fleet-bad-pins", ["fleet", "--repos", "pins.txt", "--json"], { files: { "pins.txt": "not a pin\n" } });

// Autopilot, migrate, codemods, proofs
const turns = {
  files: { "turns.json": '{"schemaVersion":"offing.agent-replay.v1","turns":[{".nvmrc":"24\\n"}]}' },
};
// --dry-run prints a plan as of today, so it is not recorded.
each("autopilot", ["autopilot", repo], {
  prepare: ["--prepare"],
  "test-only": ["--test-only"],
  undo: ["--undo"],
  "bad-wave": ["--prepare", "--wave", "900"],
});
add("autopilot-replay", ["autopilot", repo, "--run-replay", "turns.json"], turns);
add("migrate-replay", ["migrate", "nodejs.runtime.eol-20:.nvmrc:1", repo, "--driver", "replay", "--replay", "turns.json"], turns);
add("migrate-unknown-finding", ["migrate", "absent", repo, "--driver", "replay", "--replay", "turns.json"], turns);
add("migrate-usage", ["migrate"]);
add("codemod-test", ["codemod", "test", "docs/spec/codemod/example"]);
add("codemod-test-missing", ["codemod", "test", "absent"]);
add("codemod-usage", ["codemod"]);
add("proof-verify-bad", ["proof", "verify", "examples/receipts/receipt.json"]);
add("proof-verify-missing", ["proof", "verify", "absent.json"]);

// MCP and LSP sessions over stdin
const rpc = (messages) => messages.map((message) => `${JSON.stringify({ jsonrpc: "2.0", ...message })}\n`).join("");
const initialize = [
  {
    id: 0,
    method: "initialize",
    params: { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "recording", version: "1" } },
  },
  { method: "notifications/initialized" },
];
const mcp = (name, messages, extra = {}) => add(`mcp-${name}`, ["mcp"], { ...extra, stdin: rpc([...initialize, ...messages]) });
mcp("initialize", []);
mcp("lists", ["tools/list", "resources/list", "resources/templates/list", "prompts/list"].map((method, id) => ({ id: id + 1, method })));
mcp("unknown-tool", [{ id: 1, method: "tools/call", params: { name: "absent", arguments: {} } }]);
const recorded = `${fixtures}/mcp`;
// These answer as of today: the first two in every case, the others when they suggest a Node.js version.
const undated = ["check_snippet.json", "stack_context.json", "scan_repository.json", "verify_migration.json"];
for (const file of readdirSync(recorded).filter((name) => name.endsWith(".json") && !undated.includes(name))) {
  const { request, before = [] } = JSON.parse(
    readFileSync(`${recorded}/${file}`, "utf8").replaceAll("<repository>", `${recorded}/repository`),
  );
  mcp(
    file.slice(0, -".json".length).replaceAll("_", "-"),
    [...before.map((call) => call.request ?? call), request].map((params, id) => ({ id: id + 1, method: "tools/call", params })),
  );
}
const call = (id, name, args) => ({ id, method: "tools/call", params: { name, arguments: args } });
const project = { files: { "project/package.json": packages, "project/index.js": 'require("request");\n' } };
const scan = call(1, "scan_repository", { repository_path: "project" });
const observed = { repository_path: "project", finding_id: "npm.package.request.deprecated:package.json:1" };
mcp("scan-repository", [scan], project);
mcp("verify-migration", [scan, call(2, "verify_migration", observed)], project);
mcp("check-snippet", [call(1, "check_snippet", { path: "package.json", content: packages })]);
const frame = (message) => {
  const body = JSON.stringify({ jsonrpc: "2.0", ...message });
  return `Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`;
};
const uri = "file:///project/Dockerfile";
const lsp = (name, messages) =>
  add(`lsp-${name}`, ["lsp"], {
    stdin: [
      { id: 0, method: "initialize", params: { processId: null, rootUri: null, capabilities: {} } },
      { method: "initialized", params: {} },
      ...messages,
      { id: 99, method: "shutdown" },
      { method: "exit" },
    ]
      .map(frame)
      .join(""),
  });
const open = {
  method: "textDocument/didOpen",
  params: { textDocument: { uri, languageId: "dockerfile", version: 1, text: "FROM node:16\n" } },
};
const position = { textDocument: { uri }, position: { line: 0, character: 6 } };
lsp("initialize", []);
lsp("open", [open]);
lsp("hover", [open, { id: 1, method: "textDocument/hover", params: position }]);
