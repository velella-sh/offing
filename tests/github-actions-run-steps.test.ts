import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { shellCommands } from "../src/detectors/github-actions-run-commands.js";
import { githubActionsDetector } from "../src/detectors/github-actions.js";

async function analyze(steps: string) {
  const root = await mkdtemp(join(tmpdir(), "offing-run-"));
  try {
    await mkdir(join(root, ".github", "workflows"), { recursive: true });
    await writeFile(join(root, ".github", "workflows", "ci.yml"), `jobs:\n  test:\n    steps:\n${steps}`);
    return await githubActionsDetector.analyze({ root });
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

const run = (script: string) => `      - run: |\n          ${script.split("\n").join("\n          ")}\n`;

const MATCHES: Array<[script: string, rule: string]> = [
  ["nvm install 14", "nodejs."],
  ["source ~/.nvm/nvm.sh && nvm use v14.17.0", "nodejs."],
  ["nvm install --no-progress 14 > /dev/null", "nodejs."],
  ["fnm install 14", "nodejs."],
  ["volta install node@14", "nodejs."],
  ["curl -fsSL https://deb.nodesource.com/setup_14.x | sudo -E bash -", "nodejs."],
  ["wget -qO- https://rpm.nodesource.com/setup_14.x | bash", "nodejs."],
  ["pyenv install -s 3.7.9", "python."],
  ["rbenv install 2.7.2", "ruby."],
  ["rvm install ruby-2.7", "ruby."],
  ["docker run --rm -v $PWD:/src -w /src golang:1.18 go test ./...", "container.golang."],
  ["sudo docker container run -it --name=x node:14", "container.node."],
  ["docker run `\n  node:14", "container.node."],
  ["docker run \\\n  --rm \\\n  -e A=1 \\\n  python:3.7", "container.python."],
  ["if true; then\n  v=$(docker run node:14 node -v)\nfi", "container.node."],
];

for (const [script, rule] of MATCHES) {
  test(`run script reports: ${JSON.stringify(script)}`, async () => {
    const { findings } = await analyze(run(script));
    assert.equal(findings.length, 1);
    assert.ok(findings[0]?.ruleId.startsWith(rule), findings[0]?.ruleId);
  });
}

const CLEAN = [
  'echo "nvm install 14"',
  "# nvm install 14 doesn't run",
  "cat <<'EOF' > setup.sh\nnvm install 14\nEOF",
  'git commit -m "\nnvm install 14\n"',
  "nvm install 99\nnvm install\nnvm use default\nnvm alias default 14",
  "docker run --unknown-option node:14 app:latest",
  "docker run my/app:14\ndocker build -t node:14 .\ndocker run $IMAGE",
  "echo https://deb.nodesource.com/setup_14.x",
  "rbenv install -s `cat .ruby-version`",
];

test("text that is not a literal command is left alone", async () => {
  for (const script of CLEAN) {
    const { findings, unclassified } = await analyze(run(script));
    assert.deepEqual(findings, [], script);
    assert.deepEqual(unclassified, [], script);
  }
  assert.deepEqual((await analyze("      - shell: python\n        run: nvm install 14\n")).findings, []);
});

test("a version that cannot be read is unclassified", async () => {
  const { findings, unclassified } = await analyze(run("nvm install ${{ matrix.node }}\nnvm install lts/*"));
  assert.deepEqual(findings, []);
  assert.deepEqual(
    unclassified?.map((entry) => entry.reference),
    ["nvm install ${{ matrix.node }}", "nvm install lts/*"],
  );
});

test("lines point at the command, and one finding stands for a line", async () => {
  const lines = async (steps: string) => (await analyze(steps)).findings.map((finding) => finding.location.line);
  assert.deepEqual(await lines(run("echo\nnvm install 14 && nvm use 14")), [6]);
  assert.deepEqual(await lines("      - run: nvm install 14\n"), [4]);
  assert.deepEqual(await lines("      - run: >\n          docker run\n          --rm\n          node:14\n"), [7]);
});

test("uses: docker:// images are judged as container images", async () => {
  const { findings } = await analyze("      - uses: docker://node:14\n      - uses: docker://ghcr.io/o/i:1\n");
  assert.deepEqual(
    findings.map((finding) => finding.location.line),
    [4],
  );
});

test("commands are split without expanding anything", () => {
  assert.deepEqual(
    shellCommands("A=1 sudo -E env 'x y' \"z\" a\\ b; ls").map((command) => command.words),
    [["env", "x y", "z", "a b"], ["ls"]],
  );
});

test("a floating image tag that spans supported and unsupported versions is unclassified", async () => {
  const { findings, unclassified } = await analyze(run("docker run python:3"));
  assert.deepEqual(findings, []);
  assert.deepEqual(
    unclassified?.map((entry) => entry.reference),
    ["python:3"],
  );
});
