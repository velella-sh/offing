import assert from "node:assert/strict";
import { cp, mkdtemp, mkdir, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { after, test } from "node:test";

import { restoreFixtureNames } from "../src/fixture-names.js";
import { CLE_FILE_NAME, cleDetector, ingestCle } from "../src/cle-ingest.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import { CLE_SCHEMA } from "@velella/ebb/export/cle";
import { runCli } from "./cli-runner.js";

const packagesRoot = resolve("tests/fixtures/cle-ingest/packages");
const temporaryRoots: string[] = [];
/** Fixed scan time for deterministic scheduled vs reached checks. */
const SCAN_AT = "2025-06-15T12:00:00.000Z";

after(async () => {
  await Promise.all(temporaryRoots.map((root) => rm(root, { recursive: true, force: true })));
});

/** Copies committed package fixtures into a temporary `node_modules` tree (gitignores that path). */
async function installedFixture(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-cle-fixture-"));
  temporaryRoots.push(root);
  const modules = join(root, "node_modules");
  await mkdir(modules, { recursive: true });
  for (const name of ["legacy-widget", "current-widget"]) {
    await cp(join(packagesRoot, name), join(modules, name), { recursive: true });
  }
  await restoreFixtureNames(modules);
  return root;
}

async function packageWithCle(event: { type?: string; effective: string; version?: string }): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-cle-dated-"));
  temporaryRoots.push(root);
  const pkg = join(root, "node_modules", "dated-widget");
  await mkdir(pkg, { recursive: true });
  await writeFile(
    join(pkg, "package.json"),
    JSON.stringify({
      name: "dated-widget",
      version: event.version ?? "1.0.0",
    }),
  );
  await writeFile(
    join(pkg, CLE_FILE_NAME),
    JSON.stringify({
      $schema: CLE_SCHEMA,
      identifier: "pkg:npm/dated-widget",
      updatedAt: "2024-01-01T00:00:00Z",
      events: [
        {
          id: 1,
          type: event.type ?? "endOfLife",
          effective: event.effective,
          published: "2024-01-01T00:00:00Z",
          versions: [{ range: "vers:npm/*" }],
          description: "Dated CLE event for scheduled-vs-reached tests.",
        },
      ],
    }),
  );
  return root;
}

test("fixture package with CLE produces a finding with provenance", async () => {
  const root = await installedFixture();
  const findings = await ingestCle(root, { scannedAt: SCAN_AT });
  assert.equal(findings.length, 1);
  const finding = findings[0]!;
  assert.equal(finding.ruleId, "cle.endOfLife.npm-legacy-widget.2");
  assert.equal(finding.severity, "high");
  assert.equal(finding.deadline, "2024-01-01");
  assert.equal(finding.location.path, "node_modules/legacy-widget/cle.json");
  assert.equal(finding.location.line, 1);
  assert.match(finding.summary, /1\.x line is end of life/);
  assert.equal(finding.sources[0]!.title, "Maintainer CLE declaration");
  assert.equal(finding.sources[0]!.url, pathToFileURL(resolve(root, "node_modules/legacy-widget/cle.json")).href);
  assert.equal(finding.sources[1]!.url, "https://example.com/legacy-widget/eol");
  assert.deepEqual(await ingestCle(root, { scannedAt: SCAN_AT }), findings);
});

test("CLE detector is registered and reports the fixture through a repository scan", async () => {
  assert.ok(builtInDetectors.some((detector) => detector.id === "cle"));
  assert.equal(cleDetector.id, "cle");
  assert.deepEqual(cleDetector.inputs?.fileNames, [CLE_FILE_NAME, "openeox.json", "package.json"]);
  const root = await installedFixture();
  const result = await scanRepository(root, [cleDetector]);
  assert.equal(result.findings.length, 1);
  assert.equal(result.findings[0]!.detector, "cle");
  assert.equal(result.findings[0]!.ruleId, "cle.endOfLife.npm-legacy-widget.2");
  assert.equal(result.findings[0]!.severity, "high");
});

