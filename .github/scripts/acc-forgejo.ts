// Starts a pinned Forgejo and runner in Docker, runs templates/forgejo/offing.yml on a pull request, and checks
// that the Offing comment and commit status appear. Called by `.github/workflows/forgejo.yml`.
//
//   npm run build && npm run build:action
//   node .github/scripts/acc-forgejo.ts [--action https://github.com/velella-sh/offing@vX.Y.Z] [--evidence <file>]
//
// Without --action it tests this checkout's action.yml and dist/action. The runner gets the host Docker socket.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

const FORGEJO_IMAGE =
  "codeberg.org/forgejo/forgejo:17.0.5@sha256:cc87192575a363d76959d00d45a59d6412e965b48f06d43dca326fbbfaa0a8c5";
const RUNNER_IMAGE =
  "data.forgejo.org/forgejo/runner:12.13.3@sha256:89b58bbed7d829a0a9f50044440c6d7139df656fdb0e47767c1d7b46e48da3ac";
const TEMPLATE = "templates/forgejo/offing.yml";
const USER = "offing";

const flag = (name: string): string | undefined => {
  const index = process.argv.indexOf(name);
  return index === -1 ? undefined : process.argv[index + 1];
};

const id = `offing-forgejo-${process.pid}`;
const server = `${id}-server`;
const runner = `${id}-runner`;
const work = mkdtempSync(join(tmpdir(), `${id}-`));

