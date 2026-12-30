// Records rust/app-cases/ from the TypeScript CLI of v0.1.9. See rust/README.md.
//   node rust/record.mjs build     builds the pinned CLI into rust/.original/
//   node rust/record.mjs record    records every case in rust/cases.mjs
import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { delimiter, dirname, join, resolve } from "node:path";

// The commit tag v0.1.9 points at. It pins the code, and its lockfile pins the Ebb data.
const pin = "52da4272b3bb7ca75d0ce2c981af70c2c40c07d2";
const root = resolve(import.meta.dirname, "..");
const original = join(root, "rust/.original");
const run = (command, args, cwd, env = process.env) => execFileSync(command, args, { cwd, env, stdio: "inherit" });

function build() {
  rmSync(original, { recursive: true, force: true });
  // A clone, not `git archive`: the build needs folders that .gitattributes leaves out of archives.
  run("git", ["clone", "--quiet", "--shared", "--no-checkout", root, original], root);
  run("git", ["checkout", "--quiet", "--detach", pin], original);
  run("npm", ["ci", "--ignore-scripts", "--no-audit", "--no-fund"], original);
  run("npm", ["run", "build"], original);
}

async function record() {
  process.chdir(original);
  const { cases, folders } = await import("./cases.mjs");
  // `app record` also runs every `offing` command it finds in the repository's documentation, with the caller's home
  // folder. This folder holds the fixtures and no documentation, so only the listed cases run.
  const stage = join(root, "rust/.stage");
  rmSync(stage, { recursive: true, force: true });
  mkdirSync(join(stage, "home"), { recursive: true });
  mkdirSync(join(stage, "rust"));
  symlinkSync(original, join(stage, "rust/.original"));
  for (const script of ["reset.mjs", "dump.mjs", "stdin.mjs"]) cpSync(join(root, "rust", script), join(stage, "rust", script));
  for (const folder of folders) cpSync(folder, join(stage, folder), { recursive: true });
  const inputs = join(stage, "inputs.jsonl");
  writeFileSync(inputs, cases.map((entry) => `${JSON.stringify(entry)}\n`).join(""));
  const args = ["app", "record", ".", "--inputs", inputs, "--no-traps", "--timeout", "60"];
  args.push("--db-reset", "node rust/reset.mjs", "--db-dump", "node rust/dump.mjs");
  // What a run cannot repeat: the current time and the age of the data, durations, and folder names.
  // Markdown output escapes `-` and `.`.
  const varying = [
    "timestamps",
    String.raw`rundir=[^ "']*/offing-(agent|autopilot|migration-receipt)-\w+`,
    String.raw`markdownroot=\S*rust\\-anything\\-[^/]*/cwd`,
    String.raw`markdowntime=\d{4}\\-\d\d\\-\d\dT[\d:]+\\\.\d+Z`,
    String.raw`install=Location: \S+`,
    String.raw`dataage=\\*"ageDays\\*": ?\d+|Age: \d+ days|2026\\?-12\\?-30[^(\n]{0,40}\([^)\n]*\)`,
    String.raw`attested="builtOn": "[^"]+"|"daysLeftAtBuild": -?\d+`,
    String.raw`durations=(Median|p95): \S+ ms|"(median|p95|duration)Ms": [\d.]+`,
  ];
  args.push(...varying.flatMap((normalizer) => ["--normalize", normalizer]));
  args.push(...folders.flatMap((folder) => ["--fresh", folder]));
  args.push("--", "node", "--import", "./rust/stdin.mjs", "rust/.original/dist/src/cli.js");
  // Only node and the system's own tools: `doctor` and `init` report the agent hosts they find on PATH.
  const PATH = [dirname(process.execPath), "/usr/bin", "/bin"].join(delimiter);
  run(process.env.RUST_ANYTHING ?? "rust-anything", args, stage, { PATH, HOME: join(stage, "home") });
  rmSync(join(root, "rust/app-cases"), { recursive: true, force: true });
  cpSync(join(stage, "rust/app-cases"), join(root, "rust/app-cases"), { recursive: true });
}

const steps = { build, record };
const step = steps[process.argv[2]];
if (!step) throw new Error(`Usage: node rust/record.mjs <${Object.keys(steps).join("|")}>`);
await step();