test("past, future, and exactly-equal effective dates follow decision 0010 severity", async () => {
  const past = await packageWithCle({ effective: "2024-01-01T00:00:00Z" });
  const [pastFinding] = await ingestCle(past, { scannedAt: SCAN_AT });
  assert.equal(pastFinding!.severity, "high");
  assert.equal(pastFinding!.deadline, "2024-01-01");
  assert.match(pastFinding!.summary, /Effective 2024-01-01/);
  assert.match(pastFinding!.title, /^End of life \(maintainer CLE\)$/);

  const future = await packageWithCle({ effective: "2026-01-01T00:00:00Z" });
  const [futureFinding] = await ingestCle(future, { scannedAt: SCAN_AT });
  assert.equal(futureFinding!.severity, "low");
  assert.equal(futureFinding!.deadline, "2026-01-01");
  assert.equal(futureFinding!.ruleId, pastFinding!.ruleId);
  assert.match(futureFinding!.summary, /Scheduled for 2026-01-01/);
  assert.match(futureFinding!.title, /scheduled/);
  // Finding identity (rule id + path) does not depend on the clock.
  assert.equal(futureFinding!.id, pastFinding!.id);

  const equal = await packageWithCle({ effective: SCAN_AT });
  const [equalFinding] = await ingestCle(equal, { scannedAt: SCAN_AT });
  assert.equal(equalFinding!.severity, "high");
  assert.equal(equalFinding!.deadline, "2025-06-15");
  assert.match(equalFinding!.summary, /Effective 2025-06-15/);
});

test("packages without cle.json produce no finding and no error", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-cle-no-cle-"));
  temporaryRoots.push(root);
  const onlyManifest = join(root, "node_modules", "plain-pkg");
  await mkdir(onlyManifest, { recursive: true });
  await writeFile(join(onlyManifest, "package.json"), JSON.stringify({ name: "plain-pkg", version: "1.0.0" }));

  const invalidManifest = join(root, "node_modules", "broken-pkg");
  await mkdir(invalidManifest, { recursive: true });
  await writeFile(join(invalidManifest, "package.json"), "{ not json");

  assert.deepEqual(await ingestCle(root, { scannedAt: SCAN_AT }), []);
  assert.deepEqual(await cleDetector.scan({ root, scannedAt: SCAN_AT }), []);
});

test("mismatched identifier, unsupported schema, and non-matching versions produce no finding", async () => {
  const directory = await mkdtemp(join(tmpdir(), "offing-cle-ingest-"));
  temporaryRoots.push(directory);
  const pkg = join(directory, "node_modules", "other");
  await mkdir(pkg, { recursive: true });
  await writeFile(join(pkg, "package.json"), JSON.stringify({ name: "other", version: "1.0.0" }));
  await writeFile(
    join(pkg, CLE_FILE_NAME),
    JSON.stringify({
      $schema: CLE_SCHEMA,
      identifier: "pkg:npm/not-other",
      updatedAt: "2024-01-01T00:00:00Z",
      events: [
        {
          id: 1,
          type: "endOfLife",
          effective: "2024-01-01T00:00:00Z",
          published: "2024-01-01T00:00:00Z",
          versions: [{ range: "vers:npm/*" }],
        },
      ],
    }),
  );
  assert.deepEqual(await ingestCle(directory, { scannedAt: SCAN_AT }), []);

  await writeFile(
    join(pkg, CLE_FILE_NAME),
    JSON.stringify({
      $schema: "https://example.com/not-cle.json",
      identifier: "pkg:npm/other",
      updatedAt: "2024-01-01T00:00:00Z",
      events: [],
    }),
  );
  assert.deepEqual(await ingestCle(directory, { scannedAt: SCAN_AT }), []);
});

test("CLE preserves scheduled support findings and honors publisher withdrawals", async () => {
  const root = await packageWithCle({ type: "endOfSupport", effective: "2026-01-01T00:00:00Z" });
  const options = { scannedAt: SCAN_AT };
  const [scheduled] = await ingestCle(root, options);
  assert.equal(scheduled?.ruleId, "cle.endOfSupport.npm-dated-widget.1");
  assert.equal(scheduled.severity, "low");
  const path = join(root, "node_modules", "dated-widget", CLE_FILE_NAME);
  const document = JSON.parse(await readFile(path, "utf8"));
  document.events.unshift({ id: 2, type: "withdrawn", effective: SCAN_AT, published: SCAN_AT, eventId: 1 });
  await writeFile(path, JSON.stringify(document));
  assert.deepEqual(await ingestCle(root, options), []);
});