const run = (command: string, args: readonly string[], cwd?: string): string =>
  execFileSync(command, args, { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();
const docker = (...args: string[]): string => run("docker", args);
const forgejo = (...args: string[]): string => docker("exec", "-u", "git", server, "forgejo", ...args);

async function until<T>(what: string, attempt: () => Promise<T | undefined>, seconds = 300): Promise<T> {
  const end = Date.now() + seconds * 1000;
  while (Date.now() < end) {
    const value = await attempt().catch(() => undefined);
    if (value !== undefined) return value;
    await new Promise((done) => setTimeout(done, 3000));
  }
  throw new Error(`Timed out waiting for ${what}.`);
}

async function main(): Promise<void> {
  docker("network", "create", id);
  docker(
    ...["run", "-d", "--name", server, "--network", id, "--network-alias", "forgejo", "-p", "127.0.0.1::3000"],
    ...["-e", "FORGEJO__security__INSTALL_LOCK=true", "-e", "FORGEJO__server__ROOT_URL=http://forgejo:3000/"],
    ...["-e", "FORGEJO__actions__ENABLED=true", FORGEJO_IMAGE],
  );
  const host = docker("port", server, "3000/tcp").split("\n")[0]!;
  const base = `http://${host}`;
  await until("Forgejo", async () => ((await fetch(`${base}/api/healthz`)).ok ? true : undefined));

  const password = randomBytes(18).toString("base64url");
  forgejo(
    ...["admin", "user", "create", "--admin", "--username", USER, "--password", password],
    ...["--email", "offing@example.invalid", "--must-change-password=false"],
  );
  const token = forgejo("admin", "user", "generate-access-token", "-u", USER, "--scopes", "all", "--raw");
  const registration = forgejo("actions", "generate-runner-token");

  const config = `container:\n  network: ${id}\n`;
  const start = [
    `printf '%s' "$CONFIG" > config.yml`,
    `forgejo-runner register --no-interactive --instance http://forgejo:3000 --token "$REGISTRATION" --name ci --labels ubuntu-latest:docker://node:24-bookworm`,
    `exec forgejo-runner daemon --config config.yml`,
  ].join(" && ");
  docker(
    ...["run", "-d", "--name", runner, "--network", id, "--user", "root"],
    ...["-v", "/var/run/docker.sock:/var/run/docker.sock", "-e", `CONFIG=${config}`],
    ...["-e", `REGISTRATION=${registration}`, RUNNER_IMAGE, "sh", "-c", start],
  );

  const api = async (path: string, body?: unknown, method = body === undefined ? "GET" : "POST"): Promise<unknown> => {
    const response = await fetch(`${base}/api/v1${path}`, {
      method,
      headers: { authorization: `token ${token}`, "content-type": "application/json" },
      ...(body === undefined ? {} : { body: JSON.stringify(body) }),
    });
    const text = await response.text();
    assert.ok(response.ok, `${method} ${path} failed with ${response.status}: ${text}`);
    return text ? JSON.parse(text) : undefined;
  };

  const publish = async (name: string, directory: string, branch: string): Promise<void> => {
    const remote = `http://${USER}:${token}@${host}/${USER}/${name}.git`;
    const git = (...args: string[]) =>
      run("git", ["-c", "user.name=Offing", "-c", "user.email=offing@example.invalid", ...args], directory);
    git("add", "--all", "--force");
    git("commit", "-m", branch);
    git("push", remote, `HEAD:refs/heads/${branch}`);
  };
  const repository = async (name: string): Promise<string> => {
    await api("/user/repos", { name, default_branch: "main", private: false });
    // New Forgejo repositories may start with these units off.
    await api(`/repos/${USER}/${name}`, { has_pull_requests: true, has_actions: true }, "PATCH");
    const directory = join(work, name);
    mkdirSync(directory);
    run("git", ["init", "--initial-branch=main"], directory);
    return directory;
  };

  let action = flag("--action");
  if (!action) {
    const directory = await repository("action");
    cpSync("action.yml", join(directory, "action.yml"));
    cpSync("dist/action", join(directory, "dist/action"), { recursive: true });
    await publish("action", directory, "main");
    action = `http://forgejo:3000/${USER}/action@main`;
  }

  const sample = await repository("sample");
  const template = readFileSync(TEMPLATE, "utf8");
  const step = /https:\/\/github\.com\/velella-sh\/offing@\S+/;
  // --action may name the reference the template already has, so check the step, not that the text changed.
  assert.match(template, step, `${TEMPLATE} has no velella-sh/offing step`);
  const workflow = template.replace(step, action);
  const file = join(sample, ".forgejo/workflows/offing.yml");
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, workflow);
  await publish("sample", sample, "main");
  // Node 16 is past end of life, so the gate fails and both the comment and a failed status have content.
  writeFileSync(join(sample, "Dockerfile"), "FROM node:16\n");
  await publish("sample", sample, "change");
  // Forgejo marks the repository non-empty after the push returns, and refuses pull requests until then.
  const pull = await until(
    "the pull request",
    async () =>
      (await api(`/repos/${USER}/sample/pulls`, { head: "change", base: "main", title: "Change" })) as {
        number: number;
        head: { sha: string };
      },
    60,
  );

  type Status = { context: string; status: string; description: string; target_url: string };
  const status = await until(
    "the offing commit status",
    async () => {
      const statuses = (await api(`/repos/${USER}/sample/statuses/${pull.head.sha}`)) as Status[];
      return statuses.find(({ context }) => context === "offing");
    },
    900,
  );
  assert.equal(status.status, "failure", status.description);
  const comments = (await api(`/repos/${USER}/sample/issues/${pull.number}/comments`)) as { body: string }[];
  const offing = comments.filter(({ body }) => body.startsWith("<!-- offing"));
  assert.equal(offing.length, 1, `expected one Offing comment, got ${offing.length}`);
  assert.match(offing[0]!.body, /Dockerfile/);

  const evidence = { forgejo: FORGEJO_IMAGE, runner: RUNNER_IMAGE, action, status, comment: offing[0]!.body };
  const output = flag("--evidence");
  if (output) writeFileSync(output, `${JSON.stringify(evidence, null, 2)}\n`);
  console.log(`Forgejo acceptance passed: comment on pull request and status "${status.description}".`);
}

function cleanUp(): void {
  for (const args of [
    ["rm", "-f", "-v", runner, server],
    ["network", "rm", id],
  ]) {
    try {
      docker(...args);
    } catch {
      // Nothing to remove.
    }
  }
  rmSync(work, { recursive: true, force: true });
}

try {
  await main();
} catch (error) {
  for (const container of [runner, server]) {
    try {
      console.error(`--- ${container}\n${docker("logs", "--tail", "200", container)}`);
    } catch {
      // The container never started.
    }
  }
  throw error;
} finally {
  cleanUp();
}
