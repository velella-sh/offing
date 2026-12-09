import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { test } from "node:test";

import {
  ALLOWLIST_PATH,
  ALLOWLIST_SCHEMA,
  CHECKER_PATH,
  MAX_EXPIRY,
  compareAllowlists,
  evaluateAgainst,
  evaluateQuality,
  measureFile,
  parseAllowlist,
  readGitFile,
  readRepository,
  type Allowlist,
  type FileMeasure,
  type Finding,
  type QualityInput,
} from "../tools/check-quality.js";

const REPO_ROOT = resolve(import.meta.dirname, "../..");
const SCRIPT = resolve(import.meta.dirname, "../tools/check-quality.js");
const TODAY = "2026-11-02";
const DEBT = { owner: "#2041", expires: MAX_EXPIRY, reason: "Measured for a test." };

const EMPTY: Allowlist = {
  schemaVersion: ALLOWLIST_SCHEMA,
  fileSize: [],
  functionLength: [],
  complexity: [],
  asUnknownAs: [],
  nonNull: [],
  boundaries: [],
  audit: [],
};

function input(overrides: Partial<QualityInput> = {}): QualityInput {
  return { files: [], allowlist: EMPTY, allowlistProblems: [], today: TODAY, ...overrides };
}

function fillers(): FileMeasure[] {
  return ["a", "b", "c"].map((name) => measureFile(`src/filler-${name}.ts`, "export {};\n"));
}

/** A function with `branches` + 1 cyclomatic complexity and few enough lines to pass the length check. */
function tangled(branches: number): string {
  return `export function tangled(a: number) {\n${"  if (a) a++;\n".repeat(branches)}  return a;\n}\n`;
}

function messagesFor(findings: Finding[], check: string): string {
  return findings
    .filter((finding) => finding.check === check)
    .map((finding) => `${finding.location}: ${finding.message}`)
    .join("\n");
}

test("parseAllowlist keeps every section's typed fields", () => {
  const { allowlist, problems } = parseAllowlist({
    schemaVersion: ALLOWLIST_SCHEMA,
    fileSize: [{ ...DEBT, file: "src/a.ts", lines: 900 }],
    functionLength: [{ ...DEBT, file: "src/a.ts", function: "f", lines: 60 }],
    complexity: [{ ...DEBT, file: "src/a.ts", function: "f", complexity: 20 }],
    asUnknownAs: [{ ...DEBT, file: "src/a.ts", count: 2 }],
    nonNull: [{ ...DEBT, file: "src/a.ts", count: 3 }],
    boundaries: [{ ...DEBT, file: "src/detectors/x.ts", rule: "no-network", count: 1 }],
    audit: [{ ...DEBT, advisory: "GHSA-x", package: "lodash" }],
  });
  assert.deepEqual(problems, []);
  assert.deepEqual(allowlist.complexity, [{ ...DEBT, file: "src/a.ts", function: "f", complexity: 20 }]);
  assert.deepEqual(allowlist.boundaries, [{ ...DEBT, file: "src/detectors/x.ts", rule: "no-network", count: 1 }]);
  assert.equal(allowlist.audit[0]?.advisory, "GHSA-x");
});

test("a median file over the target fails, and a size entry for a missing file is stale", () => {
  const files = ["a", "b", "c"].map((name) => measureFile(`src/${name}.ts`, "const x = 1;\n".repeat(400)));
  const findings = evaluateQuality(
    input({ files, allowlist: { ...EMPTY, fileSize: [{ ...DEBT, file: "src/gone.ts", lines: 900 }] } }),
  );
  const text = messagesFor(findings, "file-size");
  assert.match(text, /src\/\*\*\/\*\.ts: median file is 400 lines; the target is 300 or fewer/);
  assert.match(text, /src\/gone\.ts: the file no longer exists; remove this allowlist entry/);
});

test("a complexity entry is a ceiling: it may shrink, never grow, and must still name a real function", () => {
  const entry = { ...DEBT, file: "src/t.ts", function: "tangled", complexity: 18 };
  const run = (branches: number, today = TODAY) =>
    messagesFor(
      evaluateQuality(
        input({
          today,
          files: [...fillers(), measureFile("src/t.ts", tangled(branches))],
          allowlist: { ...EMPTY, complexity: [entry] },
        }),
      ),
      "complexity",
    );

  assert.equal(run(17), "");
  assert.match(run(19), /src\/t\.ts tangled: complexity grew from 18 to 20; the allowlist is a ceiling/);
  assert.match(run(16), /complexity is now 17; set this entry to 17/);
  assert.match(run(10), /is now at or under 15; remove this allowlist entry/);
  assert.match(run(17, "2027-02-01"), /expired on 2027-01-26/);

  const missing = messagesFor(
    evaluateQuality(
      input({
        files: fillers(),
        allowlist: { ...EMPTY, complexity: [{ ...entry, file: "src/gone.ts" }] },
      }),
    ),
    "complexity",
  );
  assert.match(missing, /src\/gone\.ts tangled: no such function; remove this allowlist entry/);
});