test("the installed-package walk reads pnpm stores and scoped packages and skips symbolic links", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-cle-walk-"));
  temporaryRoots.push(root);
  const modules = join(root, "node_modules");
  const writePackage = async (directory: string, name: string, identifier: string): Promise<void> => {
    await mkdir(directory, { recursive: true });
    await writeFile(join(directory, "package.json"), JSON.stringify({ name, version: "1.0.0" }));
    await writeFile(
      join(directory, CLE_FILE_NAME),
      JSON.stringify({
        $schema: CLE_SCHEMA,
        identifier,
        updatedAt: "2024-01-01T00:00:00Z",
        events: [
          {
            id: 1,
            type: "endOfLife",
            effective: "2024-01-01T00:00:00Z",
            published: "2024-01-01T00:00:00Z",
            versions: [{ range: "vers:npm/*" }],
            description: "Walk fixture.",
          },
        ],
      }),
    );
  };
  await writePackage(
    join(modules, ".pnpm", "store-widget@1.0.0", "node_modules", "store-widget"),
    "store-widget",
    "pkg:npm/store-widget",
  );
  await writePackage(join(modules, "@scope", "scoped-widget"), "@scope/scoped-widget", "pkg:npm/scope/scoped-widget");
  const elsewhere = join(root, "elsewhere", "linked-widget");
  await writePackage(elsewhere, "linked-widget", "pkg:npm/linked-widget");
  await symlink(elsewhere, join(modules, "linked-widget"));

  const serialized = JSON.stringify(await ingestCle(root, { scannedAt: SCAN_AT }));
  assert.ok(serialized.includes("store-widget"), "a package in a pnpm store is read");
  assert.ok(serialized.includes("scoped-widget"), "a scoped package is read");
  assert.ok(!serialized.includes("linked-widget"), "a symbolic link is not followed");
});

test("forecast replays installed-package events against the requested day", async () => {
  const root = await packageWithCle({ effective: "2001-06-01T00:00:00Z" });
  const args = ["forecast", root, "--as-of", "2001-05-01", "--months", "3", "--data-version", "bundled"];
  const historical = await runCli(args);
  assert.equal(historical.code, 0);
  assert.match(historical.stdout, /scheduled \(maintainer CLE\) \[low\] \(cle\.endOfLife\.npm-dated-widget\.1\)/);
  assert.match(historical.stdout, /node_modules\/dated-widget\/cle\.json:1/);
  assert.deepEqual(await runCli(args), historical);
});

test("installed OpenEoX uses Ebb matching and local evidence independently of CLE", async () => {
  const root = await packageWithCle({ effective: "2024-01-01T00:00:00Z", version: "2.0.0" });
  const directory = join(root, "node_modules", "dated-widget");
  await writeFile(join(directory, CLE_FILE_NAME), "{}");
  const file = join(directory, "openeox.json");
  const core = {
    $schema: "https://docs.oasis-open.org/openeox/eox-core/v1.0/schema/core.json",
    end_of_life: "2024-01-01T00:00:00Z",
    end_of_security_support: "tba",
    last_updated: "2023-01-01T00:00:00Z",
  };
  await writeFile(
    file,
    JSON.stringify({
      identifier: "pkg:npm/dated-widget",
      records: [
        { vers: "vers:npm/<2.0.0", core },
        { vers: "vers:npm/>=2.0.0", core },
      ],
    }),
  );
  const [finding, ...other] = await ingestCle(root, { scannedAt: SCAN_AT });
  assert.deepEqual(other, []);
  assert.equal(finding?.deadline, "2024-01-01");
  assert.equal(finding.location.path, "node_modules/dated-widget/openeox.json");
  assert.equal(finding.sources[0]?.url, pathToFileURL(file).href);
  assert.equal(finding.sources[0]?.pointer, "/records/1/core/end_of_life");
  await writeFile(file, "{}");
  assert.deepEqual(await ingestCle(root, { scannedAt: SCAN_AT }), []);
});