test("a boundary violation fails without an entry and is a counted ceiling with one", () => {
  const detector = measureFile("src/detectors/x.ts", 'export const f = () => fetch("https://example.com");\n');
  const rule = [...detector.boundary.keys()][0];
  assert.ok(rule, "the detector breaks a boundary rule");
  const run = (allowlist: Allowlist, today = TODAY) =>
    messagesFor(evaluateQuality(input({ today, files: [...fillers(), detector], allowlist })), "boundaries");

  assert.match(
    run(EMPTY),
    new RegExp(`src/detectors/x\\.ts: breaks rule \`${rule}\` \\(1\\); move the code to the layer that owns it`),
  );
  const entry = { ...DEBT, file: "src/detectors/x.ts", rule, count: 1 };
  assert.equal(run({ ...EMPTY, boundaries: [entry] }), "");
  assert.match(run({ ...EMPTY, boundaries: [{ ...entry, count: 3 }] }), /violations is now 1; set this entry to 1/);
  assert.match(run({ ...EMPTY, boundaries: [entry] }, "2027-02-01"), /expired on 2027-01-26/);
  assert.match(
    run({ ...EMPTY, boundaries: [{ ...entry, file: "src/detectors/clean.ts" }] }),
    new RegExp(`src/detectors/clean\\.ts ${rule}: no violation remains; remove this allowlist entry`),
  );
});

test("a moderate advisory needs an entry, and an entry for an advisory no longer reported is stale", () => {
  const findings = evaluateQuality(
    input({
      today: "2027-02-01",
      audit: [{ id: "GHSA-new", package: "left-pad", severity: "moderate" }],
      allowlist: { ...EMPTY, audit: [{ ...DEBT, advisory: "GHSA-old", package: "lodash" }] },
    }),
  );
  const text = messagesFor(findings, "security");
  assert.match(text, /left-pad: moderate advisory GHSA-new is not allowlisted/);
  assert.match(text, /GHSA-old: no longer reported; remove this allowlist entry/);
  assert.match(text, /GHSA-old: the allowlist entry expired on 2027-01-26/);
});

test("the gate comparison refuses a later expiry and a removed owner", () => {
  const base: Allowlist = { ...EMPTY, audit: [{ ...DEBT, expires: "2026-12-01", advisory: "GHSA-a", package: "a" }] };
  const findings = compareAllowlists(base, {
    ...EMPTY,
    audit: [{ ...DEBT, owner: "", expires: "2027-01-01", advisory: "GHSA-a", package: "a" }],
  });
  const text = findings.map((finding) => `${finding.location}: ${finding.message}`).join("\n");
  assert.match(text, /audit: GHSA-a: expiry moved later from 2026-12-01 to 2027-01-01/);
  assert.match(text, /audit: GHSA-a: owner #2041 was removed/);
});

async function withRepo(run: (root: string) => Promise<void>): Promise<void> {
  const root = await mkdtemp(join(tmpdir(), "offing-check-quality-"));
  try {
    await run(root);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

async function put(root: string, path: string, text: string): Promise<void> {
  await mkdir(dirname(join(root, path)), { recursive: true });
  await writeFile(join(root, path), text);
}

function git(root: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=t", "-c", "user.email=t@example.com", ...args], {
    cwd: root,
    stdio: "ignore",
  });
}

function allowlistJson(sections: Partial<Record<keyof Allowlist, unknown>> = {}): string {
  return `${JSON.stringify({ schemaVersion: ALLOWLIST_SCHEMA, ...sections }, null, 2)}\n`;
}

/** A repository whose committed allowlist and checker are the base ref the gate compares against. */
async function commitBase(root: string, allowlist: string, checker?: string): Promise<void> {
  await put(root, ALLOWLIST_PATH, allowlist);
  await put(root, CHECKER_PATH, checker ?? (await readFile(join(REPO_ROOT, CHECKER_PATH), "utf8")));
  git(root, "init", "-q");
  git(root, "add", ".");
  git(root, "commit", "-q", "-m", "base");
}

test("readRepository measures hand-written sources and reads the audit file it is given", async () => {
  await withRepo(async (root) => {
    await put(root, "src/a.ts", "export const a = 1;\n");
    await put(root, "src/vendor/skip.ts", "export const b = 2;\n");
    await put(root, "src/index.generated.ts", "export const c = 3;\n");
    await put(root, ALLOWLIST_PATH, allowlistJson());
    await put(
      root,
      "audit.json",
      JSON.stringify({
        vulnerabilities: {
          lodash: { severity: "low", via: [{ url: "https://github.com/advisories/GHSA-low", severity: "low" }] },
        },
      }),
    );
    const repository = await readRepository(root, TODAY, "audit.json");
    assert.deepEqual(
      repository.files.map((file) => file.path),
      ["src/a.ts"],
      "vendored and generated files are not measured",
    );
    assert.deepEqual(repository.audit, [{ id: "GHSA-low", package: "lodash", severity: "low" }]);
    assert.equal(repository.today, TODAY);
  });
});

test("readGitFile names the path and ref it could not read", async () => {
  await withRepo(async (root) => {
    await commitBase(root, allowlistJson());
    assert.match(readGitFile("HEAD", ALLOWLIST_PATH, root), /offing\.quality-allowlist\.v2/);
    assert.throws(
      () => readGitFile("no-such-ref", ALLOWLIST_PATH, root),
      /Cannot read benchmarks\/quality-allowlist\.json at "no-such-ref": .+\. Fetch it first/,
    );
  });
});

test("evaluateAgainst passes an unchanged tree and fails an allowlist entry added since the base", async () => {
  await withRepo(async (root) => {
    await commitBase(root, allowlistJson({ fileSize: [] }));
    assert.deepEqual(await evaluateAgainst("HEAD", root), []);

    await put(root, ALLOWLIST_PATH, allowlistJson({ fileSize: [{ ...DEBT, file: "src/a.ts", lines: 900 }] }));
    const findings = await evaluateAgainst("HEAD", root);
    assert.deepEqual(
      findings.map((finding) => finding.location),
      ["fileSize: src/a.ts"],
    );
    assert.match(findings[0]?.message ?? "", /new allowlist entry/);
  });
});

test("an allowlist section the base ref lacks is new, so evaluateAgainst lets its entries through", async () => {
  await withRepo(async (root) => {
    await commitBase(root, allowlistJson());
    await put(root, ALLOWLIST_PATH, allowlistJson({ fileSize: [{ ...DEBT, file: "src/a.ts", lines: 900 }] }));
    assert.deepEqual(await evaluateAgainst("HEAD", root), []);
  });
});

test("evaluateAgainst reports an invalid base allowlist, a missing TARGETS table, and an invalid current allowlist", async () => {
  await withRepo(async (root) => {
    await commitBase(root, `${JSON.stringify({ schemaVersion: "old" })}\n`);
    const invalidBase = await evaluateAgainst("HEAD", root);
    assert.equal(invalidBase[0]?.check, "gate");
    assert.match(invalidBase[0]?.message ?? "", /base allowlist at HEAD is invalid: schemaVersion must be/);
  });

  await withRepo(async (root) => {
    await commitBase(root, allowlistJson(), "export const OTHER = 1;\n");
    assert.deepEqual(await evaluateAgainst("HEAD", root), [
      { check: "gate", location: CHECKER_PATH, message: "TARGETS table missing or incomplete at HEAD" },
    ]);
  });

  await withRepo(async (root) => {
    await commitBase(root, allowlistJson());
    await put(root, ALLOWLIST_PATH, allowlistJson({ fileSize: { not: "an array" } }));
    const current = await evaluateAgainst("HEAD", root);
    assert.equal(current[0]?.check, "allowlist");
    assert.equal(current[0]?.location, "fileSize");
    assert.match(current[0]?.message ?? "", /must be an array of objects/);
  });
});

function runCli(root: string, ...args: string[]) {
  const result = spawnSync(process.execPath, [SCRIPT, ...args], { cwd: root, encoding: "utf8" });
  return { status: result.status, stdout: result.stdout, stderr: result.stderr };
}

test("the command line passes a clean tree, prints the report, and fails an offender", async () => {
  await withRepo(async (root) => {
    await put(root, "src/a.ts", "export const a = 1;\n");
    await put(root, ALLOWLIST_PATH, allowlistJson());

    const clean = runCli(root, "--today", TODAY);
    assert.equal(clean.status, 0, clean.stderr);
    assert.equal(clean.stdout, "quality: 1 files, all targets hold\n");

    const report = runCli(root, "--report");
    assert.equal(report.status, 0, report.stderr);
    assert.match(report.stdout, /^complexity +0 /m);

    await put(root, "src/b.ts", "const a: any = 1;\n");
    const failing = runCli(root, "--today", TODAY);
    assert.equal(failing.status, 1);
    assert.match(failing.stderr, /src\/b\.ts/);
    assert.match(failing.stderr, /explicit `any`/);
  });
});

test("the command line checks --against a ref and reports a bad argument", async () => {
  await withRepo(async (root) => {
    await commitBase(root, allowlistJson({ fileSize: [] }));

    const holds = runCli(root, "--against", "HEAD");
    assert.equal(holds.status, 0, holds.stderr);
    assert.equal(holds.stdout, "quality gate: allowlist and TARGETS hold against HEAD\n");

    await put(root, ALLOWLIST_PATH, allowlistJson({ fileSize: [{ ...DEBT, file: "src/a.ts", lines: 900 }] }));
    const raised = runCli(root, "--against", "HEAD");
    assert.equal(raised.status, 1);
    assert.match(raised.stderr, /gate: fileSize: src\/a\.ts: new allowlist entry/);

    const bad = runCli(root, "--audit");
    assert.equal(bad.status, 1);
    assert.equal(bad.stderr, "--audit needs a file path\n");
  });
});
